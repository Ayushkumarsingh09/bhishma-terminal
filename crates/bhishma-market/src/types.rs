use bhishma_common::{ExchangeMic, InstrumentId, Ticker};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// Normalized quote row aligned with `demo_quotes` + listing metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    pub instrument_id: InstrumentId,
    pub ticker: Ticker,
    pub name: String,
    pub exchange_mic: ExchangeMic,
    /// Decimal string — never binary floating point for money.
    pub last_price: String,
    pub change_pct: String,
    pub volume: i64,
    pub as_of: DateTime<Utc>,
}

/// Daily OHLC bar (decimal strings for prices).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OhlcBar {
    pub trade_date: NaiveDate,
    pub open: String,
    pub high: String,
    pub low: String,
    pub close: String,
    pub volume: i64,
}
