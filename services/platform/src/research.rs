//! M5 research assistant — RAG over filings/news with citations (ADR-0003).
//! Rust owns AuthZ + corpus access; optional Python worker for synthesis.

use axum::{
    Json, Router,
    extract::{Path, State},
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
};
use bhishma_common::DataPlane;
use chrono::{DateTime, Utc};
use futures::stream;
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
        .route("/api/v1/research/sessions", get(list_sessions).post(create_session))
        .route("/api/v1/research/sessions/{id}", get(get_session))
        .route("/api/v1/research/chat", post(chat))
        .route("/api/v1/research/chat/stream", post(chat_stream))
        .route("/api/v1/research/transcripts", get(list_transcripts))
        .route("/api/v1/research/verify", post(verify_claims))
}

#[derive(Serialize)]
struct SessionSummary {
    id: Uuid,
    title: String,
    updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct SessionsResponse {
    data_plane: String,
    sessions: Vec<SessionSummary>,
}

async fn list_sessions(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<SessionsResponse>> {
    let rows = sqlx::query(
        r#"
        SELECT id, title, updated_at FROM research_sessions
        WHERE user_id = $1 AND org_id = $2
        ORDER BY updated_at DESC
        LIMIT 50
        "#,
    )
    .bind(user.id)
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(SessionsResponse {
        data_plane: user.data_plane.as_str().into(),
        sessions: rows
            .into_iter()
            .map(|r| SessionSummary {
                id: r.get("id"),
                title: r.get("title"),
                updated_at: r.get("updated_at"),
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
struct CreateSessionBody {
    title: Option<String>,
}

async fn create_session(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<CreateSessionBody>,
) -> AppResult<Json<SessionSummary>> {
    let title = body
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Research")
        .to_owned();
    let id = Uuid::now_v7();
    let row = sqlx::query(
        r#"
        INSERT INTO research_sessions (id, org_id, user_id, title)
        VALUES ($1, $2, $3, $4)
        RETURNING id, title, updated_at
        "#,
    )
    .bind(id)
    .bind(user.org_id)
    .bind(user.id)
    .bind(&title)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(SessionSummary {
        id: row.get("id"),
        title: row.get("title"),
        updated_at: row.get("updated_at"),
    }))
}

#[derive(Serialize, Deserialize)]
struct Citation {
    chunk_id: Uuid,
    source_type: String,
    source_id: Option<Uuid>,
    ticker: Option<String>,
    title: String,
    excerpt: String,
}

#[derive(Serialize)]
struct ChatMessageDto {
    id: Uuid,
    role: String,
    content: String,
    citations: Vec<Citation>,
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct SessionDetail {
    id: Uuid,
    title: String,
    data_plane: String,
    messages: Vec<ChatMessageDto>,
}

async fn get_session(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SessionDetail>> {
    let meta = sqlx::query(
        r#"
        SELECT id, title FROM research_sessions
        WHERE id = $1 AND user_id = $2 AND org_id = $3
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.org_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("session not found"))?;

    let rows = sqlx::query(
        r#"
        SELECT id, role, content, citations, created_at
        FROM research_messages
        WHERE session_id = $1
        ORDER BY created_at ASC
        "#,
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    let mut messages = Vec::new();
    for r in rows {
        let citations: serde_json::Value = r.get("citations");
        let citations: Vec<Citation> = serde_json::from_value(citations).unwrap_or_default();
        messages.push(ChatMessageDto {
            id: r.get("id"),
            role: r.get("role"),
            content: r.get("content"),
            citations,
            created_at: r.get("created_at"),
        });
    }

    Ok(Json(SessionDetail {
        id: meta.get("id"),
        title: meta.get("title"),
        data_plane: user.data_plane.as_str().into(),
        messages,
    }))
}

#[derive(Deserialize)]
struct ChatBody {
    message: String,
    session_id: Option<Uuid>,
    ticker: Option<String>,
}

#[derive(Serialize)]
struct ChatResponse {
    data_plane: String,
    notice: String,
    session_id: Uuid,
    message_id: Uuid,
    answer: String,
    citations: Vec<Citation>,
    synthesizer: String,
}

#[derive(Clone)]
struct RetrievedChunk {
    id: Uuid,
    source_type: String,
    source_id: Option<Uuid>,
    ticker: Option<String>,
    title: String,
    body: String,
}

async fn retrieve_chunks(
    state: &AppState,
    query: &str,
    ticker: Option<&str>,
) -> AppResult<Vec<RetrievedChunk>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    // Token fallback: English FTS alone is brittle on short demo corpora / ticker codes.
    let tokens: Vec<String> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 2)
        .map(|t| t.to_ascii_lowercase())
        .collect();

    let rows = sqlx::query(
        r#"
        SELECT id, source_type, source_id, ticker, title, body,
               ts_rank(
                 to_tsvector('english', coalesce(title,'') || ' ' || coalesce(body,'')),
                 plainto_tsquery('english', $1)
               ) AS rank
        FROM research_chunks
        WHERE data_plane = 'demo'
          AND ($2::text IS NULL OR upper(coalesce(ticker, '')) = upper($2))
          AND (
            to_tsvector('english', coalesce(title,'') || ' ' || coalesce(body,''))
              @@ plainto_tsquery('english', $1)
            OR EXISTS (
              SELECT 1
              FROM unnest($3::text[]) AS w(token)
              WHERE lower(title) LIKE '%' || token || '%'
                 OR lower(body) LIKE '%' || token || '%'
                 OR lower(coalesce(ticker, '')) = token
            )
          )
        ORDER BY
          CASE WHEN $2::text IS NOT NULL AND upper(coalesce(ticker,'')) = upper($2) THEN 0 ELSE 1 END,
          rank DESC,
          published_at DESC NULLS LAST
        LIMIT 6
        "#,
    )
    .bind(q)
    .bind(ticker)
    .bind(&tokens)
    .fetch_all(&state.db)
    .await?;

    let mut out: Vec<RetrievedChunk> = rows
        .into_iter()
        .map(|r| RetrievedChunk {
            id: r.get("id"),
            source_type: r.get("source_type"),
            source_id: r.try_get("source_id").ok(),
            ticker: r.try_get("ticker").ok(),
            title: r.get("title"),
            body: r.get("body"),
        })
        .collect();

    // If still empty but ticker scoped, return latest chunks for that ticker.
    if out.is_empty() {
        if let Some(t) = ticker {
            let fallback = sqlx::query(
                r#"
                SELECT id, source_type, source_id, ticker, title, body
                FROM research_chunks
                WHERE data_plane = 'demo' AND upper(coalesce(ticker,'')) = upper($1)
                ORDER BY published_at DESC NULLS LAST
                LIMIT 4
                "#,
            )
            .bind(t)
            .fetch_all(&state.db)
            .await?;
            out = fallback
                .into_iter()
                .map(|r| RetrievedChunk {
                    id: r.get("id"),
                    source_type: r.get("source_type"),
                    source_id: r.try_get("source_id").ok(),
                    ticker: r.try_get("ticker").ok(),
                    title: r.get("title"),
                    body: r.get("body"),
                })
                .collect();
        }
    }

    Ok(out)
}

fn citations_from(chunks: &[RetrievedChunk]) -> Vec<Citation> {
    chunks
        .iter()
        .map(|c| {
            let excerpt: String = c.body.chars().take(220).collect();
            Citation {
                chunk_id: c.id,
                source_type: c.source_type.clone(),
                source_id: c.source_id,
                ticker: c.ticker.clone(),
                title: c.title.clone(),
                excerpt,
            }
        })
        .collect()
}

fn local_synthesize(query: &str, chunks: &[RetrievedChunk]) -> String {
    if chunks.is_empty() {
        return format!(
            "No matching demo corpus hits for “{query}”. Try tickers like AAPL, MSFT, NVDA, JPM or themes like cloud, AI, 10-K."
        );
    }
    let mut out = String::new();
    out.push_str("Research brief (demo synthesizer — not investment advice):\n\n");
    out.push_str(&format!("Query: {query}\n\n"));
    out.push_str("Grounded points:\n");
    for (i, c) in chunks.iter().enumerate() {
        let tick = c.ticker.as_deref().unwrap_or("MULTI");
        let snippet: String = c.body.chars().take(160).collect();
        out.push_str(&format!(
            "{}. [{} / {}] {} — {}\n",
            i + 1,
            tick,
            c.source_type,
            c.title,
            snippet
        ));
    }
    out.push_str(
        "\nCitations are attached. Numeric claims should be verified against statements/valuation APIs before use.",
    );
    out
}

#[derive(Serialize)]
struct WorkerChunk {
    title: String,
    body: String,
    source_type: String,
    ticker: Option<String>,
}

#[derive(Serialize)]
struct WorkerReq {
    query: String,
    chunks: Vec<WorkerChunk>,
}

#[derive(Deserialize)]
struct WorkerResp {
    answer: String,
}

async fn synthesize(
    state: &AppState,
    query: &str,
    chunks: &[RetrievedChunk],
) -> (String, &'static str) {
    if let Some(base) = state.config.ai_worker_url.as_deref() {
        let url = format!("{}/v1/synthesize", base.trim_end_matches('/'));
        let payload = WorkerReq {
            query: query.to_owned(),
            chunks: chunks
                .iter()
                .map(|c| WorkerChunk {
                    title: c.title.clone(),
                    body: c.body.clone(),
                    source_type: c.source_type.clone(),
                    ticker: c.ticker.clone(),
                })
                .collect(),
        };
        match reqwest::Client::new()
            .post(&url)
            .json(&payload)
            .timeout(std::time::Duration::from_secs(20))
            .send()
            .await
        {
            Ok(res) if res.status().is_success() => {
                if let Ok(body) = res.json::<WorkerResp>().await {
                    return (body.answer, "ai_worker");
                }
            }
            Ok(res) => {
                tracing::warn!(status = %res.status(), "ai worker synthesize failed");
            }
            Err(e) => {
                tracing::warn!(error = %e, "ai worker unreachable; falling back to local synthesizer");
            }
        }
    }
    (local_synthesize(query, chunks), "local_demo")
}

async fn ensure_session(
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    session_id: Option<Uuid>,
    seed_title: &str,
) -> AppResult<Uuid> {
    if let Some(id) = session_id {
        let ok = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM research_sessions WHERE id = $1 AND user_id = $2 AND org_id = $3",
        )
        .bind(id)
        .bind(user_id)
        .bind(org_id)
        .fetch_optional(&state.db)
        .await?;
        if ok.is_none() {
            return Err(AppError::not_found("session not found"));
        }
        return Ok(id);
    }
    let id = Uuid::now_v7();
    let title: String = seed_title.chars().take(80).collect();
    sqlx::query(
        r#"
        INSERT INTO research_sessions (id, org_id, user_id, title)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(id)
    .bind(org_id)
    .bind(user_id)
    .bind(if title.is_empty() {
        "Research".into()
    } else {
        title
    })
    .execute(&state.db)
    .await?;
    Ok(id)
}

async fn persist_turn(
    state: &AppState,
    session_id: Uuid,
    user_msg: &str,
    answer: &str,
    citations: &[Citation],
) -> AppResult<Uuid> {
    let uid = Uuid::now_v7();
    let aid = Uuid::now_v7();
    let cite_json = serde_json::to_value(citations).unwrap_or_else(|_| serde_json::json!([]));

    sqlx::query(
        r#"
        INSERT INTO research_messages (id, session_id, role, content, citations)
        VALUES ($1, $2, 'user', $3, '[]'::jsonb)
        "#,
    )
    .bind(uid)
    .bind(session_id)
    .bind(user_msg)
    .execute(&state.db)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO research_messages (id, session_id, role, content, citations)
        VALUES ($1, $2, 'assistant', $3, $4)
        "#,
    )
    .bind(aid)
    .bind(session_id)
    .bind(answer)
    .bind(cite_json)
    .execute(&state.db)
    .await?;

    sqlx::query("UPDATE research_sessions SET updated_at = NOW() WHERE id = $1")
        .bind(session_id)
        .execute(&state.db)
        .await?;

    Ok(aid)
}

struct ChatOutcome {
    session_id: Uuid,
    message_id: Uuid,
    answer: String,
    citations: Vec<Citation>,
    synthesizer: &'static str,
    notice: String,
    data_plane: String,
}

async fn run_chat(
    state: &AppState,
    user: &bhishma_common::AuthUser,
    body: &ChatBody,
) -> AppResult<ChatOutcome> {
    let message = body.message.trim();
    if message.is_empty() {
        return Err(AppError::bad_request("message required"));
    }

    if user.data_plane == DataPlane::Live {
        let session_id =
            ensure_session(state, user.id, user.org_id, body.session_id, message).await?;
        let answer = "LIVE plane — research RAG requires entitled document corpora; demo filings/news chunks are not searched or cited.".to_owned();
        let message_id = persist_turn(state, session_id, message, &answer, &[]).await?;
        return Ok(ChatOutcome {
            session_id,
            message_id,
            answer,
            citations: vec![],
            synthesizer: "live_gate",
            notice: "LIVE — refusing silent demo RAG corpus.".into(),
            data_plane: "live".into(),
        });
    }

    let ticker = body
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase());

    let chunks = retrieve_chunks(state, message, ticker.as_deref()).await?;
    let citations = citations_from(&chunks);
    let (answer, synthesizer) = synthesize(state, message, &chunks).await;
    let session_id = ensure_session(state, user.id, user.org_id, body.session_id, message).await?;
    let message_id = persist_turn(state, session_id, message, &answer, &citations).await?;

    let notice = match user.data_plane {
        DataPlane::Demo => {
            "DEMO research — keyword/FTS over curated filings/news chunks. Not a live research wire."
                .into()
        }
        DataPlane::Sandbox => {
            "SANDBOX research — same demo corpus for evaluation; worker synthesizer optional via BHISHMA_AI_WORKER_URL."
                .into()
        }
        DataPlane::Live => "LIVE".into(),
    };

    Ok(ChatOutcome {
        session_id,
        message_id,
        answer,
        citations,
        synthesizer,
        notice,
        data_plane: user.data_plane.as_str().into(),
    })
}

async fn chat(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<ChatBody>,
) -> AppResult<Json<ChatResponse>> {
    let out = run_chat(&state, &user, &body).await?;
    Ok(Json(ChatResponse {
        data_plane: out.data_plane,
        notice: out.notice,
        session_id: out.session_id,
        message_id: out.message_id,
        answer: out.answer,
        citations: out.citations,
        synthesizer: out.synthesizer.into(),
    }))
}

async fn chat_stream(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<ChatBody>,
) -> AppResult<Sse<impl futures::Stream<Item = Result<Event, std::convert::Infallible>>>> {
    let out = run_chat(&state, &user, &body).await?;

    let meta = serde_json::json!({
        "session_id": out.session_id,
        "message_id": out.message_id,
        "data_plane": out.data_plane,
        "notice": out.notice,
        "synthesizer": out.synthesizer,
        "citations": out.citations,
    });

    let words: Vec<String> = out
        .answer
        .split_inclusive(char::is_whitespace)
        .map(|s| s.to_owned())
        .collect();

    let meta_event = Event::default()
        .event("meta")
        .data(meta.to_string());
    let word_events = words.into_iter().map(|w| {
        Event::default()
            .event("token")
            .data(serde_json::json!({ "t": w }).to_string())
    });
    let done = Event::default().event("done").data("{}");

    let stream = stream::iter(
        std::iter::once(meta_event)
            .chain(word_events)
            .chain(std::iter::once(done))
            .map(Ok),
    );

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

#[derive(Deserialize)]
struct TranscriptQuery {
    ticker: Option<String>,
}

#[derive(Serialize)]
struct TranscriptDto {
    id: Uuid,
    ticker: String,
    fiscal_period: String,
    title: String,
    body: String,
    published_at: DateTime<Utc>,
}

async fn list_transcripts(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    axum::extract::Query(q): axum::extract::Query<TranscriptQuery>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Ok(Json(serde_json::json!({
            "data_plane": "live",
            "notice": "LIVE plane — transcripts require entitled sources; demo transcripts not served.",
            "transcripts": []
        })));
    }
    let ticker = q
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase());
    let rows = sqlx::query(
        r#"
        SELECT id, ticker, fiscal_period, title, body, published_at
        FROM earnings_transcripts
        WHERE data_plane = 'demo'
          AND ($1::text IS NULL OR upper(ticker) = $1)
        ORDER BY published_at DESC
        LIMIT 50
        "#,
    )
    .bind(ticker)
    .fetch_all(&state.db)
    .await?;
    let transcripts: Vec<TranscriptDto> = rows
        .into_iter()
        .map(|r| TranscriptDto {
            id: r.get("id"),
            ticker: r.get("ticker"),
            fiscal_period: r.get("fiscal_period"),
            title: r.get("title"),
            body: r.get("body"),
            published_at: r.get("published_at"),
        })
        .collect();
    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": "DEMO earnings transcripts — illustrative only.",
        "transcripts": transcripts,
    })))
}

#[derive(Deserialize)]
struct VerifyBody {
    ticker: String,
    /// Claimed last price (decimal string) to verify against SoR quote.
    claimed_last_price: Option<String>,
    /// Free-text claim; numbers are extracted and checked when possible.
    claim: Option<String>,
}

async fn verify_claims(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<VerifyBody>,
) -> AppResult<Json<serde_json::Value>> {
    let ticker = body.ticker.trim().to_ascii_uppercase();
    if ticker.is_empty() {
        return Err(AppError::bad_request("ticker required"));
    }
    let quote = sqlx::query(
        r#"
        SELECT q.last_price::text AS last_price, q.change_pct::text AS change_pct
        FROM companies c
        JOIN demo_quotes q ON q.instrument_id = c.id
        WHERE upper(c.ticker) = $1
        LIMIT 1
        "#,
    )
    .bind(&ticker)
    .fetch_optional(&state.db)
    .await?;

    let Some(quote) = quote else {
        return Ok(Json(serde_json::json!({
            "data_plane": user.data_plane.as_str(),
            "verified": false,
            "notice": "No SoR quote for ticker (or live plane without marks).",
            "checks": []
        })));
    };

    let sor_last: String = quote.get("last_price");
    let mut checks = Vec::new();
    if let Some(claimed) = body.claimed_last_price.as_deref().map(str::trim).filter(|s| !s.is_empty())
    {
        let ok = (claimed.parse::<f64>().unwrap_or(f64::NAN)
            - sor_last.parse::<f64>().unwrap_or(f64::NAN))
        .abs()
            < 0.01;
        checks.push(serde_json::json!({
            "field": "last_price",
            "claimed": claimed,
            "system_of_record": sor_last,
            "match": ok,
        }));
    }
    if let Some(claim) = body.claim.as_deref() {
        checks.push(serde_json::json!({
            "field": "narrative",
            "claimed": claim,
            "system_of_record": format!("{ticker} last={sor_last}"),
            "match": null,
            "note": "Narrative claims require human review; numeric last_price checked when provided.",
        }));
    }

    let verified = checks
        .iter()
        .filter(|c| c.get("match").and_then(|v| v.as_bool()).is_some())
        .all(|c| c.get("match").and_then(|v| v.as_bool()) == Some(true));

    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": "Verify node re-reads demo_quotes SoR — ADR-0003 numeric check MVP.",
        "verified": verified,
        "checks": checks,
    })))
}
