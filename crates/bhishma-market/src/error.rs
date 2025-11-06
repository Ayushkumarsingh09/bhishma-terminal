#[derive(Debug, thiserror::Error)]
pub enum MarketDataError {
    #[error("database error")]
    Database(#[from] sqlx::Error),

    #[error("sandbox vendor HTTP error: {0}")]
    Http(String),
}
