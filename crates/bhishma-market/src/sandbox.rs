//! Sandbox-plane market adapter (docs/07).
//!
//! Default: delayed demo seed corpus (explicitly SANDBOX, never unlabeled).
//! Optional: pluggable HTTP vendor (Finnhub-style quote JSON) via env — no SDK in domain.

use std::time::Duration;

use async_trait::async_trait;
use bhishma_common::InstrumentId;
use chrono::{Duration as ChronoDuration, Utc};
use serde::Deserialize;
use sqlx::PgPool;

use crate::{DemoMarketDataAdapter, MarketDataError, MarketDataPort, OhlcBar, Quote};

/// Optional HTTP vendor knobs. Empty base/key → delayed demo only.
#[derive(Debug, Clone, Default)]
pub struct SandboxHttpConfig {
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    /// Artificial delay applied to seed `as_of` when not using vendor time.
    pub delay: Duration,
}

impl SandboxHttpConfig {
    pub fn from_env() -> Self {
        let base_url = std::env::var("BHISHMA_SANDBOX_MARKET_BASE_URL")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        let api_key = std::env::var("BHISHMA_SANDBOX_MARKET_API_KEY")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        let mins = std::env::var("BHISHMA_SANDBOX_DELAY_MINUTES")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(15)
            .clamp(1, 24 * 60);
        Self {
            base_url,
            api_key,
            delay: Duration::from_secs(mins * 60),
        }
    }

    pub fn http_enabled(&self) -> bool {
        self.base_url.is_some() && self.api_key.is_some()
    }
}

#[derive(Clone)]
pub struct SandboxMarketDataAdapter {
    inner: DemoMarketDataAdapter,
    http: SandboxHttpConfig,
    client: reqwest::Client,
}

impl SandboxMarketDataAdapter {
    pub fn new(db: PgPool, http: SandboxHttpConfig) -> Self {
        Self {
            inner: DemoMarketDataAdapter::new(db),
            http,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(8))
                .build()
                .expect("reqwest client"),
        }
    }

    fn delay_quote(mut q: Quote, delay: Duration) -> Quote {
        let secs = i64::try_from(delay.as_secs()).unwrap_or(900);
        q.as_of = q.as_of - ChronoDuration::seconds(secs);
        q
    }

    async fn enrich_from_http(&self, mut q: Quote) -> Quote {
        if !self.http.http_enabled() {
            return Self::delay_quote(q, self.http.delay);
        }
        let base = self.http.base_url.as_deref().unwrap();
        let key = self.http.api_key.as_deref().unwrap();
        let url = format!(
            "{}/quote?symbol={}&token={}",
            base.trim_end_matches('/'),
            q.ticker.as_str(),
            key
        );
        match self.client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.json::<VendorQuoteDto>().await {
                Ok(v) if v.last_price().is_some() => {
                    if let Some(last) = v.last_price() {
                        q.last_price = last;
                    }
                    if let Some(chg) = v.change_pct() {
                        q.change_pct = chg;
                    }
                    if let Some(ts) = v.as_of() {
                        q.as_of = ts;
                    } else {
                        q.as_of = Utc::now() - ChronoDuration::from_std(self.http.delay).unwrap_or_default();
                    }
                    q
                }
                Ok(_) | Err(_) => {
                    tracing::warn!(ticker = %q.ticker.as_str(), "sandbox vendor parse failed; using delayed demo");
                    Self::delay_quote(q, self.http.delay)
                }
            },
            Ok(resp) => {
                tracing::warn!(
                    status = %resp.status(),
                    ticker = %q.ticker.as_str(),
                    "sandbox vendor HTTP non-success; using delayed demo"
                );
                Self::delay_quote(q, self.http.delay)
            }
            Err(err) => {
                tracing::warn!(error = %err, ticker = %q.ticker.as_str(), "sandbox vendor HTTP error; using delayed demo");
                Self::delay_quote(q, self.http.delay)
            }
        }
    }
}

/// Finnhub-shaped quote plus a few aliases.
#[derive(Debug, Deserialize)]
struct VendorQuoteDto {
    /// Finnhub current price
    c: Option<f64>,
    /// Finnhub percent change
    dp: Option<f64>,
    /// Finnhub unix seconds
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

    fn as_of(&self) -> Option<chrono::DateTime<Utc>> {
        self.t
            .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
    }
}

#[async_trait]
impl MarketDataPort for SandboxMarketDataAdapter {
    async fn get_quote(&self, instrument_id: InstrumentId) -> Result<Option<Quote>, MarketDataError> {
        let Some(q) = self.inner.get_quote(instrument_id).await? else {
            return Ok(None);
        };
        Ok(Some(self.enrich_from_http(q).await))
    }

    async fn get_quote_by_ticker(&self, ticker: &str) -> Result<Option<Quote>, MarketDataError> {
        let Some(q) = self.inner.get_quote_by_ticker(ticker).await? else {
            return Ok(None);
        };
        Ok(Some(self.enrich_from_http(q).await))
    }

    async fn list_quotes(&self) -> Result<Vec<Quote>, MarketDataError> {
        let quotes = self.inner.list_quotes().await?;
        let mut out = Vec::with_capacity(quotes.len());
        for q in quotes {
            out.push(self.enrich_from_http(q).await);
        }
        Ok(out)
    }

    async fn list_ohlc(
        &self,
        instrument_id: InstrumentId,
        limit_days: i64,
    ) -> Result<Vec<OhlcBar>, MarketDataError> {
        // OHLC remains curated seed; sandbox delay applies to quotes, not rewriting history bars.
        self.inner.list_ohlc(instrument_id, limit_days).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bhishma_common::{ExchangeMic, Ticker};
    use uuid::Uuid;

    #[test]
    fn delay_shifts_as_of_backwards() {
        let q = Quote {
            instrument_id: InstrumentId::new(Uuid::nil()),
            ticker: Ticker("AAPL".into()),
            name: "Apple".into(),
            exchange_mic: ExchangeMic("XNAS".into()),
            last_price: "1.000000".into(),
            change_pct: "0.000000".into(),
            volume: 1,
            as_of: Utc::now(),
        };
        let delayed = SandboxMarketDataAdapter::delay_quote(q.clone(), Duration::from_secs(900));
        assert!(delayed.as_of < q.as_of);
    }

    #[test]
    fn http_enabled_requires_both() {
        let mut cfg = SandboxHttpConfig::default();
        assert!(!cfg.http_enabled());
        cfg.base_url = Some("https://example.com".into());
        assert!(!cfg.http_enabled());
        cfg.api_key = Some("k".into());
        assert!(cfg.http_enabled());
    }
}
