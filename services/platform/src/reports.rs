//! M7 report jobs — company brief PDF stored in object store.

use axum::{
    Json, Router,
    body::Body,
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AuthContext,
    error::{AppError, AppResult},
    report_pdf::build_simple_pdf,
    report_pptx::build_simple_pptx,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/reports", get(list_reports).post(create_report))
        .route("/api/v1/reports/{id}", get(get_report))
        .route("/api/v1/reports/{id}/download", get(download_report))
}

#[derive(Serialize)]
struct ReportJobDto {
    id: Uuid,
    report_type: String,
    title: String,
    status: String,
    object_key: Option<String>,
    content_type: Option<String>,
    byte_size: Option<i64>,
    error: Option<String>,
    data_plane: String,
    created_at: chrono::DateTime<Utc>,
    completed_at: Option<chrono::DateTime<Utc>>,
}

fn map_job(r: sqlx::postgres::PgRow) -> ReportJobDto {
    ReportJobDto {
        id: r.get("id"),
        report_type: r.get("report_type"),
        title: r.get("title"),
        status: r.get("status"),
        object_key: r.try_get("object_key").ok(),
        content_type: r.try_get("content_type").ok(),
        byte_size: r.try_get("byte_size").ok(),
        error: r.try_get("error").ok(),
        data_plane: r.get("data_plane"),
        created_at: r.get("created_at"),
        completed_at: r.try_get("completed_at").ok(),
    }
}

#[derive(Serialize)]
struct ListResponse {
    data_plane: String,
    notice: String,
    jobs: Vec<ReportJobDto>,
}

async fn list_reports(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<ListResponse>> {
    let rows = sqlx::query(
        r#"
        SELECT id, report_type, title, status, object_key, content_type, byte_size,
               error, data_plane, created_at, completed_at
        FROM report_jobs
        WHERE user_id = $1 AND org_id = $2
        ORDER BY created_at DESC
        LIMIT 50
        "#,
    )
    .bind(user.id)
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ListResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "Report jobs — PDF company briefs stored in object store (local/MinIO).".into(),
        jobs: rows.into_iter().map(map_job).collect(),
    }))
}

#[derive(Deserialize)]
struct CreateBody {
    report_type: Option<String>,
    ticker: Option<String>,
}

async fn create_report(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<CreateBody>,
) -> AppResult<Json<ReportJobDto>> {
    let report_type = body
        .report_type
        .as_deref()
        .unwrap_or("company_brief")
        .trim()
        .to_owned();
    if report_type != "company_brief" && report_type != "company_brief_pptx" {
        return Err(AppError::bad_request(
            "supported report_type: company_brief | company_brief_pptx",
        ));
    }
    let ticker = body
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase())
        .ok_or_else(|| AppError::bad_request("ticker required"))?;

    let company = sqlx::query(
        r#"
        SELECT c.id, c.ticker, c.name, c.sector, c.industry, c.exchange_mic,
               q.last_price::text AS last_price, q.change_pct::text AS change_pct
        FROM companies c
        LEFT JOIN demo_quotes q ON q.instrument_id = c.id
        WHERE upper(c.ticker) = $1 AND c.is_active = TRUE
        LIMIT 1
        "#,
    )
    .bind(&ticker)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found(format!("ticker not found: {ticker}")))?;

    let id = Uuid::now_v7();
    let title = format!(
        "{} Company Brief — {}",
        company.get::<String, _>("ticker"),
        Utc::now().format("%Y-%m-%d")
    );
    let params = serde_json::json!({ "ticker": ticker });

    sqlx::query(
        r#"
        INSERT INTO report_jobs (id, org_id, user_id, report_type, title, status, params, data_plane)
        VALUES ($1, $2, $3, $4, $5, 'running', $6, $7)
        "#,
    )
    .bind(id)
    .bind(user.org_id)
    .bind(user.id)
    .bind(&report_type)
    .bind(&title)
    .bind(params)
    .bind(user.data_plane.as_str())
    .execute(&state.db)
    .await?;

    let mut lines = vec![
        format!("Generated: {}", Utc::now().to_rfc3339()),
        format!("Data plane: {}", user.data_plane.as_str()),
        format!("Ticker: {}", company.get::<String, _>("ticker")),
        format!("Name: {}", company.get::<String, _>("name")),
        format!("Exchange: {}", company.get::<String, _>("exchange_mic")),
        format!("Sector: {}", company.get::<String, _>("sector")),
        format!("Industry: {}", company.get::<String, _>("industry")),
        String::new(),
        "Market (seed/demo marks when available):".into(),
        format!(
            "  Last: {}",
            company
                .try_get::<String, _>("last_price")
                .unwrap_or_else(|_| "n/a".into())
        ),
        format!(
            "  Chg%: {}",
            company
                .try_get::<String, _>("change_pct")
                .unwrap_or_else(|_| "n/a".into())
        ),
        String::new(),
        "Disclaimer: Demo report pack for product evaluation. Not investment advice.".into(),
    ];

    // Attach a few research chunk titles when present (demo corpus).
    let chunks = sqlx::query(
        r#"
        SELECT title, source_type FROM research_chunks
        WHERE data_plane = 'demo' AND upper(coalesce(ticker,'')) = $1
        ORDER BY published_at DESC NULLS LAST
        LIMIT 5
        "#,
    )
    .bind(&ticker)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    if !chunks.is_empty() {
        lines.push(String::new());
        lines.push("Related research corpus (demo):".into());
        for c in chunks {
            lines.push(format!(
                "  - [{}] {}",
                c.get::<String, _>("source_type"),
                c.get::<String, _>("title")
            ));
        }
    }

    let (bytes, object_key, content_type) = if report_type == "company_brief_pptx" {
        let pptx = build_simple_pptx(&title, &lines)
            .map_err(|e| AppError::internal(format!("pptx build failed: {e}")))?;
        (
            pptx,
            format!("reports/{}/{}.pptx", user.org_id, id),
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        )
    } else {
        (
            build_simple_pdf(&title, &lines),
            format!("reports/{}/{}.pdf", user.org_id, id),
            "application/pdf",
        )
    };
    let byte_size = bytes.len() as i64;

    match state.objects.put_bytes(&object_key, bytes).await {
        Ok(()) => {
            let row = sqlx::query(
                r#"
                UPDATE report_jobs SET
                  status = 'completed',
                  object_key = $2,
                  content_type = $4,
                  byte_size = $3,
                  completed_at = NOW()
                WHERE id = $1
                RETURNING id, report_type, title, status, object_key, content_type, byte_size,
                          error, data_plane, created_at, completed_at
                "#,
            )
            .bind(id)
            .bind(&object_key)
            .bind(byte_size)
            .bind(content_type)
            .fetch_one(&state.db)
            .await?;
            Ok(Json(map_job(row)))
        }
        Err(e) => {
            let msg = e.message.clone();
            let row = sqlx::query(
                r#"
                UPDATE report_jobs SET status = 'failed', error = $2, completed_at = NOW()
                WHERE id = $1
                RETURNING id, report_type, title, status, object_key, content_type, byte_size,
                          error, data_plane, created_at, completed_at
                "#,
            )
            .bind(id)
            .bind(&msg)
            .fetch_one(&state.db)
            .await?;
            Ok(Json(map_job(row)))
        }
    }
}

async fn get_report(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ReportJobDto>> {
    let row = sqlx::query(
        r#"
        SELECT id, report_type, title, status, object_key, content_type, byte_size,
               error, data_plane, created_at, completed_at
        FROM report_jobs
        WHERE id = $1 AND user_id = $2 AND org_id = $3
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.org_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("report not found"))?;
    Ok(Json(map_job(row)))
}

async fn download_report(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Response> {
    let row = sqlx::query(
        r#"
        SELECT status, object_key, content_type, title
        FROM report_jobs
        WHERE id = $1 AND user_id = $2 AND org_id = $3
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.org_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("report not found"))?;

    let status: String = row.get("status");
    if status != "completed" {
        return Err(AppError::bad_request("report not ready"));
    }
    let key: String = row
        .try_get("object_key")
        .map_err(|_| AppError::not_found("object missing"))?;
    let bytes = state.objects.get_bytes(&key).await?;
    let content_type: String = row
        .try_get("content_type")
        .unwrap_or_else(|_| "application/pdf".into());
    let title: String = row.get("title");
    let ext = if content_type.contains("presentation") {
        "pptx"
    } else {
        "pdf"
    };
    let filename = format!("{}.{ext}", title.replace(['/', '\\', ':', ' '], "_"));

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        Body::from(bytes),
    )
        .into_response())
}
