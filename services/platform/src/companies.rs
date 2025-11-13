use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use bhishma_common::{DataPlane, InstrumentId};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AuthContext,
    error::{AppError, AppResult},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/companies", get(list_companies))
        .route("/api/v1/companies/{key}", get(get_company))
        .route("/api/v1/companies/{key}/history", get(company_history))
        .route("/api/v1/symbology/resolve", get(resolve_symbology))
}

#[derive(Serialize)]
struct CompanyListItem {
    id: Uuid,
    ticker: String,
    name: String,
    exchange_mic: String,
    sector: String,
    industry: String,
}

#[derive(Serialize)]
struct CompanyListResponse {
    data_plane: String,
    companies: Vec<CompanyListItem>,
}

async fn list_companies(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<CompanyListResponse>> {
    let rows = sqlx::query(
        r#"
        SELECT id, ticker, name, exchange_mic, sector, industry
        FROM companies
        WHERE is_active = TRUE
        ORDER BY ticker
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(CompanyListResponse {
        data_plane: user.data_plane.as_str().into(),
        companies: rows
            .into_iter()
            .map(|r| CompanyListItem {
                id: r.get("id"),
                ticker: r.get("ticker"),
                name: r.get("name"),
                exchange_mic: r.get("exchange_mic"),
                sector: r.get("sector"),
                industry: r.get("industry"),
            })
            .collect(),
    }))
}

#[derive(Serialize)]
struct QuoteDto {
    last_price: String,
    change_pct: String,
    volume: i64,
    as_of: chrono::DateTime<Utc>,
}

#[derive(Serialize)]
struct CompanyProfile {
    id: Uuid,
    ticker: String,
    name: String,
    exchange_mic: String,
    sector: String,
    industry: String,
    country: String,
    cik: Option<String>,
    website: String,
    employees: Option<i32>,
    summary: String,
    data_plane: String,
    notice: String,
    quote: Option<QuoteDto>,
}

async fn load_company_row(
    state: &AppState,
    key: &str,
) -> AppResult<sqlx::postgres::PgRow> {
    let key = key.trim();
    if key.is_empty() {
        return Err(AppError::bad_request("company key required"));
    }

    if let Ok(id) = Uuid::parse_str(key) {
        let row = sqlx::query(
            r#"
            SELECT id, ticker, name, exchange_mic, sector, industry, country, cik, website, employees, summary
            FROM companies
            WHERE id = $1 AND is_active = TRUE
            "#,
        )
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
        return row.ok_or_else(|| AppError::not_found("company not found"));
    }

    let row = sqlx::query(
        r#"
        SELECT id, ticker, name, exchange_mic, sector, industry, country, cik, website, employees, summary
        FROM companies
        WHERE upper(ticker) = upper($1) AND is_active = TRUE
        ORDER BY exchange_mic
        LIMIT 1
        "#,
    )
    .bind(key)
    .fetch_optional(&state.db)
    .await?;
    row.ok_or_else(|| AppError::not_found(format!("company not found: {key}")))
}

async fn get_company(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(key): Path<String>,
) -> AppResult<Json<CompanyProfile>> {
    let row = load_company_row(&state, &key).await?;
    let id: Uuid = row.get("id");
    let ticker: String = row.get("ticker");

    let quote = match state.market_access(&user).await? {
        crate::state::MarketAccess::Granted { port, .. } => port
            .get_quote(InstrumentId::new(id))
            .await?
            .map(|q| QuoteDto {
                last_price: q.last_price,
                change_pct: q.change_pct,
                volume: q.volume,
                as_of: q.as_of,
            }),
        crate::state::MarketAccess::Denied { .. } => None,
    };

    let notice = match user.data_plane {
        DataPlane::Demo => "DEMO/profile seed content — not a live Capital IQ extract.".into(),
        DataPlane::Sandbox => {
            "SANDBOX profile seed + delayed quotes — evaluation plane, not entitled live data.".into()
        }
        DataPlane::Live => {
            "LIVE plane — profile seed may show; quotes require entitlements (not served as fake)."
                .into()
        }
    };

    Ok(Json(CompanyProfile {
        id,
        ticker,
        name: row.get("name"),
        exchange_mic: row.get("exchange_mic"),
        sector: row.get("sector"),
        industry: row.get("industry"),
        country: row.get("country"),
        cik: row.get("cik"),
        website: row.get("website"),
        employees: row.get("employees"),
        summary: row.get("summary"),
        data_plane: user.data_plane.as_str().into(),
        notice,
        quote,
    }))
}

#[derive(Deserialize)]
struct HistoryQuery {
    range: Option<String>,
}

#[derive(Serialize)]
struct HistoryBar {
    time: String,
    open: String,
    high: String,
    low: String,
    close: String,
    volume: i64,
}

#[derive(Serialize)]
struct HistoryResponse {
    ticker: String,
    data_plane: String,
    notice: String,
    bars: Vec<HistoryBar>,
}

fn range_to_days(range: Option<&str>) -> i64 {
    match range.map(|s| s.to_ascii_uppercase()).as_deref() {
        Some("1M") => 22,
        Some("3M") => 66,
        Some("6M") => 132,
        Some("5Y") => 1000,
        _ => 252, // 1Y default
    }
}

async fn company_history(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(key): Path<String>,
    Query(query): Query<HistoryQuery>,
) -> AppResult<Json<HistoryResponse>> {
    let market = match state.market_access(&user).await? {
        crate::state::MarketAccess::Granted { port, .. } => port,
        crate::state::MarketAccess::Denied { notice } => {
            return Ok(Json(HistoryResponse {
                ticker: key,
                data_plane: user.data_plane.as_str().into(),
                notice,
                bars: vec![],
            }));
        }
    };

    let row = load_company_row(&state, &key).await?;
    let id: Uuid = row.get("id");
    let ticker: String = row.get("ticker");
    let days = range_to_days(query.range.as_deref());
    let bars = market
        .list_ohlc(InstrumentId::new(id), days)
        .await?
        .into_iter()
        .map(|b| HistoryBar {
            time: b.trade_date.to_string(),
            open: b.open,
            high: b.high,
            low: b.low,
            close: b.close,
            volume: b.volume,
        })
        .collect();

    let notice = match user.data_plane {
        DataPlane::Demo => "DEMO synthetic OHLC derived from seed quotes — not exchange data.".into(),
        DataPlane::Sandbox => {
            "SANDBOX OHLC from seed corpus (evaluation) — not exchange redistribution.".into()
        }
        DataPlane::Live => "LIVE OHLC requires entitled vendor adapters.".into(),
    };

    Ok(Json(HistoryResponse {
        ticker,
        data_plane: user.data_plane.as_str().into(),
        notice,
        bars,
    }))
}

#[derive(Deserialize)]
struct ResolveQuery {
    ticker: Option<String>,
    exchange_mic: Option<String>,
    cik: Option<String>,
    #[serde(default)]
    include_delisted: bool,
}

#[derive(Serialize)]
struct ResolveResponse {
    instrument_id: Uuid,
    ticker: String,
    exchange_mic: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cik: Option<String>,
}

async fn resolve_symbology(
    State(state): State<AppState>,
    AuthContext(_user): AuthContext,
    Query(query): Query<ResolveQuery>,
) -> AppResult<Json<ResolveResponse>> {
    let resolved = crate::symbology::resolve_instrument(
        &state.db,
        crate::symbology::ResolveParams {
            ticker: query.ticker.as_deref(),
            exchange_mic: query.exchange_mic.as_deref(),
            cik: query.cik.as_deref(),
            include_delisted: query.include_delisted,
        },
    )
    .await?;

    Ok(Json(ResolveResponse {
        instrument_id: resolved.instrument_id,
        ticker: resolved.ticker,
        exchange_mic: resolved.exchange_mic,
        name: resolved.name,
        cik: resolved.cik,
    }))
}
