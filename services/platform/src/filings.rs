//! M3 filings metadata + EDGAR submissions ingest stub (BH-E040).

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use bhishma_common::DataPlane;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::{AuthContext, require_role},
    error::{AppError, AppResult},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/filings", get(list_filings))
        .route("/api/v1/filings/{id}", get(get_filing))
        .route("/api/v1/admin/filings/ingest", post(ingest_filings))
}

#[derive(Deserialize)]
struct FilingsQuery {
    ticker: Option<String>,
    form: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct FilingDto {
    id: Uuid,
    instrument_id: Option<Uuid>,
    ticker: Option<String>,
    cik: String,
    accession_number: String,
    form_type: String,
    filing_date: NaiveDate,
    primary_document: Option<String>,
    object_key: Option<String>,
    source: String,
    data_plane: String,
    title: String,
}

#[derive(Serialize)]
struct FilingsResponse {
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    filings: Vec<FilingDto>,
}

async fn list_filings(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(query): Query<FilingsQuery>,
) -> AppResult<Json<FilingsResponse>> {
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let ticker = query
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase());
    let form = query
        .form
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase());

    // Live orgs only see non-demo_seed rows (or empty until EDGAR ingest).
    let allow_demo_seed = matches!(user.data_plane, DataPlane::Demo | DataPlane::Sandbox);

    let rows = sqlx::query(
        r#"
        SELECT f.id, f.instrument_id, c.ticker, f.cik, f.accession_number, f.form_type,
               f.filing_date, f.primary_document, f.object_key, f.source, f.data_plane, f.title
        FROM filings f
        LEFT JOIN companies c ON c.id = f.instrument_id
        WHERE ($1::text IS NULL OR upper(c.ticker) = upper($1))
          AND ($2::text IS NULL OR upper(f.form_type) = upper($2))
          AND ($3::bool OR f.source <> 'demo_seed')
        ORDER BY f.filing_date DESC, f.created_at DESC
        LIMIT $4
        "#,
    )
    .bind(ticker.as_deref())
    .bind(form.as_deref())
    .bind(allow_demo_seed)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    let filings = rows
        .into_iter()
        .map(|row| FilingDto {
            id: row.get("id"),
            instrument_id: row.get("instrument_id"),
            ticker: row.get("ticker"),
            cik: row.get("cik"),
            accession_number: row.get("accession_number"),
            form_type: row.get("form_type"),
            filing_date: row.get("filing_date"),
            primary_document: row.get("primary_document"),
            object_key: row.get("object_key"),
            source: row.get("source"),
            data_plane: row.get("data_plane"),
            title: row.get("title"),
        })
        .collect::<Vec<_>>();

    let notice = match user.data_plane {
        DataPlane::Demo => {
            "DEMO filings shell — curated metadata stubs. EDGAR ingest available via admin API.".into()
        }
        DataPlane::Sandbox => {
            "SANDBOX filings — demo stubs plus any EDGAR ingest runs for evaluation.".into()
        }
        DataPlane::Live => {
            "LIVE filings — demo_seed hidden; use EDGAR ingest for regulatory metadata.".into()
        }
    };

    Ok(Json(FilingsResponse {
        data_plane: user.data_plane.as_str().into(),
        notice,
        as_of: Utc::now(),
        filings,
    }))
}

async fn get_filing(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FilingDto>> {
    let row = sqlx::query(
        r#"
        SELECT f.id, f.instrument_id, c.ticker, f.cik, f.accession_number, f.form_type,
               f.filing_date, f.primary_document, f.object_key, f.source, f.data_plane, f.title
        FROM filings f
        LEFT JOIN companies c ON c.id = f.instrument_id
        WHERE f.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("filing not found"))?;

    let source: String = row.get("source");
    if source == "demo_seed" && user.data_plane == DataPlane::Live {
        return Err(AppError::not_found(
            "demo filing stubs are not served on the live plane",
        ));
    }

    Ok(Json(FilingDto {
        id: row.get("id"),
        instrument_id: row.get("instrument_id"),
        ticker: row.get("ticker"),
        cik: row.get("cik"),
        accession_number: row.get("accession_number"),
        form_type: row.get("form_type"),
        filing_date: row.get("filing_date"),
        primary_document: row.get("primary_document"),
        object_key: row.get("object_key"),
        source,
        data_plane: row.get("data_plane"),
        title: row.get("title"),
    }))
}

#[derive(Deserialize)]
struct IngestBody {
    ticker: Option<String>,
    cik: Option<String>,
    /// Max recent filings to upsert (default 5).
    limit: Option<usize>,
}

#[derive(Serialize)]
struct IngestResponse {
    cik: String,
    upserted: usize,
    notice: String,
    accessions: Vec<String>,
}

async fn ingest_filings(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<IngestBody>,
) -> AppResult<Json<IngestResponse>> {
    require_role(&user, "Admin").or_else(|_| require_role(&user, "Analyst"))?;

    let (cik, instrument_id) = resolve_cik(&state, &body).await?;
    let padded = pad_cik(&cik);
    let limit = body.limit.unwrap_or(5).clamp(1, 25);

    let ua = std::env::var("BHISHMA_EDGAR_USER_AGENT").unwrap_or_else(|_| {
        "BhishmaTerminal/0.1 (local-dev; contact=demo@bhishma.local)".into()
    });
    let url = format!("https://data.sec.gov/submissions/CIK{padded}.json");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent(ua)
        .build()
        .map_err(|e| AppError::internal(e.to_string()))?;

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::internal(format!("EDGAR request failed: {e}")))?;
    if !resp.status().is_success() {
        return Err(AppError::internal(format!(
            "EDGAR status {} for CIK {padded}",
            resp.status()
        )));
    }

    let payload: Value = resp
        .json()
        .await
        .map_err(|e| AppError::internal(format!("EDGAR JSON parse: {e}")))?;

    let recent = payload
        .get("filings")
        .and_then(|f| f.get("recent"))
        .ok_or_else(|| AppError::internal("EDGAR payload missing filings.recent"))?;

    let forms = json_str_array(recent.get("form"));
    let accessions = json_str_array(recent.get("accessionNumber"));
    let dates = json_str_array(recent.get("filingDate"));
    let primaries = json_str_array(recent.get("primaryDocument"));

    let n = accessions.len().min(forms.len()).min(dates.len()).min(limit);
    let mut upserted = 0usize;
    let mut saved = Vec::new();
    let mut uploaded = 0usize;
    let plane = user.data_plane.as_str();

    // Store compact recent slice (not full submissions dump) under object key.
    let slice = serde_json::json!({
        "cik": cik,
        "ingest": "sec_submissions",
        "forms": forms.iter().take(n).cloned().collect::<Vec<_>>(),
        "accessionNumber": accessions.iter().take(n).cloned().collect::<Vec<_>>(),
        "filingDate": dates.iter().take(n).cloned().collect::<Vec<_>>(),
        "primaryDocument": primaries.iter().take(n).cloned().collect::<Vec<_>>(),
    });
    let bundle_key = format!("filings/{plane}/{padded}/submissions-recent.json");
    let bundle_bytes = serde_json::to_vec_pretty(&slice)
        .map_err(|e| AppError::internal(e.to_string()))?;
    match state.objects.put_bytes(&bundle_key, bundle_bytes).await {
        Ok(()) => uploaded += 1,
        Err(err) => tracing::warn!(error = %err.message, "object upload failed for submissions bundle"),
    }

    for i in 0..n {
        let accession = accessions[i].clone();
        let form_type = forms[i].clone();
        let filing_date = NaiveDate::parse_from_str(&dates[i], "%Y-%m-%d")
            .map_err(|_| AppError::internal(format!("bad filingDate {}", dates[i])))?;
        let primary = primaries.get(i).cloned();
        let object_key = format!("filings/{plane}/{padded}/{accession}.meta.json");
        let title = format!("{form_type} {accession}");
        let id = Uuid::now_v7();

        let meta = serde_json::json!({
            "ingest": "sec_submissions",
            "index": i,
            "bundle_key": bundle_key,
            "object_store": state.objects.backend_name,
        });
        let meta_bytes = serde_json::to_vec_pretty(&meta)
            .map_err(|e| AppError::internal(e.to_string()))?;
        if state.objects.put_bytes(&object_key, meta_bytes).await.is_ok() {
            uploaded += 1;
        }

        let result = sqlx::query(
            r#"
            INSERT INTO filings (
              id, instrument_id, cik, accession_number, form_type, filing_date,
              primary_document, object_key, source, data_plane, title, raw_meta
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,'edgar',$9,$10,$11::jsonb)
            ON CONFLICT (cik, accession_number) DO UPDATE SET
              form_type = EXCLUDED.form_type,
              filing_date = EXCLUDED.filing_date,
              primary_document = EXCLUDED.primary_document,
              object_key = EXCLUDED.object_key,
              title = EXCLUDED.title,
              raw_meta = EXCLUDED.raw_meta
            "#,
        )
        .bind(id)
        .bind(instrument_id)
        .bind(&cik)
        .bind(&accession)
        .bind(&form_type)
        .bind(filing_date)
        .bind(primary)
        .bind(&object_key)
        .bind(plane)
        .bind(&title)
        .bind(meta.to_string())
        .execute(&state.db)
        .await?;

        if result.rows_affected() > 0 {
            upserted += 1;
            saved.push(accession);
        }
    }

    Ok(Json(IngestResponse {
        cik,
        upserted,
        notice: format!(
            "EDGAR submissions ingested; object_store={} uploads={}",
            state.objects.backend_name, uploaded
        ),
        accessions: saved,
    }))
}

async fn resolve_cik(state: &AppState, body: &IngestBody) -> AppResult<(String, Option<Uuid>)> {
    if let Some(cik) = body.cik.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let digits: String = cik.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            return Err(AppError::bad_request("cik must contain digits"));
        }
        let instrument_id = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM companies WHERE cik = $1 OR ltrim(cik, '0') = ltrim($1, '0') LIMIT 1",
        )
        .bind(&digits)
        .fetch_optional(&state.db)
        .await?;
        return Ok((digits, instrument_id));
    }

    let ticker = body
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::bad_request("ticker or cik required"))?;

    let row = sqlx::query("SELECT id, cik FROM companies WHERE upper(ticker) = upper($1) LIMIT 1")
        .bind(ticker)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::not_found(format!("company not found: {ticker}")))?;

    let cik: Option<String> = row.get("cik");
    let cik = cik
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::bad_request(format!("company {ticker} has no CIK")))?;
    let digits: String = cik.chars().filter(|c| c.is_ascii_digit()).collect();
    Ok((digits, Some(row.get("id"))))
}

fn pad_cik(cik: &str) -> String {
    let digits: String = cik.chars().filter(|c| c.is_ascii_digit()).collect();
    format!("{digits:0>10}")
}

fn json_str_array(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect(),
        _ => vec![],
    }
}
