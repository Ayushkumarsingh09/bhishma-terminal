//! M6 deal database + IPO pipeline (demo seed).

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use bhishma_common::DataPlane;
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
        .route("/api/v1/deals", get(list_deals))
        .route("/api/v1/deals/{id}", get(get_deal))
        .route("/api/v1/ipo", get(list_ipos))
        .route("/api/v1/ipo/{id}", get(get_ipo))
}

#[derive(Deserialize)]
struct DealQuery {
    status: Option<String>,
    sector: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct DealDto {
    id: Uuid,
    acquirer_name: String,
    acquirer_ticker: Option<String>,
    target_name: String,
    target_ticker: Option<String>,
    status: String,
    announced_date: NaiveDate,
    closed_date: Option<NaiveDate>,
    deal_value: String,
    currency: String,
    consideration: String,
    sector: Option<String>,
    ev_ebitda: Option<String>,
    ev_revenue: Option<String>,
    synopsis: String,
}

#[derive(Serialize)]
struct DealsResponse {
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    deals: Vec<DealDto>,
}

fn plane_notice(plane: DataPlane) -> String {
    match plane {
        DataPlane::Demo => {
            "DEMO deals — curated precedent stubs. Not a live M&A wire.".into()
        }
        DataPlane::Sandbox => {
            "SANDBOX deals — demo precedents for evaluation.".into()
        }
        DataPlane::Live => {
            "LIVE plane — deal wire requires entitled vendor sources; demo precedents are not served."
                .into()
        }
    }
}

fn map_deal(r: sqlx::postgres::PgRow) -> DealDto {
    DealDto {
        id: r.get("id"),
        acquirer_name: r.get("acquirer_name"),
        acquirer_ticker: r.try_get("acquirer_ticker").ok(),
        target_name: r.get("target_name"),
        target_ticker: r.try_get("target_ticker").ok(),
        status: r.get("status"),
        announced_date: r.get("announced_date"),
        closed_date: r.try_get("closed_date").ok(),
        deal_value: r.get("deal_value"),
        currency: r.get("currency"),
        consideration: r.get("consideration"),
        sector: r.try_get("sector").ok(),
        ev_ebitda: r.try_get("ev_ebitda").ok(),
        ev_revenue: r.try_get("ev_revenue").ok(),
        synopsis: r.get("synopsis"),
    }
}

async fn list_deals(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(q): Query<DealQuery>,
) -> AppResult<Json<DealsResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(DealsResponse {
            data_plane: "live".into(),
            notice: plane_notice(DataPlane::Live),
            as_of: Utc::now(),
            deals: vec![],
        }));
    }

    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let status = q.status.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let sector = q.sector.as_deref().map(str::trim).filter(|s| !s.is_empty());

    let rows = sqlx::query(
        r#"
        SELECT id, acquirer_name, acquirer_ticker, target_name, target_ticker, status,
               announced_date, closed_date, deal_value, currency, consideration, sector,
               ev_ebitda, ev_revenue, synopsis
        FROM deals
        WHERE data_plane = 'demo'
          AND ($1::text IS NULL OR lower(status) = lower($1))
          AND ($2::text IS NULL OR lower(coalesce(sector,'')) = lower($2))
        ORDER BY announced_date DESC
        LIMIT $3
        "#,
    )
    .bind(status)
    .bind(sector)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(DealsResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: plane_notice(user.data_plane),
        as_of: Utc::now(),
        deals: rows.into_iter().map(map_deal).collect(),
    }))
}

async fn get_deal(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::not_found("deal not found"));
    }
    let row = sqlx::query(
        r#"
        SELECT id, acquirer_name, acquirer_ticker, target_name, target_ticker, status,
               announced_date, closed_date, deal_value, currency, consideration, sector,
               ev_ebitda, ev_revenue, synopsis
        FROM deals WHERE id = $1 AND data_plane = 'demo'
        "#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("deal not found"))?;

    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": plane_notice(user.data_plane),
        "deal": map_deal(row),
    })))
}

#[derive(Deserialize)]
struct IpoQuery {
    status: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct IpoDto {
    id: Uuid,
    company_name: String,
    expected_ticker: Option<String>,
    status: String,
    sector: Option<String>,
    exchange: Option<String>,
    filing_date: Option<NaiveDate>,
    expected_price_low: Option<String>,
    expected_price_high: Option<String>,
    shares_offered: Option<String>,
    deal_size: Option<String>,
    lead_underwriters: Vec<String>,
    synopsis: String,
}

#[derive(Serialize)]
struct IpoResponse {
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    ipos: Vec<IpoDto>,
}

fn map_ipo(r: sqlx::postgres::PgRow) -> IpoDto {
    IpoDto {
        id: r.get("id"),
        company_name: r.get("company_name"),
        expected_ticker: r.try_get("expected_ticker").ok(),
        status: r.get("status"),
        sector: r.try_get("sector").ok(),
        exchange: r.try_get("exchange").ok(),
        filing_date: r.try_get("filing_date").ok(),
        expected_price_low: r.try_get("expected_price_low").ok(),
        expected_price_high: r.try_get("expected_price_high").ok(),
        shares_offered: r.try_get("shares_offered").ok(),
        deal_size: r.try_get("deal_size").ok(),
        lead_underwriters: r.get("lead_underwriters"),
        synopsis: r.get("synopsis"),
    }
}

async fn list_ipos(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(q): Query<IpoQuery>,
) -> AppResult<Json<IpoResponse>> {
    let notice = match user.data_plane {
        DataPlane::Demo => "DEMO IPO pipeline — curated stubs. Not a live calendar.".into(),
        DataPlane::Sandbox => "SANDBOX IPO pipeline — demo names for evaluation.".into(),
        DataPlane::Live => {
            "LIVE plane — IPO calendar requires entitled sources; demo names are not served.".into()
        }
    };
    if user.data_plane == DataPlane::Live {
        return Ok(Json(IpoResponse {
            data_plane: "live".into(),
            notice,
            as_of: Utc::now(),
            ipos: vec![],
        }));
    }

    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let status = q.status.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let rows = sqlx::query(
        r#"
        SELECT id, company_name, expected_ticker, status, sector, exchange, filing_date,
               expected_price_low, expected_price_high, shares_offered, deal_size,
               lead_underwriters, synopsis
        FROM ipo_pipeline
        WHERE data_plane = 'demo'
          AND ($1::text IS NULL OR lower(status) = lower($1))
        ORDER BY filing_date DESC NULLS LAST
        LIMIT $2
        "#,
    )
    .bind(status)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(IpoResponse {
        data_plane: user.data_plane.as_str().into(),
        notice,
        as_of: Utc::now(),
        ipos: rows.into_iter().map(map_ipo).collect(),
    }))
}

async fn get_ipo(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::not_found("ipo not found"));
    }
    let row = sqlx::query(
        r#"
        SELECT id, company_name, expected_ticker, status, sector, exchange, filing_date,
               expected_price_low, expected_price_high, shares_offered, deal_size,
               lead_underwriters, synopsis
        FROM ipo_pipeline WHERE id = $1 AND data_plane = 'demo'
        "#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("ipo not found"))?;

    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": "DEMO IPO detail — illustrative only.",
        "ipo": map_ipo(row),
    })))
}
