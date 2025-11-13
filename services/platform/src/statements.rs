//! M3 normalized statement facts shell (BH-E041).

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
    Router::new().route(
        "/api/v1/companies/{key}/statements",
        get(company_statements),
    )
}

#[derive(Deserialize)]
struct StatementsQuery {
    statement: Option<String>,
}

#[derive(Serialize)]
struct StatementFact {
    line_item: String,
    value: String,
    unit: String,
    period_end: NaiveDate,
    fiscal_year: i32,
    fiscal_period: String,
    statement: String,
}

#[derive(Serialize)]
struct StatementsResponse {
    ticker: String,
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    facts: Vec<StatementFact>,
}

async fn company_statements(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(key): Path<String>,
    Query(query): Query<StatementsQuery>,
) -> AppResult<Json<StatementsResponse>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(StatementsResponse {
            ticker: key,
            data_plane: "live".into(),
            notice: "LIVE plane — demo statement facts are not served; EDGAR-normalized facts land after extractor hardening.".into(),
            as_of: Utc::now(),
            facts: vec![],
        }));
    }

    let company = sqlx::query(
        r#"
        SELECT id, ticker FROM companies
        WHERE is_active = TRUE AND (upper(ticker) = upper($1) OR id::text = $1)
        LIMIT 1
        "#,
    )
    .bind(key.trim())
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found(format!("company not found: {key}")))?;

    let id: Uuid = company.get("id");
    let ticker: String = company.get("ticker");
    let statement = query
        .statement
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase());

    let rows = sqlx::query(
        r#"
        SELECT line_item, value::text AS value, unit, period_end, fiscal_year, fiscal_period, statement
        FROM statement_facts
        WHERE instrument_id = $1
          AND ($2::text IS NULL OR statement = $2)
        ORDER BY period_end DESC, statement, line_item
        "#,
    )
    .bind(id)
    .bind(statement.as_deref())
    .fetch_all(&state.db)
    .await?;

    let facts = rows
        .into_iter()
        .map(|row| StatementFact {
            line_item: row.get("line_item"),
            value: row.get("value"),
            unit: row.get("unit"),
            period_end: row.get("period_end"),
            fiscal_year: row.get("fiscal_year"),
            fiscal_period: row.get("fiscal_period"),
            statement: row.get("statement"),
        })
        .collect();

    Ok(Json(StatementsResponse {
        ticker,
        data_plane: user.data_plane.as_str().into(),
        notice: "DEMO/SANDBOX statement facts — curated normalized seed (USD millions). Not audited financials."
            .into(),
        as_of: Utc::now(),
        facts,
    }))
}
