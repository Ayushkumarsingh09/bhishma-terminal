//! M6 corpfin APIs wrapping `bhishma-corpfin` engines.

use axum::{Json, Router, extract::State, routing::post};
use bhishma_corpfin::{
    AccretionInput, LboInput, accretion_dilution, fairness_inputs_pack, lbo_simple,
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthContext,
    error::{AppError, AppResult},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/corpfin/accretion", post(run_accretion))
        .route("/api/v1/corpfin/lbo", post(run_lbo))
        .route("/api/v1/corpfin/fairness-inputs", post(run_fairness))
}

#[derive(Serialize)]
struct AccretionResponse {
    data_plane: String,
    notice: String,
    result: bhishma_corpfin::AccretionOutput,
}

async fn run_accretion(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(input): Json<AccretionInput>,
) -> AppResult<Json<AccretionResponse>> {
    let result = accretion_dilution(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(AccretionResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "Accretion/dilution engine (bhishma-corpfin). Model estimate — not advice or a fairness opinion."
            .into(),
        result,
    }))
}

#[derive(Serialize)]
struct LboResponse {
    data_plane: String,
    notice: String,
    result: bhishma_corpfin::LboOutput,
}

async fn run_lbo(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(input): Json<LboInput>,
) -> AppResult<Json<LboResponse>> {
    let result = lbo_simple(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(LboResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "LBO with yearly debt schedule, MOIC/IRR. Still a simplified model — not full covenants."
            .into(),
        result,
    }))
}

#[derive(Deserialize)]
struct FairnessBody {
    acquirer_ticker: String,
    target_ticker: String,
    accretion: AccretionInput,
}

#[derive(Serialize)]
struct FairnessResponse {
    data_plane: String,
    notice: String,
    result: bhishma_corpfin::FairnessInputs,
}

async fn run_fairness(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<FairnessBody>,
) -> AppResult<Json<FairnessResponse>> {
    let result = fairness_inputs_pack(
        &body.acquirer_ticker,
        &body.target_ticker,
        &body.accretion.offer_value,
        &body.accretion,
    )
    .map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(FairnessResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "Fairness-opinion INPUTS PACK only — not a legal fairness opinion.".into(),
        result,
    }))
}
