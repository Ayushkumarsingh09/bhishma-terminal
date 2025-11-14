//! M3 screening MVP (BH-E042) — filter companies by sector + statement revenue.

use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use bhishma_common::DataPlane;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::{auth::AuthContext, error::AppResult, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/screen", get(screen))
}

#[derive(Deserialize)]
struct ScreenQuery {
    sector: Option<String>,
    min_revenue: Option<String>,
}

#[derive(Serialize)]
struct ScreenHit {
    ticker: String,
    name: String,
    sector: String,
    revenue: Option<String>,
    net_income: Option<String>,
}

#[derive(Serialize)]
struct ScreenResponse {
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    results: Vec<ScreenHit>,
}

async fn screen(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(query): Query<ScreenQuery>,
) -> AppResult<Json<ScreenResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(ScreenResponse {
            data_plane: "live".into(),
            notice: "LIVE screening requires entitled fundamentals — demo statement screen is disabled."
                .into(),
            as_of: Utc::now(),
            results: vec![],
        }));
    }

    let sector = query
        .sector
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let min_rev = query
        .min_revenue
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse::<f64>().ok());

    let rows = sqlx::query(
        r#"
        SELECT c.ticker, c.name, c.sector,
               rev.value::text AS revenue,
               ni.value::text AS net_income
        FROM companies c
        LEFT JOIN LATERAL (
          SELECT value FROM statement_facts
          WHERE instrument_id = c.id AND statement = 'income' AND line_item = 'revenue'
          ORDER BY period_end DESC LIMIT 1
        ) rev ON TRUE
        LEFT JOIN LATERAL (
          SELECT value FROM statement_facts
          WHERE instrument_id = c.id AND statement = 'income' AND line_item = 'net_income'
          ORDER BY period_end DESC LIMIT 1
        ) ni ON TRUE
        WHERE c.is_active = TRUE
          AND ($1::text IS NULL OR c.sector ILIKE '%' || $1 || '%')
        ORDER BY c.ticker
        "#,
    )
    .bind(sector)
    .fetch_all(&state.db)
    .await?;

    let mut results: Vec<ScreenHit> = rows
        .into_iter()
        .map(|row| ScreenHit {
            ticker: row.get("ticker"),
            name: row.get("name"),
            sector: row.get("sector"),
            revenue: row.try_get("revenue").ok(),
            net_income: row.try_get("net_income").ok(),
        })
        .collect();

    if let Some(min) = min_rev {
        results.retain(|r| {
            r.revenue
                .as_deref()
                .and_then(|v| v.parse::<f64>().ok())
                .map(|v| v >= min)
                .unwrap_or(false)
        });
    }

    Ok(Json(ScreenResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DEMO/SANDBOX screen — uses curated statement_facts. Revenue filter in USD millions."
            .into(),
        as_of: Utc::now(),
        results,
    }))
}
