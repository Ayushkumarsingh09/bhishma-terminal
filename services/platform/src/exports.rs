//! XLSX exports for statements (BH-E041).

use axum::{
    Router,
    body::Body,
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use bhishma_common::DataPlane;
use rust_xlsxwriter::Workbook;
use serde::Deserialize;
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AuthContext,
    error::{AppError, AppResult},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/companies/{key}/statements/export.xlsx",
        get(export_statements_xlsx),
    )
}

#[derive(Deserialize)]
struct ExportQuery {
    statement: Option<String>,
}

async fn export_statements_xlsx(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(key): Path<String>,
    Query(query): Query<ExportQuery>,
) -> AppResult<Response> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::not_found(
            "LIVE plane — demo statement export is disabled",
        ));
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
        SELECT statement, line_item, value::text AS value, unit, period_end, fiscal_year, fiscal_period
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

    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let headers = [
        "statement",
        "line_item",
        "value",
        "unit",
        "period_end",
        "fiscal_year",
        "fiscal_period",
        "data_plane",
    ];
    for (c, h) in headers.iter().enumerate() {
        sheet
            .write_string(0, c as u16, *h)
            .map_err(|e| AppError::internal(e.to_string()))?;
    }
    for (i, row) in rows.iter().enumerate() {
        let r = (i + 1) as u32;
        let period_end: chrono::NaiveDate = row.get("period_end");
        let fiscal_year: i32 = row.get("fiscal_year");
        sheet
            .write_string(r, 0, row.get::<String, _>("statement"))
            .map_err(|e| AppError::internal(e.to_string()))?;
        sheet
            .write_string(r, 1, row.get::<String, _>("line_item"))
            .map_err(|e| AppError::internal(e.to_string()))?;
        sheet
            .write_string(r, 2, row.get::<String, _>("value"))
            .map_err(|e| AppError::internal(e.to_string()))?;
        sheet
            .write_string(r, 3, row.get::<String, _>("unit"))
            .map_err(|e| AppError::internal(e.to_string()))?;
        sheet
            .write_string(r, 4, period_end.to_string())
            .map_err(|e| AppError::internal(e.to_string()))?;
        sheet
            .write_number(r, 5, fiscal_year as f64)
            .map_err(|e| AppError::internal(e.to_string()))?;
        sheet
            .write_string(r, 6, row.get::<String, _>("fiscal_period"))
            .map_err(|e| AppError::internal(e.to_string()))?;
        sheet
            .write_string(r, 7, user.data_plane.as_str())
            .map_err(|e| AppError::internal(e.to_string()))?;
    }

    let bytes = workbook
        .save_to_buffer()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let filename = format!("{ticker}-statements.xlsx");

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        )
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()))
}
