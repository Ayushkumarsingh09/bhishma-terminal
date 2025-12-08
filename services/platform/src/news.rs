//! News shell (BH-E034) — demo/sandbox curated headlines.

use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use bhishma_common::DataPlane;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AuthContext,
    error::AppResult,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/news", get(list_news))
}

#[derive(Deserialize)]
struct NewsQuery {
    ticker: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct NewsItem {
    id: Uuid,
    headline: String,
    summary: String,
    source: String,
    url: Option<String>,
    tickers: Vec<String>,
    published_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct NewsResponse {
    data_plane: String,
    notice: String,
    as_of: DateTime<Utc>,
    items: Vec<NewsItem>,
}

async fn list_news(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(query): Query<NewsQuery>,
) -> AppResult<Json<NewsResponse>> {
    // Live orgs do not receive silent demo headlines.
    if user.data_plane == DataPlane::Live {
        return Ok(Json(NewsResponse {
            data_plane: "live".into(),
            notice: "LIVE plane — news wire requires entitled vendor sources; demo headlines are not served."
                .into(),
            as_of: Utc::now(),
            items: vec![],
        }));
    }

    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    let ticker = query
        .ticker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase());

    let rows = if let Some(ref t) = ticker {
        sqlx::query(
            r#"
            SELECT id, headline, summary, source, url, tickers, published_at
            FROM demo_news
            WHERE $1 = ANY (tickers)
            ORDER BY published_at DESC
            LIMIT $2
            "#,
        )
        .bind(t)
        .bind(limit)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT id, headline, summary, source, url, tickers, published_at
            FROM demo_news
            ORDER BY published_at DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&state.db)
        .await?
    };

    let items = rows
        .into_iter()
        .map(|row| NewsItem {
            id: row.get("id"),
            headline: row.get("headline"),
            summary: row.get("summary"),
            source: row.get("source"),
            url: row.get("url"),
            tickers: row.get("tickers"),
            published_at: row.get("published_at"),
        })
        .collect::<Vec<_>>();

    let notice = match user.data_plane {
        DataPlane::Demo => {
            "DEMO news shell — curated seed headlines. Not a live wire or vendor feed.".into()
        }
        DataPlane::Sandbox => {
            "SANDBOX news shell — same curated corpus for UX evaluation. Not redistributable live news."
                .into()
        }
        DataPlane::Live => unreachable!(),
    };

    Ok(Json(NewsResponse {
        data_plane: user.data_plane.as_str().into(),
        notice,
        as_of: Utc::now(),
        items,
    }))
}
