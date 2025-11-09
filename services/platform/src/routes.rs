use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::header,
    response::IntoResponse,
    routing::{get, post},
};
use bhishma_common::{AuthUser, DataPlane, HealthResponse};
use bhishma_market::Quote;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::{AuthContext, issue_token, require_role},
    error::{AppError, AppResult},
    metrics as platform_metrics,
    state::{self, AppState},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/metrics", get(metrics))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/me", get(me))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/dashboard/overview", get(dashboard_overview))
        .route("/api/v1/market/quotes", get(market_quotes))
        .route("/api/v1/market/quotes/{symbol}", get(market_quote_by_symbol))
        .route("/api/v1/search", get(search))
        .route("/api/v1/audit", get(list_audit_logs))
        .route("/api/v1/feature-flags", get(feature_flags))
        .merge(crate::companies::router())
        .merge(crate::watchlists::router())
        .merge(crate::market_ws::router())
        .merge(crate::news::router())
        .merge(crate::filings::router())
        .merge(crate::statements::router())
        .merge(crate::exports::router())
        .merge(crate::screen::router())
        .merge(crate::valuation::router())
        .merge(crate::portfolios::router())
        .merge(crate::research::router())
        .merge(crate::deals::router())
        .merge(crate::corpfin::router())
        .merge(crate::reports::router())
        .merge(crate::admin::router())
        .merge(crate::markets_depth::router())
}

async fn healthz(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".into(),
        service: state.config.service_name.clone(),
        version: env!("CARGO_PKG_VERSION").into(),
        time: Utc::now(),
    })
}

async fn readyz(State(state): State<AppState>) -> AppResult<Json<HealthResponse>> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await?;
    Ok(Json(HealthResponse {
        status: "ready".into(),
        service: state.config.service_name.clone(),
        version: env!("CARGO_PKG_VERSION").into(),
        time: Utc::now(),
    }))
}

async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")],
        state.metrics.render(),
    )
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserDto,
}

#[derive(Serialize)]
pub struct UserDto {
    pub id: Uuid,
    pub org_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub roles: Vec<String>,
    pub data_plane: String,
}

async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    let row = sqlx::query(
        r#"
        SELECT u.id, u.org_id, u.email, u.display_name, u.password_hash, o.data_plane
        FROM users u
        JOIN organizations o ON o.id = u.org_id
        WHERE lower(u.email) = lower($1) AND u.is_active = TRUE
        "#,
    )
    .bind(&body.email)
    .fetch_optional(&state.db)
    .await?;

    let Some(row) = row else {
        platform_metrics::record_login(false);
        write_audit(&state, None, None, "auth.login.failed", &body.email).await?;
        return Err(AppError::unauthorized());
    };

    let password_hash: String = row.get("password_hash");
    let valid = bcrypt::verify(&body.password, &password_hash).unwrap_or(false);
    if !valid {
        platform_metrics::record_login(false);
        write_audit(
            &state,
            Some(row.get("org_id")),
            Some(row.get("id")),
            "auth.login.failed",
            &body.email,
        )
        .await?;
        return Err(AppError::unauthorized());
    }

    let user_id: Uuid = row.get("id");
    let org_id: Uuid = row.get("org_id");
    let roles = sqlx::query_scalar::<_, String>(
        r#"
        SELECT r.name FROM roles r
        JOIN user_roles ur ON ur.role_id = r.id
        WHERE ur.user_id = $1
        ORDER BY r.name
        "#,
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await?;

    let data_plane_str: String = row.get("data_plane");
    let data_plane = DataPlane::parse(&data_plane_str).unwrap_or(DataPlane::Demo);
    let user = AuthUser {
        id: user_id,
        org_id,
        email: row.get("email"),
        display_name: row.get("display_name"),
        roles: roles.clone(),
        data_plane,
    };

    let token = issue_token(&state.config, &user)?;
    platform_metrics::record_login(true);
    write_audit(
        &state,
        Some(org_id),
        Some(user_id),
        "auth.login.succeeded",
        &user.email,
    )
    .await?;

    Ok(Json(LoginResponse {
        access_token: token,
        token_type: "Bearer".into(),
        expires_in: state.config.jwt_ttl_secs,
        user: UserDto {
            id: user.id,
            org_id: user.org_id,
            email: user.email,
            display_name: user.display_name,
            roles,
            data_plane: data_plane.as_str().into(),
        },
    }))
}

async fn me(AuthContext(user): AuthContext) -> Json<UserDto> {
    Json(UserDto {
        id: user.id,
        org_id: user.org_id,
        email: user.email,
        display_name: user.display_name,
        roles: user.roles,
        data_plane: user.data_plane.as_str().into(),
    })
}

async fn logout(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<serde_json::Value>> {
    write_audit(
        &state,
        Some(user.org_id),
        Some(user.id),
        "auth.logout",
        &user.email,
    )
    .await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Clone, Serialize)]
struct QuoteCard {
    ticker: String,
    name: String,
    /// Decimal string — never binary floating point for money.
    last_price: String,
    change_pct: String,
    volume: i64,
}

#[derive(Serialize)]
struct DashboardOverview {
    data_plane: String,
    as_of: chrono::DateTime<Utc>,
    indices: Vec<QuoteCard>,
    top_gainers: Vec<QuoteCard>,
    top_losers: Vec<QuoteCard>,
    watchlist_preview: Vec<QuoteCard>,
    notice: String,
}

async fn dashboard_overview(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<DashboardOverview>> {
    let access = state.market_access(&user).await?;
    let (market, notice) = match access {
        state::MarketAccess::Granted { port, source } => (
            port,
            state::market_plane_notice(user.data_plane, source),
        ),
        state::MarketAccess::Denied { notice } => {
            return Ok(Json(DashboardOverview {
                data_plane: user.data_plane.as_str().into(),
                as_of: Utc::now(),
                indices: vec![],
                top_gainers: vec![],
                top_losers: vec![],
                watchlist_preview: vec![],
                notice,
            }));
        }
    };

    let quotes = market.list_quotes().await?;

    let quote_to_card = |q: &Quote| QuoteCard {
        ticker: q.ticker.as_str().to_owned(),
        name: q.name.clone(),
        last_price: q.last_price.clone(),
        change_pct: q.change_pct.clone(),
        volume: q.volume,
    };

    let cards: Vec<QuoteCard> = quotes.iter().map(quote_to_card).collect();

    let parse_pct = |c: &QuoteCard| c.change_pct.parse::<f64>().unwrap_or(0.0);
    let mut gainers = cards.clone();
    gainers.sort_by(|a, b| {
        parse_pct(b)
            .partial_cmp(&parse_pct(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let top_gainers = gainers.into_iter().take(3).collect::<Vec<_>>();

    let mut losers = cards.clone();
    losers.sort_by(|a, b| {
        parse_pct(a)
            .partial_cmp(&parse_pct(b))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let top_losers = losers.into_iter().take(3).collect();

    let watchlist_preview = cards.iter().take(5).cloned().collect();
    let indices = cards.iter().take(4).cloned().collect();

    Ok(Json(DashboardOverview {
        data_plane: user.data_plane.as_str().into(),
        as_of: Utc::now(),
        indices,
        top_gainers,
        top_losers,
        watchlist_preview,
        notice,
    }))
}

#[derive(Deserialize)]
struct MarketQuotesQuery {
    ticker: Option<String>,
}

#[derive(Serialize)]
struct MarketQuoteDto {
    instrument_id: Uuid,
    ticker: String,
    name: String,
    exchange_mic: String,
    last_price: String,
    change_pct: String,
    volume: i64,
    as_of: chrono::DateTime<Utc>,
}

#[derive(Serialize)]
struct MarketQuotesResponse {
    data_plane: String,
    source: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    quotes: Vec<MarketQuoteDto>,
}

fn quote_to_dto(q: Quote) -> MarketQuoteDto {
    MarketQuoteDto {
        instrument_id: q.instrument_id.0,
        ticker: q.ticker.as_str().to_owned(),
        name: q.name,
        exchange_mic: q.exchange_mic.as_str().to_owned(),
        last_price: q.last_price,
        change_pct: q.change_pct,
        volume: q.volume,
        as_of: q.as_of,
    }
}

async fn market_quotes(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(query): Query<MarketQuotesQuery>,
) -> AppResult<Json<MarketQuotesResponse>> {
    let access = state.market_access(&user).await?;
    let (market, source) = match access {
        state::MarketAccess::Granted { port, source } => (port, source),
        state::MarketAccess::Denied { notice } => {
            return Ok(Json(MarketQuotesResponse {
                data_plane: user.data_plane.as_str().into(),
                source: "none".into(),
                notice,
                as_of: Utc::now(),
                quotes: vec![],
            }));
        }
    };

    let filtered: Vec<Quote> = match query.ticker.as_deref().map(str::trim).filter(|s| !s.is_empty())
    {
        Some(ticker) => {
            let upper = ticker.to_ascii_uppercase();
            match market.get_quote_by_ticker(&upper).await? {
                Some(q) => vec![q],
                None => {
                    // Fall back to list filter for demo/sandbox universe
                    let all = market.list_quotes().await?;
                    let matches: Vec<Quote> = all
                        .into_iter()
                        .filter(|q| q.ticker.as_str().eq_ignore_ascii_case(&upper))
                        .collect();
                    if matches.is_empty() {
                        return Err(AppError::not_found(format!("no quote for ticker {upper}")));
                    }
                    matches
                }
            }
        }
        None => market.list_quotes().await?,
    };

    let as_of = filtered
        .iter()
        .map(|q| q.as_of)
        .max()
        .unwrap_or_else(Utc::now);

    Ok(Json(MarketQuotesResponse {
        data_plane: user.data_plane.as_str().into(),
        source: source.into(),
        notice: state::market_plane_notice(user.data_plane, source),
        as_of,
        quotes: filtered.into_iter().map(quote_to_dto).collect(),
    }))
}

#[derive(Deserialize)]
struct MarketQuotePathQuery {
    exchange_mic: Option<String>,
}

async fn market_quote_by_symbol(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(symbol): Path<String>,
    Query(query): Query<MarketQuotePathQuery>,
) -> AppResult<Json<MarketQuoteDto>> {
    let access = state.market_access(&user).await?;
    let market = match access {
        state::MarketAccess::Granted { port, .. } => port,
        state::MarketAccess::Denied { notice } => return Err(AppError::not_found(notice)),
    };

    let resolved = crate::symbology::resolve_instrument(
        &state.db,
        crate::symbology::ResolveParams {
            ticker: Some(symbol.trim()),
            exchange_mic: query.exchange_mic.as_deref(),
            cik: None,
            include_delisted: false,
        },
    )
    .await?;

    let quote = market
        .get_quote(bhishma_common::InstrumentId(resolved.instrument_id))
        .await?
        .or(market.get_quote_by_ticker(&resolved.ticker).await?)
        .ok_or_else(|| AppError::not_found(format!("no quote for {}", resolved.ticker)))?;

    Ok(Json(quote_to_dto(quote)))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

#[derive(Serialize)]
struct SearchHit {
    id: Uuid,
    ticker: String,
    name: String,
    exchange_mic: String,
    sector: String,
}

#[derive(Serialize)]
struct SearchResponse {
    query: String,
    results: Vec<SearchHit>,
}

async fn search(
    State(state): State<AppState>,
    AuthContext(_user): AuthContext,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<SearchResponse>> {
    let q = query.q.trim();
    if q.is_empty() {
        return Err(AppError::bad_request("q is required"));
    }
    let pattern = format!("%{}%", q.replace('%', "\\%"));
    let rows = sqlx::query(
        r#"
        SELECT id, ticker, name, exchange_mic, sector
        FROM companies
        WHERE is_active = TRUE
          AND (ticker ILIKE $1 OR name ILIKE $1)
        ORDER BY
          CASE WHEN upper(ticker) = upper($2) THEN 0 ELSE 1 END,
          ticker
        LIMIT 20
        "#,
    )
    .bind(&pattern)
    .bind(q)
    .fetch_all(&state.db)
    .await?;

    let results = rows
        .into_iter()
        .map(|r| SearchHit {
            id: r.get("id"),
            ticker: r.get("ticker"),
            name: r.get("name"),
            exchange_mic: r.get("exchange_mic"),
            sector: r.get("sector"),
        })
        .collect();

    Ok(Json(SearchResponse {
        query: q.into(),
        results,
    }))
}

#[derive(Deserialize)]
struct AuditListQuery {
    limit: Option<i64>,
}

#[derive(Serialize)]
struct AuditLogDto {
    id: Uuid,
    org_id: Option<Uuid>,
    user_id: Option<Uuid>,
    action: String,
    resource: String,
    created_at: chrono::DateTime<Utc>,
}

async fn list_audit_logs(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Query(query): Query<AuditListQuery>,
) -> AppResult<Json<Vec<AuditLogDto>>> {
    require_role(&user, "Admin").map_err(|e| {
        let state = state.clone();
        let org = user.org_id;
        let uid = user.id;
        tokio::spawn(async move {
            let _ = write_audit(&state, Some(org), Some(uid), "authz.denied", "audit.list").await;
        });
        e
    })?;

    let limit = query.limit.unwrap_or(50).clamp(1, 200);

    let rows = sqlx::query(
        r#"
        SELECT id, org_id, user_id, action, resource, created_at
        FROM audit_logs
        WHERE org_id = $1
        ORDER BY created_at DESC
        LIMIT $2
        "#,
    )
    .bind(user.org_id)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| AuditLogDto {
                id: r.get("id"),
                org_id: r.get("org_id"),
                user_id: r.get("user_id"),
                action: r.get("action"),
                resource: r.get("resource"),
                created_at: r.get("created_at"),
            })
            .collect(),
    ))
}

#[derive(Serialize)]
struct FlagDto {
    key: String,
    enabled: bool,
    description: String,
}

async fn feature_flags(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<Vec<FlagDto>>> {
    let rows = sqlx::query(
        r#"
        SELECT key, enabled, description
        FROM feature_flags
        WHERE org_id = $1 OR org_id IS NULL
        ORDER BY key
        "#,
    )
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| FlagDto {
                key: r.get("key"),
                enabled: r.get("enabled"),
                description: r.get("description"),
            })
            .collect(),
    ))
}

async fn write_audit(
    state: &AppState,
    org_id: Option<Uuid>,
    user_id: Option<Uuid>,
    action: &str,
    resource: &str,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs (id, org_id, user_id, action, resource, metadata)
        VALUES ($1, $2, $3, $4, $5, '{}'::jsonb)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(org_id)
    .bind(user_id)
    .bind(action)
    .bind(resource)
    .execute(&state.db)
    .await?;
    Ok(())
}

