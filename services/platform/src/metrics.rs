use std::sync::OnceLock;

use axum::{extract::Request, middleware::Next, response::Response};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};

static PROMETHEUS: OnceLock<PrometheusHandle> = OnceLock::new();

/// Install the global Prometheus recorder once per process.
pub fn init_prometheus() -> PrometheusHandle {
    PROMETHEUS
        .get_or_init(|| {
            metrics::describe_counter!(
                "bhishma_auth_login_total",
                "Login attempts (success label true/false)"
            );
            metrics::describe_counter!(
                "bhishma_http_requests_total",
                "HTTP requests handled by platform"
            );
            PrometheusBuilder::new()
                .install_recorder()
                .expect("install prometheus metrics recorder")
        })
        .clone()
}

pub fn record_login(success: bool) {
    metrics::counter!(
        "bhishma_auth_login_total",
        "success" => if success { "true" } else { "false" }
    )
    .increment(1);
}

pub async fn track_requests(request: Request, next: Next) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    let status = response.status().as_u16().to_string();
    metrics::counter!(
        "bhishma_http_requests_total",
        "method" => method,
        "path" => path,
        "status" => status
    )
    .increment(1);
    response
}
