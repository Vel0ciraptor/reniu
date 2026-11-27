// Admin dashboard, company settings updates, users & audit handlers

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use reniu_audit::list_audit_logs;
use reniu_authentication::{hash_password, User};
use reniu_authorization::{require_permission, Permission};
use reniu_website::{list_contact_requests, upsert_setting};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::AppState;

/// Dashboard administrativo con indicadores reales desde PostgreSQL (§7.1)
pub async fn dashboard_metrics(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::AdminFull)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let row = sqlx::query(
        "SELECT
            (SELECT COUNT(*) FROM employees) AS total_employees,
            (SELECT COUNT(*) FROM employees WHERE status <> 'deactivated') AS active_employees,
            (SELECT COUNT(*) FROM employees WHERE status = 'published') AS public_profiles,
            (SELECT COUNT(*) FROM clients) AS registered_clients,
            (SELECT COUNT(*) FROM projects WHERE status = 'active') AS active_projects,
            (SELECT COUNT(*) FROM quotations) AS total_quotations,
            (SELECT COUNT(*) FROM quotations WHERE status IN ('draft','pending_review')) AS pending_quotations,
            (SELECT COUNT(*) FROM quotations WHERE status = 'approved') AS approved_quotations,
            (SELECT COALESCE(SUM(total_usd), 0)::text FROM quotations WHERE status = 'approved') AS total_quoted_usd,
            (SELECT COALESCE(SUM(discount_total_usd), 0)::text FROM quotations WHERE status = 'approved') AS total_discounts_usd"
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({
        "success": true,
        "data": {
            "total_employees": row.try_get::<i64, _>("total_employees").unwrap_or(0),
            "active_employees": row.try_get::<i64, _>("active_employees").unwrap_or(0),
            "public_profiles": row.try_get::<i64, _>("public_profiles").unwrap_or(0),
            "registered_clients": row.try_get::<i64, _>("registered_clients").unwrap_or(0),
            "active_projects": row.try_get::<i64, _>("active_projects").unwrap_or(0),
            "total_quotations": row.try_get::<i64, _>("total_quotations").unwrap_or(0),
            "pending_quotations": row.try_get::<i64, _>("pending_quotations").unwrap_or(0),
            "approved_quotations": row.try_get::<i64, _>("approved_quotations").unwrap_or(0),
            "total_quoted_usd": row.try_get::<String, _>("total_quoted_usd").unwrap_or_else(|_| "0".into()),
            "total_discounts_usd": row.try_get::<String, _>("total_discounts_usd").unwrap_or_else(|_| "0".into()),
        }
    })))
}

#[derive(Debug, Deserialize)]
pub struct AuditQuery {
    pub entity_type: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub async fn get_audit_logs(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::AuditView)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let logs = list_audit_logs(
        &state.db,
        q.entity_type.as_deref(),
        q.limit.unwrap_or(50).min(200),
        q.offset.unwrap_or(0).max(0),
    )
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": logs})))
}

#[derive(Debug, Deserialize)]
pub struct UpdateCompanySettingPayload {
    pub key: String,
    pub value: String,
}

pub async fn update_company_setting(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<UpdateCompanySettingPayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::AdminFull)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    upsert_setting(&state.db, &payload.key, &payload.value, user.id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "message": "Configuración actualizada"})))
}

pub async fn get_contact_requests(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::AdminFull)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let rows = list_contact_requests(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": rows})))
}

#[derive(Debug, Deserialize)]
pub struct CreateUserPayload {
    pub email: String,
    pub display_name: String,
    pub password: String,
    pub role_name: String,
    pub employee_id: Option<Uuid>,
}

pub async fn create_user(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<CreateUserPayload>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::AdminFull)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    if payload.password.len() < 8 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "La contraseña debe tener al menos 8 caracteres"})),
        ));
    }

    let hash = hash_password(&payload.password)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    let new_user_id = Uuid::new_v4();
    let mut tx = state.db.begin().await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
    })?;

    sqlx::query(
        "INSERT INTO users (id, email, display_name, password_hash, employee_id)
         VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(new_user_id)
    .bind(payload.email.trim().to_lowercase())
    .bind(payload.display_name.trim())
    .bind(&hash)
    .bind(payload.employee_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    let role_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM roles WHERE name = $1")
        .bind(&payload.role_name)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    let role_id = role_id.ok_or((
        StatusCode::BAD_REQUEST,
        Json(json!({"error": format!("Rol '{}' no existe", payload.role_name)})),
    ))?;

    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
        .bind(new_user_id)
        .bind(role_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    tx.commit().await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
    })?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "success": true,
            "data": { "id": new_user_id, "email": payload.email, "role": payload.role_name }
        })),
    ))
}

