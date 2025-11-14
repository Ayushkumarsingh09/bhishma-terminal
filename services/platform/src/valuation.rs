//! Valuation API wrapping `bhishma-valuation` pure engines.

use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use bhishma_common::DataPlane;
use bhishma_valuation::{
    CompPeer, DcfInput, SensitivityRequest, dcf_gordon, dcf_sensitivity, trading_comps,
};
use rust_xlsxwriter::Workbook;
use serde::Serialize;

use crate::{
    auth::AuthContext,
    error::{AppError, AppResult},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/valuation/dcf", post(run_dcf))
        .route("/api/v1/valuation/dcf/sensitivity", post(run_sensitivity))
        .route("/api/v1/valuation/comps", post(run_comps))
        .route("/api/v1/valuation/dcf/export.xlsx", post(export_dcf_xlsx))
}

#[derive(Serialize)]
struct DcfResponse {
    data_plane: String,
    notice: String,
    result: bhishma_valuation::DcfOutput,
}

async fn run_dcf(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(input): Json<DcfInput>,
) -> AppResult<Json<DcfResponse>> {
    let _ = user.data_plane;
    let result = dcf_gordon(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(DcfResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DCF Gordon-growth engine (package bhishma-valuation). Outputs are model estimates, not advice."
            .into(),
        result,
    }))
}

#[derive(Serialize)]
struct SensitivityResponse {
    data_plane: String,
    notice: String,
    result: bhishma_valuation::SensitivityOutput,
}

async fn run_sensitivity(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(input): Json<SensitivityRequest>,
) -> AppResult<Json<SensitivityResponse>> {
    let result = dcf_sensitivity(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(SensitivityResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: "DCF sensitivity grid — value/share across WACC × terminal growth.".into(),
        result,
    }))
}

#[derive(Serialize)]
struct CompsResponse {
    data_plane: String,
    notice: String,
    result: bhishma_valuation::CompsOutput,
}

async fn run_comps(
    State(_state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(peers): Json<Vec<CompPeer>>,
) -> AppResult<Json<CompsResponse>> {
    let result = trading_comps(&peers).map_err(|e| AppError::bad_request(e.to_string()))?;
    Ok(Json(CompsResponse {
        data_plane: user.data_plane.as_str().into(),
        notice: match user.data_plane {
            DataPlane::Live => {
                "LIVE comps math only — ensure peer inputs come from entitled sources.".into()
            }
            _ => "Trading comps multiples (EV/Rev, EV/EBITDA, P/E) with medians.".into(),
        },
        result,
    }))
}

async fn export_dcf_xlsx(
    State(_state): State<AppState>,
    AuthContext(_user): AuthContext,
    Json(input): Json<DcfInput>,
) -> AppResult<Response> {
    let result = dcf_gordon(&input).map_err(|e| AppError::bad_request(e.to_string()))?;
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.write_string(0, 0, "Metric").map_err(xlsx_err)?;
    sheet.write_string(0, 1, "Value").map_err(xlsx_err)?;
    let rows = [
        ("enterprise_value", result.enterprise_value.as_str()),
        ("equity_value", result.equity_value.as_str()),
        ("value_per_share", result.value_per_share.as_str()),
        ("terminal_value", result.terminal_value.as_str()),
        ("pv_explicit", result.pv_explicit.as_str()),
        ("pv_terminal", result.pv_terminal.as_str()),
    ];
    for (i, (k, v)) in rows.iter().enumerate() {
        let row = (i + 1) as u32;
        sheet.write_string(row, 0, *k).map_err(xlsx_err)?;
        sheet.write_string(row, 1, *v).map_err(xlsx_err)?;
    }
    let bytes = workbook.save_to_buffer().map_err(xlsx_err)?;
    Ok(xlsx_response("dcf-output.xlsx", bytes))
}

fn xlsx_err(e: rust_xlsxwriter::XlsxError) -> AppError {
    AppError::internal(e.to_string())
}

fn xlsx_response(filename: &str, bytes: Vec<u8>) -> Response {
    Response::builder()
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
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
