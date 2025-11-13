use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{delete, get, post},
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
        .route("/api/v1/watchlists", get(list_watchlists).post(create_watchlist))
        .route("/api/v1/watchlists/{id}", get(get_watchlist).delete(delete_watchlist))
        .route("/api/v1/watchlists/{id}/items", post(add_item))
        .route("/api/v1/watchlists/{id}/items/{ticker}", delete(remove_item_by_ticker))
}

#[derive(Serialize)]
struct WatchlistSummary {
    id: Uuid,
    name: String,
    item_count: i64,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Serialize)]
struct WatchlistsResponse {
    data_plane: String,
    watchlists: Vec<WatchlistSummary>,
}

async fn list_watchlists(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<WatchlistsResponse>> {
    let rows = sqlx::query(
        r#"
        SELECT w.id, w.name, w.updated_at,
               COUNT(i.instrument_id)::bigint AS item_count
        FROM watchlists w
        LEFT JOIN watchlist_items i ON i.watchlist_id = w.id
        WHERE w.user_id = $1 AND w.org_id = $2
        GROUP BY w.id
        ORDER BY w.name
        "#,
    )
    .bind(user.id)
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(WatchlistsResponse {
        data_plane: user.data_plane.as_str().into(),
        watchlists: rows
            .into_iter()
            .map(|r| WatchlistSummary {
                id: r.get("id"),
                name: r.get("name"),
                item_count: r.get("item_count"),
                updated_at: r.get("updated_at"),
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
struct CreateWatchlistRequest {
    name: String,
}

async fn create_watchlist(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<CreateWatchlistRequest>,
) -> AppResult<Json<WatchlistSummary>> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("name required"));
    }
    let id = Uuid::now_v7();
    sqlx::query(
        r#"
        INSERT INTO watchlists (id, org_id, user_id, name)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(id)
    .bind(user.org_id)
    .bind(user.id)
    .bind(name)
    .execute(&state.db)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(db) = &e {
            if db.constraint().is_some() {
                return AppError::bad_request("watchlist name already exists");
            }
        }
        AppError::from(e)
    })?;

    Ok(Json(WatchlistSummary {
        id,
        name: name.into(),
        item_count: 0,
        updated_at: Utc::now(),
    }))
}

#[derive(Serialize)]
struct WatchlistItemDto {
    instrument_id: Uuid,
    ticker: String,
    name: String,
    exchange_mic: String,
    last_price: Option<String>,
    change_pct: Option<String>,
}

#[derive(Serialize)]
struct WatchlistDetail {
    id: Uuid,
    name: String,
    data_plane: String,
    notice: String,
    items: Vec<WatchlistItemDto>,
}

async fn owned_watchlist(
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    watchlist_id: Uuid,
) -> AppResult<(Uuid, String)> {
    let row = sqlx::query(
        r#"
        SELECT id, name FROM watchlists
        WHERE id = $1 AND user_id = $2 AND org_id = $3
        "#,
    )
    .bind(watchlist_id)
    .bind(user_id)
    .bind(org_id)
    .fetch_optional(&state.db)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("watchlist not found"))?;
    Ok((row.get("id"), row.get("name")))
}

async fn get_watchlist(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<WatchlistDetail>> {
    let (_, name) = owned_watchlist(&state, user.id, user.org_id, id).await?;
    let rows = sqlx::query(
        r#"
        SELECT c.id AS instrument_id, c.ticker, c.name, c.exchange_mic,
               q.last_price::text AS last_price, q.change_pct::text AS change_pct
        FROM watchlist_items i
        JOIN companies c ON c.id = i.instrument_id
        LEFT JOIN demo_quotes q ON q.instrument_id = c.id
        WHERE i.watchlist_id = $1
        ORDER BY i.sort_order, c.ticker
        "#,
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    let items = rows
        .into_iter()
        .map(|r| WatchlistItemDto {
            instrument_id: r.get("instrument_id"),
            ticker: r.get("ticker"),
            name: r.get("name"),
            exchange_mic: r.get("exchange_mic"),
            last_price: r.try_get("last_price").ok(),
            change_pct: r.try_get("change_pct").ok(),
        })
        .collect();

    Ok(Json(WatchlistDetail {
        id,
        name,
        data_plane: user.data_plane.as_str().into(),
        notice: match user.data_plane {
            DataPlane::Demo => "DEMO quotes joined for watchlist items.".into(),
            DataPlane::Sandbox => {
                "SANDBOX delayed quotes joined for watchlist items.".into()
            }
            DataPlane::Live => {
                "LIVE quotes require entitlements — seed quotes are not silently joined.".into()
            }
        },
        items,
    }))
}

async fn delete_watchlist(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let result = sqlx::query(
        r#"
        DELETE FROM watchlists
        WHERE id = $1 AND user_id = $2 AND org_id = $3
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.org_id)
    .execute(&state.db)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::not_found("watchlist not found"));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
struct ItemBody {
    ticker: Option<String>,
    instrument_id: Option<Uuid>,
}

async fn resolve_instrument(state: &AppState, body: &ItemBody) -> AppResult<Uuid> {
    if let Some(id) = body.instrument_id {
        let exists = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM companies WHERE id = $1 AND is_active = TRUE",
        )
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
        return exists.ok_or_else(|| AppError::not_found("instrument not found"));
    }
    let ticker = body
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::bad_request("ticker or instrument_id required"))?;
    // Resolve via demo corpus listing table; plane adapters share the same companies master.
    let quote = state.market_demo.get_quote_by_ticker(ticker).await?;
    if let Some(q) = quote {
        return Ok(q.instrument_id.0);
    }
    let id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM companies WHERE upper(ticker) = upper($1) AND is_active = TRUE LIMIT 1",
    )
    .bind(ticker)
    .fetch_optional(&state.db)
    .await?;
    id.ok_or_else(|| AppError::not_found(format!("ticker not found: {ticker}")))
}

async fn add_item(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<ItemBody>,
) -> AppResult<Json<serde_json::Value>> {
    owned_watchlist(&state, user.id, user.org_id, id).await?;
    let instrument_id = resolve_instrument(&state, &body).await?;
    sqlx::query(
        r#"
        INSERT INTO watchlist_items (watchlist_id, instrument_id, sort_order)
        VALUES ($1, $2, COALESCE((SELECT MAX(sort_order)+1 FROM watchlist_items WHERE watchlist_id = $1), 0))
        ON CONFLICT DO NOTHING
        "#,
    )
    .bind(id)
    .bind(instrument_id)
    .execute(&state.db)
    .await?;
    sqlx::query("UPDATE watchlists SET updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    let _ = InstrumentId::new(instrument_id);
    Ok(Json(serde_json::json!({
        "ok": true,
        "instrument_id": instrument_id
    })))
}

async fn remove_item_by_ticker(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path((id, ticker)): Path<(Uuid, String)>,
) -> AppResult<Json<serde_json::Value>> {
    owned_watchlist(&state, user.id, user.org_id, id).await?;
    let instrument_id = resolve_instrument(
        &state,
        &ItemBody {
            ticker: Some(ticker),
            instrument_id: None,
        },
    )
    .await?;
    sqlx::query(
        r#"
        DELETE FROM watchlist_items
        WHERE watchlist_id = $1 AND instrument_id = $2
        "#,
    )
    .bind(id)
    .bind(instrument_id)
    .execute(&state.db)
    .await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}
