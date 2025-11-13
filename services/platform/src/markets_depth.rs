//! M8 options / fixed income / private markets shells (demo corpus).

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use bhishma_common::DataPlane;
use bhishma_derivatives::{
    BlackScholesInput, BondDurationInput, ImpliedVolInput, black_scholes, bond_duration,
    implied_volatility,
};
use chrono::{NaiveDate, Utc};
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
        .route("/api/v1/options/chain", get(options_chain))
        .route("/api/v1/options/bs", post(run_bs))
        .route("/api/v1/options/iv", post(run_iv))
        .route("/api/v1/fixed-income/bonds", get(list_bonds))
        .route("/api/v1/fixed-income/duration", post(run_duration))
        .route("/api/v1/macro/series", get(list_macro))
        .route("/api/v1/macro/series/{series_id}", get(get_macro))
        .route("/api/v1/private-markets/companies", get(list_private_companies))
        .route("/api/v1/private-markets/deals", get(list_private_deals))
}

#[derive(Deserialize)]
struct ChainQuery {
    ticker: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct OptionRow {
    id: Uuid,
    underlying: String,
    expiry: NaiveDate,
    strike: String,
    option_type: String,
    bid: Option<String>,
    ask: Option<String>,
    last: Option<String>,
    iv: Option<String>,
    open_interest: i64,
    volume: i64,
}

#[derive(Serialize)]
struct ChainResponse {
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    options: Vec<OptionRow>,
}

async fn options_chain(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(q): Query<ChainQuery>,
) -> AppResult<Json<ChainResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(ChainResponse {
            data_plane: "live".into(),
            notice: "LIVE plane — options chain requires entitled vendor OPRA/feed; demo chain not served."
                .into(),
            as_of: Utc::now(),
            options: vec![],
        }));
    }

    let limit = q.limit.unwrap_or(100).clamp(1, 500);
    let ticker = q
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase());

    let rows = sqlx::query(
        r#"
        SELECT id, underlying, expiry, strike, option_type, bid, ask, last, iv,
               open_interest, volume
        FROM demo_options
        WHERE data_plane = 'demo'
          AND ($1::text IS NULL OR upper(underlying) = $1)
        ORDER BY underlying, expiry, strike::numeric, option_type
        LIMIT $2
        "#,
    )
    .bind(ticker)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ChainResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DEMO options chain — synthetic quotes/IV for product evaluation. Not OPRA.".into(),
        as_of: Utc::now(),
        options: rows
            .into_iter()
            .map(|r| OptionRow {
                id: r.get("id"),
                underlying: r.get("underlying"),
                expiry: r.get("expiry"),
                strike: r.get("strike"),
                option_type: r.get("option_type"),
                bid: r.try_get("bid").ok(),
                ask: r.try_get("ask").ok(),
                last: r.try_get("last").ok(),
                iv: r.try_get("iv").ok(),
                open_interest: r.get("open_interest"),
                volume: r.get("volume"),
            })
            .collect(),
    }))
}

#[derive(Serialize)]
struct BsResponse {
    data_plane: String,
    notice: String,
    result: bhishma_derivatives::BlackScholesOutput,
}

async fn run_bs(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(input): Json<BlackScholesInput>,
) -> AppResult<Json<BsResponse>> {
    let result = black_scholes(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(BsResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "Black-Scholes (bhishma-derivatives). Model estimate — not a live options mark."
            .into(),
        result,
    }))
}

#[derive(Serialize)]
struct IvResponse {
    data_plane: String,
    notice: String,
    result: bhishma_derivatives::ImpliedVolOutput,
}

async fn run_iv(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(input): Json<ImpliedVolInput>,
) -> AppResult<Json<IvResponse>> {
    let result = implied_volatility(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(IvResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "Implied volatility via bisection on Black-Scholes.".into(),
        result,
    }))
}

#[derive(Serialize)]
struct MacroSeriesDto {
    series_id: String,
    title: String,
    frequency: String,
    unit: String,
    latest_value: String,
    as_of: NaiveDate,
    source: String,
}

#[derive(Serialize)]
struct MacroListResponse {
    data_plane: String,
    notice: String,
    series: Vec<MacroSeriesDto>,
}

async fn list_macro(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<MacroListResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(MacroListResponse {
            data_plane: "live".into(),
            notice: "LIVE plane — macro requires entitled FRED/vendor sources; demo series not served."
                .into(),
            series: vec![],
        }));
    }
    let rows = sqlx::query(
        r#"
        SELECT series_id, title, frequency, unit, latest_value, as_of, source
        FROM macro_series WHERE data_plane = 'demo' ORDER BY series_id
        "#,
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(MacroListResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DEMO macro series — illustrative FRED-like stubs.".into(),
        series: rows
            .into_iter()
            .map(|r| MacroSeriesDto {
                series_id: r.get("series_id"),
                title: r.get("title"),
                frequency: r.get("frequency"),
                unit: r.get("unit"),
                latest_value: r.get("latest_value"),
                as_of: r.get("as_of"),
                source: r.get("source"),
            })
            .collect(),
    }))
}

async fn get_macro(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(series_id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::not_found("series not found"));
    }
    let meta = sqlx::query(
        r#"
        SELECT series_id, title, frequency, unit, latest_value, as_of, source
        FROM macro_series WHERE series_id = $1 AND data_plane = 'demo'
        "#,
    )
    .bind(&series_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("series not found"))?;
    let obs = sqlx::query(
        r#"
        SELECT obs_date, value FROM macro_observations
        WHERE series_id = $1 ORDER BY obs_date
        "#,
    )
    .bind(&series_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "series": {
            "series_id": meta.get::<String, _>("series_id"),
            "title": meta.get::<String, _>("title"),
            "frequency": meta.get::<String, _>("frequency"),
            "unit": meta.get::<String, _>("unit"),
            "latest_value": meta.get::<String, _>("latest_value"),
            "as_of": meta.get::<NaiveDate, _>("as_of"),
            "source": meta.get::<String, _>("source"),
        },
        "observations": obs.into_iter().map(|r| serde_json::json!({
            "date": r.get::<NaiveDate, _>("obs_date"),
            "value": r.get::<String, _>("value"),
        })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
struct BondQuery {
    sector: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct BondRow {
    id: Uuid,
    isin: String,
    issuer: String,
    ticker: Option<String>,
    coupon_rate: String,
    maturity: NaiveDate,
    frequency: i32,
    yield_rate: String,
    price: String,
    rating: Option<String>,
    currency: String,
    sector: Option<String>,
}

#[derive(Serialize)]
struct BondsResponse {
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    bonds: Vec<BondRow>,
}

async fn list_bonds(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(q): Query<BondQuery>,
) -> AppResult<Json<BondsResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(BondsResponse {
            data_plane: "live".into(),
            notice: "LIVE plane — bond marks require entitled FI sources; demo bonds not served."
                .into(),
            as_of: Utc::now(),
            bonds: vec![],
        }));
    }

    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let sector = q.sector.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let rows = sqlx::query(
        r#"
        SELECT id, isin, issuer, ticker, coupon_rate, maturity, frequency, yield_rate,
               price, rating, currency, sector
        FROM demo_bonds
        WHERE data_plane = 'demo'
          AND ($1::text IS NULL OR lower(coalesce(sector,'')) = lower($1))
        ORDER BY maturity
        LIMIT $2
        "#,
    )
    .bind(sector)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(BondsResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DEMO fixed income — illustrative bonds. Not a live TRACE/dealer feed.".into(),
        as_of: Utc::now(),
        bonds: rows
            .into_iter()
            .map(|r| BondRow {
                id: r.get("id"),
                isin: r.get("isin"),
                issuer: r.get("issuer"),
                ticker: r.try_get("ticker").ok(),
                coupon_rate: r.get("coupon_rate"),
                maturity: r.get("maturity"),
                frequency: r.get("frequency"),
                yield_rate: r.get("yield_rate"),
                price: r.get("price"),
                rating: r.try_get("rating").ok(),
                currency: r.get("currency"),
                sector: r.try_get("sector").ok(),
            })
            .collect(),
    }))
}

#[derive(Serialize)]
struct DurationResponse {
    data_plane: String,
    notice: String,
    result: bhishma_derivatives::BondDurationOutput,
}

async fn run_duration(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(input): Json<BondDurationInput>,
) -> AppResult<Json<DurationResponse>> {
    let result = bond_duration(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(DurationResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "Macaulay/modified duration + convexity (annualized coupon schedule MVP).".into(),
        result,
    }))
}

#[derive(Serialize)]
struct PrivateCompany {
    id: Uuid,
    name: String,
    sector: Option<String>,
    country: String,
    stage: Option<String>,
    last_valuation: Option<String>,
    currency: String,
    description: String,
}

#[derive(Serialize)]
struct PrivateCompaniesResponse {
    data_plane: String,
    notice: String,
    companies: Vec<PrivateCompany>,
}

async fn list_private_companies(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<PrivateCompaniesResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(PrivateCompaniesResponse {
            data_plane: "live".into(),
            notice: "LIVE plane — private markets require licensed data; demo names not served."
                .into(),
            companies: vec![],
        }));
    }

    let rows = sqlx::query(
        r#"
        SELECT id, name, sector, country, stage, last_valuation, currency, description
        FROM private_companies
        WHERE data_plane = 'demo'
        ORDER BY name
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(PrivateCompaniesResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DEMO private markets — curated stubs. Licensing required for production coverage."
            .into(),
        companies: rows
            .into_iter()
            .map(|r| PrivateCompany {
                id: r.get("id"),
                name: r.get("name"),
                sector: r.try_get("sector").ok(),
                country: r.get("country"),
                stage: r.try_get("stage").ok(),
                last_valuation: r.try_get("last_valuation").ok(),
                currency: r.get("currency"),
                description: r.get("description"),
            })
            .collect(),
    }))
}

#[derive(Serialize)]
struct PrivateDeal {
    id: Uuid,
    company_id: Option<Uuid>,
    company_name: String,
    deal_type: String,
    announced_date: Option<NaiveDate>,
    amount: Option<String>,
    currency: String,
    investors: Vec<String>,
    synopsis: String,
}

#[derive(Serialize)]
struct PrivateDealsResponse {
    data_plane: String,
    notice: String,
    deals: Vec<PrivateDeal>,
}

async fn list_private_deals(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<PrivateDealsResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(PrivateDealsResponse {
            data_plane: "live".into(),
            notice: "LIVE plane — private deal wire requires licensed sources; demo deals not served."
                .into(),
            deals: vec![],
        }));
    }

    let rows = sqlx::query(
        r#"
        SELECT id, company_id, company_name, deal_type, announced_date, amount, currency,
               investors, synopsis
        FROM private_deals
        WHERE data_plane = 'demo'
        ORDER BY announced_date DESC NULLS LAST
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(PrivateDealsResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DEMO private deals — illustrative financings only.".into(),
        deals: rows
            .into_iter()
            .map(|r| PrivateDeal {
                id: r.get("id"),
                company_id: r.try_get("company_id").ok(),
                company_name: r.get("company_name"),
                deal_type: r.get("deal_type"),
                announced_date: r.try_get("announced_date").ok(),
                amount: r.try_get("amount").ok(),
                currency: r.get("currency"),
                investors: r.get("investors"),
                synopsis: r.get("synopsis"),
            })
            .collect(),
    }))
}
