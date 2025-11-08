use std::net::SocketAddr;
use std::sync::Arc;

use axum::{Router, middleware};
use bhishma_market::{
    DemoMarketDataAdapter, LiveHttpConfig, LiveMarketDataAdapter, SandboxHttpConfig,
    SandboxMarketDataAdapter,
};
use bhishma_platform::{config::Config, metrics, object_store::ObjectStoreHandle, routes, state::AppState};
use sqlx::postgres::PgPoolOptions;
use tower_http::{
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let config = Config::from_env()?;
    tracing::info!(service = %config.service_name, addr = %config.listen_addr, "starting");

    let metrics_handle = metrics::init_prometheus();

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    let sandbox_http = SandboxHttpConfig::from_env();
    let sandbox_http_enabled = sandbox_http.http_enabled();
    let live_http = LiveHttpConfig::from_env();
    let live_http_enabled = live_http.http_enabled();
    tracing::info!(
        sandbox_http = sandbox_http_enabled,
        live_http = live_http_enabled,
        "market adapters ready"
    );

    let market_demo: Arc<dyn bhishma_market::MarketDataPort> =
        Arc::new(DemoMarketDataAdapter::new(db.clone()));
    let market_sandbox: Arc<dyn bhishma_market::MarketDataPort> =
        Arc::new(SandboxMarketDataAdapter::new(db.clone(), sandbox_http));
    let market_live: Arc<dyn bhishma_market::MarketDataPort> =
        Arc::new(LiveMarketDataAdapter::new(db.clone(), live_http));

    let objects = ObjectStoreHandle::from_env();

    let state = AppState {
        db,
        config: config.clone(),
        metrics: metrics_handle,
        market_demo,
        market_sandbox,
        market_live,
        sandbox_http_enabled,
        live_http_enabled,
        objects,
    };

    let x_request_id = http::HeaderName::from_static("x-request-id");
    let app = Router::new()
        .merge(routes::router())
        .layer(middleware::from_fn(metrics::track_requests))
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(
            x_request_id,
            MakeRequestUuid,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state);

    let addr: SocketAddr = config.listen_addr.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "platform listening");
    axum::serve(listener, app).await?;
    Ok(())
}
