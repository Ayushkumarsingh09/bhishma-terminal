//! Bhishma edge gateway — JWT validation, request ID, reverse proxy to platform.
//! No domain persistence (ADR-0001 / docs/06).

use std::{net::SocketAddr, sync::Arc, time::Instant};

use axum::{
    Router,
    body::Body,
    extract::{
        Query, Request, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{any, get},
};
use bhishma_common::{Claims, HealthResponse};
use chrono::Utc;
use futures::{SinkExt, StreamExt};
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::Deserialize;
use tokio_tungstenite::{connect_async, tungstenite::Message as TungsteniteMessage};
use tower_http::{
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
struct AppState {
    platform_base: String,
    jwt_secret: String,
    jwt_issuer: String,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct AccessTokenQuery {
    access_token: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let state = AppState {
        platform_base: std::env::var("PLATFORM_BASE_URL")
            .unwrap_or_else(|_| "http://platform:8081".into()),
        jwt_secret: std::env::var("BHISHMA_JWT_SECRET")
            .unwrap_or_else(|_| "dev-only-change-me-bhishma-jwt-secret-32b".into()),
        jwt_issuer: std::env::var("BHISHMA_JWT_ISSUER")
            .unwrap_or_else(|_| "bhishma-platform".into()),
        http: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()?,
    };

    let listen = std::env::var("GATEWAY_LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let x_request_id = http::HeaderName::from_static("x-request-id");

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/api/v1/market/stream", get(ws_market_stream))
        .fallback(any(proxy))
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(x_request_id, MakeRequestUuid))
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(Arc::new(state));

    let addr: SocketAddr = listen.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "gateway listening");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn healthz() -> impl IntoResponse {
    axum::Json(HealthResponse {
        status: "ok".into(),
        service: "bhishma-gateway".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        time: Utc::now(),
    })
}

async fn readyz(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let url = format!("{}/readyz", state.platform_base.trim_end_matches('/'));
    match state.http.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => (
            StatusCode::OK,
            axum::Json(HealthResponse {
                status: "ready".into(),
                service: "bhishma-gateway".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                time: Utc::now(),
            }),
        )
            .into_response(),
        Ok(resp) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("platform not ready: {}", resp.status()),
        )
            .into_response(),
        Err(err) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("platform unreachable: {err}"),
        )
            .into_response(),
    }
}

fn is_public(method: &Method, path: &str) -> bool {
    if method == Method::OPTIONS {
        return true;
    }
    matches!(
        (method.as_str(), path),
        ("GET", "/healthz" | "/readyz" | "/metrics") | ("POST", "/api/v1/auth/login")
    )
}

fn extract_bearer_or_query(headers: &HeaderMap, query: &AccessTokenQuery) -> Option<String> {
    if let Some(header_val) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        return header_val
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
    }
    query
        .access_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

async fn ws_market_stream(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    Query(query): Query<AccessTokenQuery>,
    headers: HeaderMap,
) -> Response {
    let Some(token) = extract_bearer_or_query(&headers, &query) else {
        return unauthorized("missing authorization");
    };
    if let Err(err) = validate_jwt(&state, &token) {
        tracing::warn!(error = %err, "ws jwt validation failed");
        return unauthorized("invalid token");
    }

    // Forward access_token so platform can authenticate browser clients.
    let mut upstream = format!(
        "{}/api/v1/market/stream",
        http_to_ws_base(&state.platform_base)
    );
    if let Some(tok) = query.access_token.as_deref().filter(|s| !s.is_empty()) {
        upstream.push_str(&format!("?access_token={}", urlencoding_encode(tok)));
    } else {
        upstream.push_str(&format!("?access_token={}", urlencoding_encode(&token)));
    }

    ws.on_upgrade(move |client| bridge_websockets(client, upstream))
        .into_response()
}

fn urlencoding_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn http_to_ws_base(http_base: &str) -> String {
    if let Some(rest) = http_base.strip_prefix("https://") {
        format!("wss://{}", rest.trim_end_matches('/'))
    } else if let Some(rest) = http_base.strip_prefix("http://") {
        format!("ws://{}", rest.trim_end_matches('/'))
    } else {
        format!("ws://{}", http_base.trim_end_matches('/'))
    }
}

async fn bridge_websockets(client: WebSocket, upstream_url: String) {
    let (upstream, _) = match connect_async(&upstream_url).await {
        Ok(pair) => pair,
        Err(err) => {
            tracing::error!(error = %err, %upstream_url, "upstream websocket connect failed");
            return;
        }
    };

    let (mut client_tx, mut client_rx) = client.split();
    let (mut upstream_tx, mut upstream_rx) = upstream.split();

    let client_to_up = async {
        while let Some(Ok(msg)) = client_rx.next().await {
            let mapped = match msg {
                Message::Text(t) => TungsteniteMessage::Text(t.to_string().into()),
                Message::Binary(b) => TungsteniteMessage::Binary(b),
                Message::Ping(p) => TungsteniteMessage::Ping(p),
                Message::Pong(p) => TungsteniteMessage::Pong(p),
                Message::Close(_) => {
                    let _ = upstream_tx.send(TungsteniteMessage::Close(None)).await;
                    break;
                }
            };
            if upstream_tx.send(mapped).await.is_err() {
                break;
            }
        }
    };

    let up_to_client = async {
        while let Some(Ok(msg)) = upstream_rx.next().await {
            let mapped = match msg {
                TungsteniteMessage::Text(t) => Message::Text(t.as_str().to_owned().into()),
                TungsteniteMessage::Binary(b) => Message::Binary(b),
                TungsteniteMessage::Ping(p) => Message::Ping(p),
                TungsteniteMessage::Pong(p) => Message::Pong(p),
                TungsteniteMessage::Close(_) => {
                    let _ = client_tx.send(Message::Close(None)).await;
                    break;
                }
                TungsteniteMessage::Frame(_) => continue,
            };
            if client_tx.send(mapped).await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = client_to_up => {}
        _ = up_to_client => {}
    }
}

async fn proxy(State(state): State<Arc<AppState>>, req: Request) -> Response {
    let started = Instant::now();
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();

    if !is_public(&method, &path) {
        let auth = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok());
        let Some(header_val) = auth else {
            return unauthorized("missing authorization");
        };
        let Some(token) = header_val.strip_prefix("Bearer ") else {
            return unauthorized("invalid authorization scheme");
        };
        // API keys (bhishma_sk_*) are validated by platform AuthContext; JWTs validated here.
        if !token.starts_with("bhishma_sk_") {
            if let Err(err) = validate_jwt(&state, token) {
                tracing::warn!(error = %err, path = %path, "jwt validation failed");
                return unauthorized("invalid token");
            }
        }
    }

    let url = format!(
        "{}{}{}",
        state.platform_base.trim_end_matches('/'),
        path,
        query
    );

    let (parts, body) = req.into_parts();
    let bytes = match axum::body::to_bytes(body, 2 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => {
            return (StatusCode::BAD_REQUEST, "invalid body").into_response();
        }
    };

    let mut builder = state.http.request(method.clone(), &url);
    builder = builder.headers(filter_request_headers(&parts.headers));
    if let Ok(claims) = parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .ok_or(())
        .and_then(|t| validate_jwt(&state, t).map_err(|_| ()))
    {
        builder = builder
            .header("X-Bhishma-User-Id", &claims.sub)
            .header("X-Bhishma-Org-Id", &claims.org_id)
            .header("X-Bhishma-Roles", claims.roles.join(","))
            .header("X-Bhishma-Data-Plane", &claims.data_plane);
    }

    let upstream = match builder.body(bytes).send().await {
        Ok(r) => r,
        Err(err) => {
            tracing::error!(error = %err, %url, "upstream error");
            return (StatusCode::BAD_GATEWAY, "upstream unavailable").into_response();
        }
    };

    let status = StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut response_headers = HeaderMap::new();
    for (key, value) in upstream.headers().iter() {
        if key == header::TRANSFER_ENCODING || key == header::CONNECTION {
            continue;
        }
        response_headers.insert(key.clone(), value.clone());
    }
    let content_type = upstream
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    tracing::info!(
        %path,
        status = %status,
        latency_ms = started.elapsed().as_millis() as u64,
        "proxied"
    );

    // Stream SSE; buffer other responses.
    if content_type.starts_with("text/event-stream") {
        use futures::StreamExt;
        let byte_stream = upstream.bytes_stream().map(|chunk| {
            chunk.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
        });
        let mut response = Response::new(Body::from_stream(byte_stream));
        *response.status_mut() = status;
        *response.headers_mut() = response_headers;
        response
    } else {
        let body = upstream.bytes().await.unwrap_or_default();
        let mut response = Response::new(Body::from(body));
        *response.status_mut() = status;
        *response.headers_mut() = response_headers;
        response
    }
}

fn filter_request_headers(headers: &HeaderMap) -> HeaderMap {
    let mut out = HeaderMap::new();
    for (k, v) in headers.iter() {
        if k == header::HOST || k == header::CONTENT_LENGTH {
            continue;
        }
        out.insert(k.clone(), v.clone());
    }
    out
}

fn validate_jwt(state: &AppState, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let mut validation = Validation::default();
    validation.set_issuer(std::slice::from_ref(&state.jwt_issuer));
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &validation,
    )?;
    Ok(data.claims)
}

fn unauthorized(detail: &str) -> Response {
    let body = serde_json::json!({
        "type": "about:blank",
        "title": "Unauthorized",
        "status": 401,
        "detail": detail,
    });
    (StatusCode::UNAUTHORIZED, axum::Json(body)).into_response()
}
