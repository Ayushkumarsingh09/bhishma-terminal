use async_trait::async_trait;
use bhishma_common::InstrumentId;

use crate::{MarketDataError, OhlcBar, Quote};

/// Vendor-neutral market read port. Demo, sandbox, and live adapters implement this trait.
#[async_trait]
pub trait MarketDataPort: Send + Sync {
    async fn get_quote(&self, instrument_id: InstrumentId) -> Result<Option<Quote>, MarketDataError>;

    async fn get_quote_by_ticker(&self, ticker: &str) -> Result<Option<Quote>, MarketDataError>;

    async fn list_quotes(&self) -> Result<Vec<Quote>, MarketDataError>;

    async fn list_ohlc(
        &self,
        instrument_id: InstrumentId,
        limit_days: i64,
    ) -> Result<Vec<OhlcBar>, MarketDataError>;
}
