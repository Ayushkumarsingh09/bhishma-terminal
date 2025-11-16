//! Platform integration tests (Postgres + migrations). Off by default.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use crate::{
    config::Config,
    metrics,
    routes,
    state::AppState,
};
use bhishma_market::DemoMarketDataAdapter;
use http_body_util::BodyExt;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower::ServiceExt;

async fn test_state() -> Option<AppState> {
    let database_url = std::env::var("DATABASE_URL").ok()?;

    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("connect DATABASE_URL");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("run migrations");

    let config = Config {
        database_url,
        jwt_secret: std::env::var("BHISHMA_JWT_SECRET")
            .unwrap_or_else(|_| "dev-only-change-me-bhishma-jwt-secret-32b".into()),
        jwt_issuer: std::env::var("BHISHMA_JWT_ISSUER").unwrap_or_else(|_| "bhishma-platform".into()),
        jwt_ttl_secs: 900,
        listen_addr: "127.0.0.1:0".into(),
        service_name: "bhishma-platform-test".into(),
        ai_worker_url: None,
    };

    let market_demo: Arc<dyn bhishma_market::MarketDataPort> =
        Arc::new(DemoMarketDataAdapter::new(db.clone()));
    let market_sandbox: Arc<dyn bhishma_market::MarketDataPort> = Arc::new(
        bhishma_market::SandboxMarketDataAdapter::new(
            db.clone(),
            bhishma_market::SandboxHttpConfig::default(),
        ),
    );
    let market_live: Arc<dyn bhishma_market::MarketDataPort> = Arc::new(
        bhishma_market::LiveMarketDataAdapter::new(
            db.clone(),
            bhishma_market::LiveHttpConfig::default(),
        ),
    );

    Some(AppState {
        db,
        config,
        market_demo,
        market_sandbox,
        market_live,
        sandbox_http_enabled: false,
        live_http_enabled: false,
        objects: crate::object_store::ObjectStoreHandle::from_env(),
        metrics: metrics::init_prometheus(),
    })
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and Postgres (run with: cargo test -p bhishma-platform -- --ignored)"]
async fn login_and_dashboard_demo_flow() {
    let Some(state) = test_state().await else {
        return;
    };
    let app = routes::router().with_state(state);

    let login_body = json!({
        "email": "demo@bhishma.local",
        "password": "BhishmaDemo!23"
    });

    let login_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(login_body.to_string()))
                .unwrap(),
        )
        .await
        .expect("login response");

    assert_eq!(login_resp.status(), StatusCode::OK);
    let login_bytes = login_resp.into_body().collect().await.unwrap().to_bytes();
    let login_json: serde_json::Value = serde_json::from_slice(&login_bytes).unwrap();
    let token = login_json["access_token"]
        .as_str()
        .expect("access_token in login response");

    let dash_resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/dashboard/overview")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("dashboard response");

    assert_eq!(dash_resp.status(), StatusCode::OK);
    let dash_bytes = dash_resp.into_body().collect().await.unwrap().to_bytes();
    let dash_json: serde_json::Value = serde_json::from_slice(&dash_bytes).unwrap();
    assert_eq!(dash_json["data_plane"], "demo");
    let indices = dash_json["indices"].as_array().expect("indices array");
    assert!(!indices.is_empty());
    let first_price = indices[0]["last_price"].as_str().expect("last_price string");
    assert!(
        !first_price.is_empty() && first_price.chars().any(|c| c.is_ascii_digit()),
        "last_price should be a decimal string"
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and Postgres"]
async fn audit_list_requires_admin() {
    let Some(state) = test_state().await else {
        return;
    };
    let app = routes::router().with_state(state);

    let login_body = json!({
        "email": "demo@bhishma.local",
        "password": "BhishmaDemo!23"
    });

    let login_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(login_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    let login_json: serde_json::Value =
        serde_json::from_slice(&login_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let token = login_json["access_token"].as_str().unwrap();

    let audit_resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/audit")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(audit_resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and Postgres"]
async fn metrics_endpoint_renders_prometheus() {
    let Some(state) = test_state().await else {
        return;
    };
    metrics::record_login(true);
    let app = routes::router().with_state(state);

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(
        text.contains("bhishma_auth_login_total"),
        "expected prometheus counter after record_login; got: {text:?}"
    );
}
