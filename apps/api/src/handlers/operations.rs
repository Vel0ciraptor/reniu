// Clients, Projects, Labor, Discounts, Quotations, Financial, Documents handlers

use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::Json,
    Extension,
};
use reniu_authentication::User;
use reniu_authorization::{has_permission, require_permission, Permission};
use reniu_discounts::{evaluate_discounts, list_active_discounts, Discount, QuotationLineForDiscount};
use reniu_documents::{generate_pdf_bytes, DocumentKind, FullReportData};
use reniu_financial::{evaluate_financials, FinancialInput};
use reniu_labor::{calculate_labor_cost, list_surface_types, update_surface_rate, LaborCalculationInput};
use reniu_pricing::{calculate_margin_breakdown, MarginBreakdown};
use reniu_quotations::{approve_quotation, create_quotation, CreateQuotationInput, Quotation};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::AppState;

// ─── Labor Rates ──────────────────────────────────────────────────────────────

pub async fn get_labor_rates(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogView)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let rates = list_surface_types(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;
    Ok(Json(json!({"success": true, "data": rates})))
}

#[derive(Debug, Deserialize)]
pub struct UpdateLaborRatePayload {
    pub base_rate_usd_m2: Decimal,
}

pub async fn put_labor_rate(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateLaborRatePayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::PricingUpdate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let updated = update_surface_rate(&state.db, id, payload.base_rate_usd_m2)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;
    Ok(Json(json!({"success": true, "data": updated})))
}

pub async fn calculate_project_labor(
    State(_state): State<AppState>,
    Extension(_user): Extension<User>,
    Json(input): Json<LaborCalculationInput>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let res = calculate_labor_cost(&input)
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;
    Ok(Json(json!({"success": true, "data": res})))
}

// ─── Discounts ────────────────────────────────────────────────────────────────

pub async fn list_discounts(
    State(state): State<AppState>,
    Extension(_user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let discounts = list_active_discounts(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;
    Ok(Json(json!({"success": true, "data": discounts})))
}

#[derive(Debug, Deserialize)]
pub struct EvaluateDiscountsPayload {
    pub discount_ids: Vec<Uuid>,
    pub lines: Vec<QuotationLineForDiscount>,
    pub system_type: String,
    pub client_type: String,
    #[serde(default)]
    pub manager_approved_ids: HashSet<Uuid>,
}

pub async fn apply_quotation_discounts(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<EvaluateDiscountsPayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let has_apply = has_permission(&state.db, user.id, &Permission::DiscountsApply)
        .await
        .unwrap_or(false);
    let can_approve = has_permission(&state.db, user.id, &Permission::DiscountsApprove)
        .await
        .unwrap_or(false);

    let approved_ids = if can_approve {
        payload.manager_approved_ids
    } else {
        HashSet::new()
    };

    let all_active = list_active_discounts(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;
    let selected: Vec<Discount> = all_active
        .into_iter()
        .filter(|d| payload.discount_ids.contains(&d.id))
        .collect();

    let res = evaluate_discounts(
        &selected,
        &payload.lines,
        &payload.system_type,
        &payload.client_type,
        user.id,
        has_apply,
        &approved_ids,
        OffsetDateTime::now_utc(),
    )
    .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": res})))
}

// ─── Quotations ───────────────────────────────────────────────────────────────

pub async fn list_quotations(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let rows = sqlx::query_as::<_, Quotation>(
        "SELECT * FROM quotations ORDER BY created_at DESC LIMIT 100"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": rows})))
}

pub async fn post_quotation(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(input): Json<CreateQuotationInput>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let q = create_quotation(&state.db, &input, user.id)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": q}))))
}

pub async fn post_approve_quotation(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsApprove)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let q = approve_quotation(&state.db, id, user.id)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": q})))
}

#[derive(Debug, Deserialize)]
pub struct MarginRequest {
    pub cost_usd: Decimal,
    pub sale_price_usd: Decimal,
}

pub async fn calculate_margin(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<MarginRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::PricingViewInternal)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let breakdown: MarginBreakdown =
        calculate_margin_breakdown(payload.cost_usd, payload.sale_price_usd)
            .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": breakdown})))
}

// ─── Financial ────────────────────────────────────────────────────────────────

pub async fn simulate_financial(
    State(_state): State<AppState>,
    Extension(_user): Extension<User>,
    Json(input): Json<FinancialInput>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let res = evaluate_financials(&input)
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;
    Ok(Json(json!({"success": true, "data": res})))
}

// ─── Documents PDF ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct GeneratePdfPayload {
    pub kind: DocumentKind,
    pub report: FullReportData,
}

pub async fn generate_quotation_pdf(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<GeneratePdfPayload>,
) -> Result<(HeaderMap, Vec<u8>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsExport)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let bytes = generate_pdf_bytes(&payload.kind, &payload.report)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/pdf".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}.pdf\"", payload.report.quote_number)
            .parse()
            .unwrap(),
    );

    Ok((headers, bytes))
}

