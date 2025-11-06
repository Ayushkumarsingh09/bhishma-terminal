//! Live-plane market adapter (docs/07).
//!
//! Never falls back to demo seed. Requires HTTP vendor config; otherwise empty.

use std::time::Duration;

use async_trait::async_trait;
use bhishma_common::{ExchangeMic, InstrumentId, Ticker};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{MarketDataError, MarketDataPort, OhlcBar, Quote};

#[derive(Debug, Clone, Default)]
pub struct LiveHttpConfig {
    pub base_url: Option<String>,
    pub api_key: Option<String>,
}

impl LiveHttpConfig {
    pub fn from_env() -> Self {
        let base_url = std::env::var("BHISHMA_LIVE_MARKET_BASE_URL")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        let api_key = std::env::var("BHISHMA_LIVE_MARKET_API_KEY")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        Self { base_url, api_key }
    }

    pub fn http_enabled(&self) -> bool {
        self.base_url.is_some() && self.api_key.is_some()
    }
}

#[derive(Clone)]
pub struct LiveMarketDataAdapter {
    db: PgPool,
    http: LiveHttpConfig,
    client: reqwest::Client,
}

impl LiveMarketDataAdapter {
    pub fn new(db: PgPool, http: LiveHttpConfig) -> Self {
        Self {
            db,
            http,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(8))
                .build()
                .expect("reqwest client"),
        }
    }

    async fn listing(&self, ticker: &str) -> Result<Option<(Uuid, String, String, String)>, MarketDataError> {
        let row = sqlx::query(
            r#"
            SELECT id, ticker, name, exchange_mic
            FROM companies
            WHERE is_active = TRUE AND upper(ticker) = upper($1)
            ORDER BY exchange_mic
            LIMIT 1
            "#,
        )
        .bind(ticker)
        .fetch_optional(&self.db)
        .await?;
        Ok(row.map(|r| {
            (
                r.get("id"),
                r.get("ticker"),
                r.get("name"),
                r.get("exchange_mic"),
            )
        }))
    }

    async fn fetch_vendor(&self, ticker: &str) -> Result<Option<(String, String, DateTime<Utc>)>, MarketDataError> {
        if !self.http.http_enabled() {
            return Ok(None);
        }
        let base = self.http.base_url.as_deref().unwrap();
        let key = self.http.api_key.as_deref().unwrap();
        let url = format!(
            "{}/quote?symbol={}&token={}",
            base.trim_end_matches('/'),
            ticker,
            key
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| MarketDataError::Http(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(MarketDataError::Http(format!(
                "live vendor status {}",
                resp.status()
            )));
        }
        let v: VendorQuoteDto = resp
            .json()
            .await
            .map_err(|e| MarketDataError::Http(e.to_string()))?;
        let Some(last) = v.last_price() else {
            return Ok(None);
        };
        let chg = v.change_pct().unwrap_or_else(|| "0.000000".into());
        let as_of = v.as_of().unwrap_or_else(Utc::now);
        Ok(Some((last, chg, as_of)))
    }
}

#[derive(Debug, Deserialize)]
struct VendorQuoteDto {
    c: Option<f64>,
    dp: Option<f64>,
    t: Option<i64>,
    last: Option<f64>,
    last_price: Option<f64>,
    change_pct: Option<f64>,
}

impl VendorQuoteDto {
    fn last_price(&self) -> Option<String> {
        self.c
            .or(self.last)
            .or(self.last_price)
            .map(|v| format!("{v:.6}"))
    }

    fn change_pct(&self) -> Option<String> {
        self.dp.or(self.change_pct).map(|v| format!("{v:.6}"))
    }

    fn as_of(&self) -> Option<DateTime<Utc>> {
        self.t
            .and_then(|ts| DateTime::from_timestamp(ts, 0))
    }
}

#[async_trait]
impl MarketDataPort for LiveMarketDataAdapter {
    async fn get_quote(&self, instrument_id: InstrumentId) -> Result<Option<Quote>, MarketDataError> {
        let row = sqlx::query(
            "SELECT ticker FROM companies WHERE id = $1 AND is_active = TRUE",
        )
        .bind(instrument_id.0)
        .fetch_optional(&self.db)
        .await?;
        let Some(ticker) = row.map(|r| r.get::<String, _>("ticker")) else {
            return Ok(None);
        };
        self.get_quote_by_ticker(&ticker).await
    }

    async fn get_quote_by_ticker(&self, ticker: &str) -> Result<Option<Quote>, MarketDataError> {
        let Some((id, t, name, mic)) = self.listing(ticker).await? else {
            return Ok(None);
        };
        let Some((last, chg, as_of)) = self.fetch_vendor(&t).await? else {
            return Ok(None);
        };
        Ok(Some(Quote {
            instrument_id: InstrumentId::new(id),
            ticker: Ticker(t),
            name,
            exchange_mic: ExchangeMic(mic),
            last_price: last,
            change_pct: chg,
            volume: 0,
            as_of,
        }))
    }

    async fn list_quotes(&self) -> Result<Vec<Quote>, MarketDataError> {
        // Live does not enumerate the seed universe; clients request by symbol when entitled.
        Ok(vec![])
    }

    async fn list_ohlc(
        &self,
        _instrument_id: InstrumentId,
        _limit_days: i64,
    ) -> Result<Vec<OhlcBar>, MarketDataError> {
        // Live OHLC requires a separate entitled history endpoint later — never demo bars.
        Ok(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_http_requires_both() {
        let mut cfg = LiveHttpConfig::default();
        assert!(!cfg.http_enabled());
        cfg.base_url = Some("https://example.com".into());
        cfg.api_key = Some("k".into());
        assert!(cfg.http_enabled());
    }
}
