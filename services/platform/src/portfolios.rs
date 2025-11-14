//! M4 portfolios — holdings, marked performance, risk hooks.

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use bhishma_common::DataPlane;
use bhishma_risk::{
    HistoricalVarInput, HoldingWeight, PositionInput, RebalanceInput, StressInput, StressScenario,
    historical_var, rebalance_suggestions, stress_test,
};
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
        .route("/api/v1/portfolios", get(list_portfolios).post(create_portfolio))
        .route("/api/v1/portfolios/{id}", get(get_portfolio))
        .route("/api/v1/portfolios/{id}/holdings", post(upsert_holding))
        .route("/api/v1/portfolios/{id}/risk/var", post(portfolio_var))
        .route("/api/v1/portfolios/{id}/risk/stress", post(portfolio_stress))
        .route("/api/v1/portfolios/{id}/performance", get(portfolio_performance))
        .route("/api/v1/portfolios/{id}/rebalance", post(portfolio_rebalance))
}

#[derive(Serialize)]
struct PortfolioSummary {
    id: Uuid,
    name: String,
    base_ccy: String,
    holding_count: i64,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Serialize)]
struct PortfolioListResponse {
    data_plane: String,
    portfolios: Vec<PortfolioSummary>,
}

async fn list_portfolios(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<PortfolioListResponse>> {
    let rows = sqlx::query(
        r#"
        SELECT p.id, p.name, p.base_ccy, p.updated_at,
               (SELECT COUNT(*) FROM portfolio_holdings h WHERE h.portfolio_id = p.id) AS holding_count
        FROM portfolios p
        WHERE p.user_id = $1 AND p.org_id = $2
        ORDER BY p.updated_at DESC
        "#,
    )
    .bind(user.id)
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(PortfolioListResponse {
        data_plane: user.data_plane.as_str().into(),
        portfolios: rows
            .into_iter()
            .map(|r| PortfolioSummary {
                id: r.get("id"),
                name: r.get("name"),
                base_ccy: r.get("base_ccy"),
                holding_count: r.get("holding_count"),
                updated_at: r.get("updated_at"),
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
struct CreateBody {
    name: String,
}

async fn create_portfolio(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<CreateBody>,
) -> AppResult<Json<PortfolioSummary>> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("name required"));
    }
    let id = Uuid::now_v7();
    let row = sqlx::query(
        r#"
        INSERT INTO portfolios (id, org_id, user_id, name)
        VALUES ($1, $2, $3, $4)
        RETURNING id, name, base_ccy, updated_at
        "#,
    )
    .bind(id)
    .bind(user.org_id)
    .bind(user.id)
    .bind(name)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(PortfolioSummary {
        id: row.get("id"),
        name: row.get("name"),
        base_ccy: row.get("base_ccy"),
        holding_count: 0,
        updated_at: row.get("updated_at"),
    }))
}

#[derive(Serialize)]
struct HoldingDto {
    instrument_id: Uuid,
    ticker: String,
    name: String,
    quantity: String,
    cost_basis: String,
    last_price: Option<String>,
    market_value: Option<String>,
    unrealized_pnl: Option<String>,
    weight: Option<String>,
}

#[derive(Serialize)]
struct PortfolioDetail {
    id: Uuid,
    name: String,
    base_ccy: String,
    data_plane: String,
    notice: String,
    as_of: chrono::DateTime<Utc>,
    total_market_value: String,
    total_cost: String,
    total_unrealized_pnl: String,
    holdings: Vec<HoldingDto>,
}

async fn get_portfolio(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PortfolioDetail>> {
    let meta = sqlx::query(
        r#"
        SELECT id, name, base_ccy FROM portfolios
        WHERE id = $1 AND user_id = $2 AND org_id = $3
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.org_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("portfolio not found"))?;

    let rows = sqlx::query(
        r#"
        SELECT h.instrument_id, c.ticker, c.name,
               h.quantity::text AS quantity, h.cost_basis::text AS cost_basis,
               q.last_price::text AS last_price
        FROM portfolio_holdings h
        JOIN companies c ON c.id = h.instrument_id
        LEFT JOIN demo_quotes q ON q.instrument_id = h.instrument_id
        WHERE h.portfolio_id = $1
        ORDER BY c.ticker
        "#,
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    let use_demo_marks = matches!(user.data_plane, DataPlane::Demo | DataPlane::Sandbox);

    let mut total_mv = 0.0f64;
    let mut total_cost = 0.0f64;
    let mut scratch: Vec<(HoldingDto, f64)> = Vec::new();

    for row in rows {
        let qty: f64 = row.get::<String, _>("quantity").parse().unwrap_or(0.0);
        let cost: f64 = row.get::<String, _>("cost_basis").parse().unwrap_or(0.0);
        let last = if use_demo_marks {
            row.try_get::<String, _>("last_price").ok()
        } else {
            None
        };
        let px = last.as_deref().and_then(|s| s.parse::<f64>().ok());
        let mv = px.map(|p| p * qty);
        if let Some(v) = mv {
            total_mv += v;
        }
        total_cost += cost * qty;
        let upnl = mv.map(|v| v - cost * qty);
        scratch.push((
            HoldingDto {
                instrument_id: row.get("instrument_id"),
                ticker: row.get("ticker"),
                name: row.get("name"),
                quantity: row.get("quantity"),
                cost_basis: row.get("cost_basis"),
                last_price: last,
                market_value: mv.map(|v| format!("{v:.6}")),
                unrealized_pnl: upnl.map(|v| format!("{v:.6}")),
                weight: None,
            },
            mv.unwrap_or(0.0),
        ));
    }

    for (h, mv) in &mut scratch {
        if total_mv > 0.0 && *mv > 0.0 {
            h.weight = Some(format!("{:.6}", *mv / total_mv));
        }
    }
    let holdings = scratch.into_iter().map(|(h, _)| h).collect();

    let notice = match user.data_plane {
        DataPlane::Demo => {
            "DEMO portfolio — marked with demo seed quotes. Not a live custody book.".into()
        }
        DataPlane::Sandbox => "SANDBOX portfolio — delayed/demo marks for evaluation.".into(),
        DataPlane::Live => {
            "LIVE portfolio — holdings stored; marks require entitled market data (not demo seed)."
                .into()
        }
    };

    Ok(Json(PortfolioDetail {
        id: meta.get("id"),
        name: meta.get("name"),
        base_ccy: meta.get("base_ccy"),
        data_plane: user.data_plane.as_str().into(),
        notice,
        as_of: Utc::now(),
        total_market_value: format!("{total_mv:.6}"),
        total_cost: format!("{total_cost:.6}"),
        total_unrealized_pnl: format!("{:.6}", total_mv - total_cost),
        holdings,
    }))
}

#[derive(Deserialize)]
struct HoldingBody {
    ticker: String,
    quantity: String,
    cost_basis: Option<String>,
}

async fn upsert_holding(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<HoldingBody>,
) -> AppResult<Json<serde_json::Value>> {
    let belongs = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM portfolios WHERE id = $1 AND user_id = $2 AND org_id = $3",
    )
    .bind(id)
    .bind(user.id)
    .bind(user.org_id)
    .fetch_optional(&state.db)
    .await?;
    if belongs.is_none() {
        return Err(AppError::not_found("portfolio not found"));
    }

    let ticker = body.ticker.trim();
    let instrument_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM companies WHERE upper(ticker) = upper($1) AND is_active = TRUE LIMIT 1",
    )
    .bind(ticker)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found(format!("ticker not found: {ticker}")))?;

    let qty: f64 = body
        .quantity
        .trim()
        .parse()
        .map_err(|_| AppError::bad_request("invalid quantity"))?;
    let cost: f64 = body
        .cost_basis
        .as_deref()
        .unwrap_or("0")
        .trim()
        .parse()
        .map_err(|_| AppError::bad_request("invalid cost_basis"))?;

    let hid = Uuid::now_v7();
    sqlx::query(
        r#"
        INSERT INTO portfolio_holdings (id, portfolio_id, instrument_id, quantity, cost_basis)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (portfolio_id, instrument_id) DO UPDATE SET
          quantity = EXCLUDED.quantity,
          cost_basis = EXCLUDED.cost_basis
        "#,
    )
    .bind(hid)
    .bind(id)
    .bind(instrument_id)
    .bind(qty)
    .bind(cost)
    .execute(&state.db)
    .await?;

    sqlx::query("UPDATE portfolios SET updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::json!({ "ok": true, "instrument_id": instrument_id })))
}

#[derive(Deserialize)]
struct VarBody {
    confidence: Option<String>,
}

fn synthetic_returns(change_pct: &str) -> Vec<String> {
    let base = change_pct.parse::<f64>().unwrap_or(0.0) / 100.0;
    let mut out = Vec::new();
    for i in 0..20 {
        let wobble = ((i as f64) * 0.37).sin() * 0.01;
        out.push(format!("{:.6}", base * 0.15 + wobble));
    }
    out
}

async fn load_return_history(
    state: &AppState,
    instrument_id: Uuid,
    change_pct: &str,
) -> Vec<String> {
    let rows = sqlx::query_scalar::<_, String>(
        r#"
        SELECT ret FROM demo_daily_returns
        WHERE instrument_id = $1
        ORDER BY day ASC
        "#,
    )
    .bind(instrument_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    if rows.len() >= 5 {
        rows
    } else {
        synthetic_returns(change_pct)
    }
}

async fn load_marked_positions(
    state: &AppState,
    portfolio_id: Uuid,
) -> AppResult<Vec<PositionInput>> {
    let rows = sqlx::query(
        r#"
        SELECT c.id AS instrument_id, c.ticker, q.change_pct::text AS change_pct,
               h.quantity::text, q.last_price::text
        FROM portfolio_holdings h
        JOIN companies c ON c.id = h.instrument_id
        LEFT JOIN demo_quotes q ON q.instrument_id = h.instrument_id
        WHERE h.portfolio_id = $1
        "#,
    )
    .bind(portfolio_id)
    .fetch_all(&state.db)
    .await?;

    let mut positions = Vec::new();
    for row in rows {
        let qty: f64 = row.get::<String, _>("quantity").parse().unwrap_or(0.0);
        let px: f64 = row
            .try_get::<String, _>("last_price")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);
        let mv = qty * px;
        if mv <= 0.0 {
            continue;
        }
        let chg = row
            .try_get::<String, _>("change_pct")
            .unwrap_or_else(|_| "0".into());
        let instrument_id: Uuid = row.get("instrument_id");
        let daily_returns = load_return_history(state, instrument_id, &chg).await;
        positions.push(PositionInput {
            ticker: row.get("ticker"),
            market_value: format!("{mv:.6}"),
            daily_returns,
        });
    }
    Ok(positions)
}

async fn ensure_portfolio_owner(
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    portfolio_id: Uuid,
) -> AppResult<()> {
    let ok = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM portfolios WHERE id = $1 AND user_id = $2 AND org_id = $3",
    )
    .bind(portfolio_id)
    .bind(user_id)
    .bind(org_id)
    .fetch_optional(&state.db)
    .await?;
    if ok.is_none() {
        return Err(AppError::not_found("portfolio not found"));
    }
    Ok(())
}

async fn portfolio_var(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<VarBody>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::bad_request(
            "LIVE VaR requires entitled return history — refusing silent demo returns",
        ));
    }
    ensure_portfolio_owner(&state, user.id, user.org_id, id).await?;
    let positions = load_marked_positions(&state, id).await?;
    let conf = body.confidence.unwrap_or_else(|| "0.95".into());
    let out = historical_var(&HistoricalVarInput {
        positions,
        confidence: conf,
    })
    .map_err(|e| AppError::bad_request(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": "DEMO/SANDBOX historical VaR using demo_daily_returns (fallback synthetic). Not a live risk feed.",
        "result": out,
    })))
}

async fn portfolio_stress(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::bad_request(
            "LIVE stress tests require entitled marks — refusing silent demo shocks on unmarked books",
        ));
    }
    ensure_portfolio_owner(&state, user.id, user.org_id, id).await?;
    let mut positions = load_marked_positions(&state, id).await?;
    for p in &mut positions {
        p.daily_returns.clear();
    }

    let out = stress_test(&StressInput {
        positions,
        scenarios: vec![
            StressScenario {
                name: "Equity -5%".into(),
                shock: "-0.05".into(),
            },
            StressScenario {
                name: "Equity -10%".into(),
                shock: "-0.10".into(),
            },
            StressScenario {
                name: "Equity -20%".into(),
                shock: "-0.20".into(),
            },
            StressScenario {
                name: "Rally +10%".into(),
                shock: "0.10".into(),
            },
        ],
    })
    .map_err(|e| AppError::bad_request(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": "Instantaneous parallel price shocks on marked book — illustrative only.",
        "result": out,
    })))
}

async fn portfolio_performance(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::bad_request(
            "LIVE performance requires entitled return history — refusing silent demo path",
        ));
    }
    ensure_portfolio_owner(&state, user.id, user.org_id, id).await?;
    let positions = load_marked_positions(&state, id).await?;
    if positions.is_empty() {
        return Err(AppError::bad_request("no marked positions"));
    }
    let n = positions
        .iter()
        .map(|p| p.daily_returns.len())
        .min()
        .unwrap_or(0);
    let mut total_mv = 0.0f64;
    for p in &positions {
        total_mv += p.market_value.parse::<f64>().unwrap_or(0.0);
    }
    let mut series = Vec::new();
    let mut cum = 1.0f64;
    for t in 0..n {
        let mut day = 0.0f64;
        for p in &positions {
            let w = p.market_value.parse::<f64>().unwrap_or(0.0) / total_mv.max(1e-9);
            let r = p.daily_returns[t].parse::<f64>().unwrap_or(0.0);
            day += w * r;
        }
        cum *= 1.0 + day;
        series.push(serde_json::json!({
            "t": t + 1,
            "daily_return": format!("{day:.6}"),
            "cumulative": format!("{:.6}", cum - 1.0),
        }));
    }
    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": "Demo performance path from demo_daily_returns — not a live NAV series.",
        "portfolio_value": format!("{total_mv:.6}"),
        "observations": n,
        "total_return": format!("{:.6}", cum - 1.0),
        "series": series,
    })))
}

async fn portfolio_rebalance(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if user.data_plane == DataPlane::Live {
        return Err(AppError::bad_request(
            "LIVE rebalance requires entitled marks — refusing silent demo book",
        ));
    }
    ensure_portfolio_owner(&state, user.id, user.org_id, id).await?;
    let positions = load_marked_positions(&state, id).await?;
    let holdings = positions
        .into_iter()
        .map(|p| HoldingWeight {
            ticker: p.ticker,
            market_value: p.market_value,
            weight: "0".into(),
        })
        .collect();
    let out = rebalance_suggestions(&RebalanceInput {
        holdings,
        target_weights: None,
    })
    .map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(serde_json::json!({
        "data_plane": user.data_plane.as_str(),
        "notice": "Equal-weight rebalance suggestions — illustrative only, not an order.",
        "result": out,
    })))
}
