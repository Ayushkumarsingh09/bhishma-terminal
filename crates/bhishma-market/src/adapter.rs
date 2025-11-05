use async_trait::async_trait;
use bhishma_common::{ExchangeMic, InstrumentId, Ticker};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{MarketDataError, MarketDataPort, OhlcBar, Quote};

const QUOTE_SELECT: &str = r#"
    SELECT c.id AS instrument_id,
           c.ticker,
           c.name,
           c.exchange_mic,
           q.last_price::text AS last_price,
           q.change_pct::text AS change_pct,
           q.volume,
           q.as_of
    FROM demo_quotes q
    JOIN companies c ON c.id = q.instrument_id
"#;

#[derive(Clone)]
pub struct DemoMarketDataAdapter {
    db: PgPool,
}

impl DemoMarketDataAdapter {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    fn map_row(row: &sqlx::postgres::PgRow) -> Quote {
        let id: Uuid = row.get("instrument_id");
        Quote {
            instrument_id: InstrumentId::new(id),
            ticker: Ticker(row.get("ticker")),
            name: row.get("name"),
            exchange_mic: ExchangeMic(row.get("exchange_mic")),
            last_price: row.get("last_price"),
            change_pct: row.get("change_pct"),
            volume: row.get("volume"),
            as_of: row.get("as_of"),
        }
    }
}

#[async_trait]
impl MarketDataPort for DemoMarketDataAdapter {
    async fn get_quote(&self, instrument_id: InstrumentId) -> Result<Option<Quote>, MarketDataError> {
        let sql = format!("{QUOTE_SELECT} WHERE q.instrument_id = $1");
        let row = sqlx::query(&sql)
            .bind(instrument_id.0)
            .fetch_optional(&self.db)
            .await?;
        Ok(row.as_ref().map(Self::map_row))
    }

    async fn get_quote_by_ticker(&self, ticker: &str) -> Result<Option<Quote>, MarketDataError> {
        let sql = format!("{QUOTE_SELECT} WHERE upper(c.ticker) = upper($1) LIMIT 1");
        let row = sqlx::query(&sql)
            .bind(ticker)
            .fetch_optional(&self.db)
            .await?;
        Ok(row.as_ref().map(Self::map_row))
    }

    async fn list_quotes(&self) -> Result<Vec<Quote>, MarketDataError> {
        let sql = format!("{QUOTE_SELECT} ORDER BY c.ticker");
        let rows = sqlx::query(&sql).fetch_all(&self.db).await?;
        Ok(rows.iter().map(Self::map_row).collect())
    }

    async fn list_ohlc(
        &self,
        instrument_id: InstrumentId,
        limit_days: i64,
    ) -> Result<Vec<OhlcBar>, MarketDataError> {
        let limit = limit_days.clamp(1, 1000);
        let rows = sqlx::query(
            r#"
            SELECT trade_date,
                   open::text AS open,
                   high::text AS high,
                   low::text AS low,
                   close::text AS close,
                   volume
            FROM demo_ohlc_daily
            WHERE instrument_id = $1
            ORDER BY trade_date DESC
            LIMIT $2
            "#,
        )
        .bind(instrument_id.0)
        .bind(limit)
        .fetch_all(&self.db)
        .await?;

        let mut bars: Vec<OhlcBar> = rows
            .iter()
            .map(|row| OhlcBar {
                trade_date: row.get("trade_date"),
                open: row.get("open"),
                high: row.get("high"),
                low: row.get("low"),
                close: row.get("close"),
                volume: row.get("volume"),
            })
            .collect();
        bars.reverse();
        Ok(bars)
    }
}
