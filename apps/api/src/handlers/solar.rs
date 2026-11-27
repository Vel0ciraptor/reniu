// Solar calculation & technical compatibility validation handlers

use axum::{extract::State, http::StatusCode, response::Json, Extension};
use reniu_authentication::User;
use reniu_authorization::{require_permission, Permission};
use reniu_engineering::{
    approve_calculation, save_calculation_version, validate_panel_and_inverter,
};
use reniu_solar_engine::{
    hybrid::{calculate as calc_hybrid, HybridInput},
    off_grid::{calculate as calc_off_grid, OffGridInput},
    on_grid::{calculate as calc_on_grid, OnGridInput},
    Inverter, SolarPanel,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::AppState;

pub async fn calculate_on_grid(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(input): Json<OnGridInput>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EngineeringCalculate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let result = calc_on_grid(&input);

    if !result.base.errors.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "errors": result.base.errors
            })),
        ));
    }

    Ok(Json(json!({
        "success": true,
        "data": result
    })))
}

pub async fn calculate_hybrid(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(input): Json<HybridInput>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EngineeringCalculate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let result = calc_hybrid(&input);
    Ok(Json(json!({"success": true, "data": result})))
}

pub async fn calculate_off_grid(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(input): Json<OffGridInput>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EngineeringCalculate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let result = calc_off_grid(&input);
    Ok(Json(json!({"success": true, "data": result})))
}

#[derive(Debug, Deserialize)]
pub struct ValidateCompatibilityPayload {
    pub panel: SolarPanel,
    pub inverter: Inverter,
    pub panels_per_string: u32,
    pub num_strings: u32,
    pub project_id: Option<Uuid>,
    pub system_type: Option<String>,
}

pub async fn validate_solar_system(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<ValidateCompatibilityPayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EngineeringCalculate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let outcome = validate_panel_and_inverter(
        &payload.panel,
        &payload.inverter,
        payload.panels_per_string,
        payload.num_strings,
    );

    if let Some(pid) = payload.project_id {
        let _ = save_calculation_version(
            &state.db,
            pid,
            payload.system_type.as_deref().unwrap_or("on_grid"),
            json!({
                "panels_per_string": payload.panels_per_string,
                "num_strings": payload.num_strings,
            }),
            serde_json::to_value(&outcome).unwrap_or(Value::Null),
            user.id,
        )
        .await;
    }

    Ok(Json(json!({"success": true, "data": outcome})))
}

#[derive(Debug, Deserialize)]
pub struct ApproveCalculationPayload {
    pub has_incompatibilities: bool,
    pub notes: Option<String>,
}

pub async fn post_approve_calculation(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
    Json(payload): Json<ApproveCalculationPayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EngineeringApprove)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let rec = approve_calculation(
        &state.db,
        id,
        user.id,
        payload.has_incompatibilities,
        payload.notes.as_deref(),
    )
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": rec})))
}
