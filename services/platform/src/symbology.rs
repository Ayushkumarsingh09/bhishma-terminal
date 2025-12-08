//! Symbology resolve against the `companies` master (M2 MVP).

use serde::Serialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
pub struct ResolvedInstrument {
    pub instrument_id: Uuid,
    pub ticker: String,
    pub exchange_mic: String,
    pub name: String,
    pub cik: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ResolveParams<'a> {
    pub ticker: Option<&'a str>,
    pub exchange_mic: Option<&'a str>,
    pub cik: Option<&'a str>,
    pub include_delisted: bool,
}

pub async fn resolve_instrument(db: &PgPool, params: ResolveParams<'_>) -> AppResult<ResolvedInstrument> {
    let cik = params.cik.map(str::trim).filter(|s| !s.is_empty());
    let ticker = params.ticker.map(str::trim).filter(|s| !s.is_empty());
    let mic = params
        .exchange_mic
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase());

    if cik.is_none() && ticker.is_none() {
        return Err(AppError::bad_request("ticker or cik required"));
    }

    let active_clause = if params.include_delisted {
        "TRUE"
    } else {
        "is_active = TRUE"
    };

    // 1) CIK exact
    if let Some(cik) = cik {
        let sql = format!(
            r#"
            SELECT id, ticker, exchange_mic, name, cik
            FROM companies
            WHERE {active_clause} AND cik = $1
            ORDER BY exchange_mic
            "#
        );
        let rows = sqlx::query(&sql).bind(cik).fetch_all(db).await?;
        return pick_unique(rows, format!("unresolved cik {cik}"), format!("ambiguous cik {cik}"));
    }

    let ticker = ticker.expect("ticker checked");

    // 2) ticker + MIC
    if let Some(mic) = mic.as_deref() {
        let sql = format!(
            r#"
            SELECT id, ticker, exchange_mic, name, cik
            FROM companies
            WHERE {active_clause}
              AND upper(ticker) = upper($1)
              AND upper(exchange_mic) = upper($2)
            "#
        );
        let rows = sqlx::query(&sql)
            .bind(ticker)
            .bind(mic)
            .fetch_all(db)
            .await?;
        return pick_unique(
            rows,
            format!("unresolved ticker {ticker} on {mic}"),
            format!("ambiguous ticker {ticker} on {mic}"),
        );
    }

    // 3) ticker among listings
    let sql = format!(
        r#"
        SELECT id, ticker, exchange_mic, name, cik
        FROM companies
        WHERE {active_clause} AND upper(ticker) = upper($1)
        ORDER BY exchange_mic
        "#
    );
    let rows = sqlx::query(&sql).bind(ticker).fetch_all(db).await?;
    pick_unique(
        rows,
        format!("unresolved ticker {ticker}"),
        format!("ambiguous ticker {ticker}"),
    )
}

fn row_to_resolved(row: &sqlx::postgres::PgRow) -> ResolvedInstrument {
    ResolvedInstrument {
        instrument_id: row.get("id"),
        ticker: row.get("ticker"),
        exchange_mic: row.get("exchange_mic"),
        name: row.get("name"),
        cik: row.get("cik"),
    }
}

fn pick_unique(
    rows: Vec<sqlx::postgres::PgRow>,
    not_found: String,
    ambiguous: String,
) -> AppResult<ResolvedInstrument> {
    if rows.is_empty() {
        return Err(AppError::not_found(not_found));
    }
    if rows.len() > 1 {
        let candidates: Vec<ResolvedInstrument> = rows.iter().map(row_to_resolved).collect();
        return Err(AppError::conflict(
            ambiguous,
            serde_json::json!({ "candidates": candidates }),
        ));
    }
    Ok(row_to_resolved(&rows[0]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn conflict_includes_candidates_extension() {
        let err = AppError::conflict(
            "ambiguous ticker SHOP",
            serde_json::json!({
                "candidates": [{
                    "instrument_id": "01900000-0000-7000-8000-000000000201",
                    "ticker": "SHOP",
                    "exchange_mic": "XNAS",
                    "name": "Shopify Inc."
                }]
            }),
        );
        assert_eq!(err.status, StatusCode::CONFLICT);
        assert!(err.extensions.is_some());
    }
}
