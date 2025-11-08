use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub jwt_ttl_secs: i64,
    pub listen_addr: String,
    pub service_name: String,
    /// Optional Python AI worker base URL (ADR-0003), e.g. http://127.0.0.1:8090
    pub ai_worker_url: Option<String>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://bhishma:bhishma@localhost:5432/bhishma".into()),
            jwt_secret: env::var("BHISHMA_JWT_SECRET")
                .unwrap_or_else(|_| "dev-only-change-me-bhishma-jwt-secret-32b".into()),
            jwt_issuer: env::var("BHISHMA_JWT_ISSUER").unwrap_or_else(|_| "bhishma-platform".into()),
            jwt_ttl_secs: env::var("BHISHMA_JWT_TTL_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(900),
            listen_addr: env::var("PLATFORM_LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:8081".into()),
            service_name: "bhishma-platform".into(),
            ai_worker_url: env::var("BHISHMA_AI_WORKER_URL")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty()),
        })
    }
}
