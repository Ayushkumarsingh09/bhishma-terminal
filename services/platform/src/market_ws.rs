//! Demo-plane WebSocket quote stream (BH-E031).

use std::collections::HashSet;
use std::time::Duration;

use axum::{
    Router,
    extract::{
        Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, header},
    response::IntoResponse,
    routing::get,
};
use bhishma_common::{AuthUser, DataPlane};
use chrono::Utc;
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::{claims_to_user, decode_token},
    error::{AppError, AppResult},
    state::AppState,
};

const MAX_SUBSCRIPTIONS: usize = 50;
const TICK_INTERVAL: Duration = Duration::from_secs(1);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/market/stream", get(market_stream))
}

#[derive(Deserialize)]
struct StreamAuthQuery {
    access_token: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum ClientOp {
    Subscribe { tickers: Vec<String> },
    Unsubscribe { tickers: Vec<String> },
    Ping,
}

#[derive(Serialize)]
struct QuoteTick {
    instrument_id: uuid::Uuid,
    ticker: String,
    name: String,
    exchange_mic: String,
    last_price: String,
    change_pct: String,
    volume: i64,
    as_of: chrono::DateTime<Utc>,
}

async fn market_stream(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(query): Query<StreamAuthQuery>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let token = extract_token(&headers, &query)?;
    let claims = decode_token(&state.config, &token)?;
    let user = claims_to_user(&claims)?;

    Ok(ws.on_upgrade(move |socket| handle_socket(socket, state, user)))
}

fn extract_token(headers: &HeaderMap, query: &StreamAuthQuery) -> AppResult<String> {
    if let Some(header_val) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = header_val.strip_prefix("Bearer ") {
            return Ok(token.to_owned());
        }
        return Err(AppError::unauthorized());
    }
    query
        .access_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(AppError::unauthorized)
}

async fn handle_socket(socket: WebSocket, state: AppState, user: AuthUser) {
    let (mut sender, mut receiver) = socket.split();
    let data_plane = user.data_plane;

    let market = match state.market_access(&user).await {
        Ok(crate::state::MarketAccess::Granted { port, .. }) => port.clone(),
        Ok(crate::state::MarketAccess::Denied { notice }) => {
            let _ = sender
                .send(Message::Text(
                    json!({
                        "type": "error",
                        "notice": notice,
                        "data_plane": data_plane.as_str(),
                    })
                    .to_string()
                    .into(),
                ))
                .await;
            let _ = sender.close().await;
            return;
        }
        Err(_) => {
            let _ = sender.close().await;
            return;
        }
    };

    // Live HTTP quotes are snapshot-oriented; simulated jitter stream stays demo/sandbox only.
    if data_plane == DataPlane::Live {
        let _ = sender
            .send(Message::Text(
                json!({
                    "type": "error",
                    "notice": "LIVE quote WebSocket fan-out requires a contracted realtime feed — use REST snapshots when entitled.",
                    "data_plane": "live",
                })
                .to_string()
                .into(),
            ))
            .await;
        let _ = sender.close().await;
        return;
    }

    let ready_notice = match data_plane {
        DataPlane::Demo => {
            "DEMO simulated ticks — ephemeral jitter on seed quotes. Not live market data."
        }
        DataPlane::Sandbox => {
            "SANDBOX simulated ticks — delayed seed + ephemeral jitter. Not entitled live data."
        }
        DataPlane::Live => "LIVE stream unavailable",
    };

    let _ = sender
        .send(Message::Text(
            json!({
                "type": "ready",
                "data_plane": data_plane.as_str(),
                "notice": ready_notice,
            })
            .to_string()
            .into(),
        ))
        .await;

    let mut subscribed: HashSet<String> = HashSet::new();
    let mut tick = tokio::time::interval(TICK_INTERVAL);
    let mut heartbeat = tokio::time::interval(HEARTBEAT_INTERVAL);
    // Skip immediate first ticks so client can subscribe first
    tick.tick().await;
    heartbeat.tick().await;

    loop {
        tokio::select! {
            msg = receiver.next() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<ClientOp>(&text) {
                            Ok(ClientOp::Subscribe { tickers }) => {
                                for t in tickers {
                                    let t = t.trim().to_ascii_uppercase();
                                    if t.is_empty() {
                                        continue;
                                    }
                                    if subscribed.len() >= MAX_SUBSCRIPTIONS && !subscribed.contains(&t) {
                                        let _ = sender.send(Message::Text(
                                            json!({
                                                "type": "error",
                                                "notice": format!("subscription cap is {MAX_SUBSCRIPTIONS}"),
                                            }).to_string().into()
                                        )).await;
                                        break;
                                    }
                                    subscribed.insert(t);
                                }
                                let _ = sender.send(Message::Text(
                                    json!({
                                        "type": "subscribed",
                                        "tickers": subscribed.iter().cloned().collect::<Vec<_>>(),
                                    }).to_string().into()
                                )).await;
                            }
                            Ok(ClientOp::Unsubscribe { tickers }) => {
                                for t in tickers {
                                    subscribed.remove(&t.trim().to_ascii_uppercase());
                                }
                            }
                            Ok(ClientOp::Ping) => {
                                let _ = sender.send(Message::Text(
                                    json!({ "type": "pong", "ts": Utc::now() }).to_string().into()
                                )).await;
                            }
                            Err(_) => {
                                let _ = sender.send(Message::Text(
                                    json!({
                                        "type": "error",
                                        "notice": "invalid client message; expected subscribe|unsubscribe|ping",
                                    }).to_string().into()
                                )).await;
                            }
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = sender.send(Message::Pong(payload)).await;
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
            _ = tick.tick() => {
                if subscribed.is_empty() {
                    continue;
                }
                let tickers: Vec<String> = subscribed.iter().cloned().collect();
                for ticker in tickers {
                    match market.get_quote_by_ticker(&ticker).await {
                        Ok(Some(q)) => {
                            let last = jitter_decimal(&q.last_price);
                            let chg = jitter_decimal(&q.change_pct);
                            let dto = QuoteTick {
                                instrument_id: q.instrument_id.0,
                                ticker: q.ticker.as_str().to_owned(),
                                name: q.name,
                                exchange_mic: q.exchange_mic.as_str().to_owned(),
                                last_price: last,
                                change_pct: chg,
                                volume: q.volume,
                                as_of: Utc::now(),
                            };
                            let payload = json!({
                                "type": "quote",
                                "data_plane": data_plane.as_str(),
                                "notice": ready_notice,
                                "quote": dto,
                            });
                            if sender.send(Message::Text(payload.to_string().into())).await.is_err() {
                                return;
                            }
                        }
                        Ok(None) => {}
                        Err(err) => {
                            tracing::warn!(error = %err, %ticker, "quote stream lookup failed");
                        }
                    }
                }
            }
            _ = heartbeat.tick() => {
                if sender.send(Message::Text(
                    json!({ "type": "heartbeat", "ts": Utc::now() }).to_string().into()
                )).await.is_err() {
                    break;
                }
            }
        }
    }
}

/// Ephemeral micro-jitter for demo stream only (not persisted).
fn jitter_decimal(value: &str) -> String {
    let base: f64 = value.parse().unwrap_or(0.0);
    let nanos = Utc::now().timestamp_subsec_nanos() as f64;
    let unit = ((nanos % 1000.0) / 1000.0) - 0.5; // [-0.5, 0.5)
    let factor = 1.0 + unit * 0.002; // ±0.1%
    let next = base * factor;
    if value.contains('.') {
        let decimals = value.split('.').nth(1).map(|s| s.len()).unwrap_or(6).clamp(2, 8);
        format!("{next:.decimals$}")
    } else {
        format!("{next:.6}")
    }
}
