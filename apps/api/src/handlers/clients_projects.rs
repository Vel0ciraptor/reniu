// Client & Project CRUD handlers

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use reniu_authentication::User;
use reniu_authorization::{require_permission, Permission};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::AppState;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Client {
    pub id: Uuid,
    pub full_name: String,
    pub tax_id: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub client_type: Option<String>,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Deserialize)]
pub struct CreateClientPayload {
    pub full_name: String,
    pub tax_id: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub client_type: Option<String>,
    pub notes: Option<String>,
}

pub async fn list_clients(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let rows = sqlx::query_as::<_, Client>(
        "SELECT id, full_name, tax_id, phone, email, address, client_type, notes, created_at
         FROM clients ORDER BY created_at DESC LIMIT 200"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": rows})))
}

pub async fn create_client(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<CreateClientPayload>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    if payload.full_name.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "El nombre o razón social es obligatorio"})),
        ));
    }

    let client = sqlx::query_as::<_, Client>(
        "INSERT INTO clients (id, full_name, tax_id, phone, email, address, client_type, notes, created_by)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
         RETURNING id, full_name, tax_id, phone, email, address, client_type, notes, created_at"
    )
    .bind(Uuid::new_v4())
    .bind(payload.full_name.trim())
    .bind(&payload.tax_id)
    .bind(&payload.phone)
    .bind(&payload.email)
    .bind(&payload.address)
    .bind(payload.client_type.as_deref().unwrap_or("residential"))
    .bind(&payload.notes)
    .bind(user.id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": client}))))
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Project {
    pub id: Uuid,
    pub client_id: Uuid,
    pub name: String,
    pub system_type: Option<String>,
    pub status: String,
    pub department: Option<String>,
    pub municipality: Option<String>,
    pub address: Option<String>,
    pub available_area_m2: Option<Decimal>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectPayload {
    pub client_id: Uuid,
    pub name: String,
    pub system_type: Option<String>,
    pub department: Option<String>,
    pub municipality: Option<String>,
    pub address: Option<String>,
    pub property_type: Option<String>,
    pub connection_type: Option<String>,
    pub phase_type: Option<String>,
    pub voltage: Option<Decimal>,
    pub available_area_m2: Option<Decimal>,
    pub notes: Option<String>,
}

pub async fn create_project(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<CreateProjectPayload>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let project = sqlx::query_as::<_, Project>(
        "INSERT INTO projects (
            id, client_id, name, system_type, department, municipality, address,
            property_type, connection_type, phase_type, voltage, available_area_m2,
            notes, assigned_to, created_by
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$14)
        RETURNING id, client_id, name, system_type, status, department, municipality, address, available_area_m2, created_at"
    )
    .bind(Uuid::new_v4())
    .bind(payload.client_id)
    .bind(payload.name.trim())
    .bind(&payload.system_type)
    .bind(&payload.department)
    .bind(&payload.municipality)
    .bind(&payload.address)
    .bind(&payload.property_type)
    .bind(&payload.connection_type)
    .bind(&payload.phase_type)
    .bind(payload.voltage)
    .bind(payload.available_area_m2)
    .bind(&payload.notes)
    .bind(user.id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": project}))))
}

#[derive(Debug, Deserialize)]
pub struct EnergyBillPayload {
    pub bill_month: i32,
    pub bill_year: i32,
    pub distributor: Option<String>,
    pub tariff_category: Option<String>,
    pub consumption_kwh: Decimal,
    pub amount_usd: Option<Decimal>,
    pub max_demand_kw: Option<Decimal>,
}

pub async fn add_energy_bill(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(project_id): Path<Uuid>,
    Json(payload): Json<EnergyBillPayload>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO energy_bills (
            id, project_id, bill_month, bill_year, distributor, tariff_category,
            consumption_kwh, amount_usd, max_demand_kw
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)"
    )
    .bind(id)
    .bind(project_id)
    .bind(payload.bill_month)
    .bind(payload.bill_year)
    .bind(&payload.distributor)
    .bind(&payload.tariff_category)
    .bind(payload.consumption_kwh)
    .bind(payload.amount_usd)
    .bind(payload.max_demand_kw)
    .execute(&state.db)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": {"id": id}}))))
}

#[derive(Debug, Deserialize)]
pub struct ElectricalLoadPayload {
    pub equipment_name: String,
    pub quantity: i32,
    pub power_w: Decimal,
    pub daily_hours: Decimal,
    pub days_per_month: Option<i32>,
    pub simultaneity: Option<Decimal>,
    pub current_type: Option<String>,
    pub priority: Option<String>,
    pub startup_power_w: Option<Decimal>,
}

pub async fn add_electrical_load(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(project_id): Path<Uuid>,
    Json(payload): Json<ElectricalLoadPayload>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::QuotationsCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let days = Decimal::from(payload.days_per_month.unwrap_or(30));
    let sim = payload.simultaneity.unwrap_or(Decimal::ONE);
    let qty = Decimal::from(payload.quantity);
    let daily_kwh = (qty * payload.power_w * payload.daily_hours * sim / Decimal::from(1000)).round_dp(4);
    let monthly_kwh = (daily_kwh * days).round_dp(4);

    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO electrical_loads (
            id, project_id, equipment_name, quantity, power_w, daily_hours, days_per_month,
            simultaneity, current_type, priority, startup_power_w,
            daily_consumption_kwh, monthly_consumption_kwh
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)"
    )
    .bind(id)
    .bind(project_id)
    .bind(&payload.equipment_name)
    .bind(payload.quantity)
    .bind(payload.power_w)
    .bind(payload.daily_hours)
    .bind(payload.days_per_month.unwrap_or(30))
    .bind(sim)
    .bind(payload.current_type.as_deref().unwrap_or("AC"))
    .bind(payload.priority.as_deref().unwrap_or("normal"))
    .bind(payload.startup_power_w)
    .bind(daily_kwh)
    .bind(monthly_kwh)
    .execute(&state.db)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "success": true,
            "data": {
                "id": id,
                "daily_consumption_kwh": daily_kwh,
                "monthly_consumption_kwh": monthly_kwh
            }
        })),
    ))
}

