// Company / institutional website handlers

use axum::{extract::State, http::StatusCode, response::Json};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use crate::AppState;

pub async fn get_company_info(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let rows = sqlx::query("SELECT key, value FROM company_settings ORDER BY key")
        .fetch_all(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    let mut map = serde_json::Map::new();
    for r in rows {
        let key: String = r.try_get("key").unwrap_or_default();
        let val: Option<String> = r.try_get("value").unwrap_or(None);
        map.insert(key, Value::String(val.unwrap_or_default()));
    }

    Ok(Json(json!({"success": true, "data": map})))
}

pub async fn get_services(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let rows = sqlx::query(
        "SELECT id, name, description, icon, sort_order FROM services WHERE is_active = true ORDER BY sort_order"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    let data: Vec<Value> = rows.into_iter().map(|s| json!({
        "id": s.try_get::<uuid::Uuid, _>("id").ok(),
        "name": s.try_get::<String, _>("name").ok(),
        "description": s.try_get::<Option<String>, _>("description").ok().flatten(),
        "icon": s.try_get::<Option<String>, _>("icon").ok().flatten(),
        "sort_order": s.try_get::<i32, _>("sort_order").ok(),
    })).collect();

    Ok(Json(json!({"success": true, "data": data})))
}

pub async fn get_projects(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let rows = sqlx::query(
        "SELECT id, name, location, installation_type, installed_power_kwp::text AS installed_power_kwp,
                description, installation_date::text AS installation_date, technology_used, is_featured
         FROM projects_gallery WHERE is_published = true ORDER BY is_featured DESC, installation_date DESC"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    let data: Vec<Value> = rows.into_iter().map(|p| json!({
        "id": p.try_get::<uuid::Uuid, _>("id").ok(),
        "name": p.try_get::<String, _>("name").ok(),
        "location": p.try_get::<Option<String>, _>("location").ok().flatten(),
        "installation_type": p.try_get::<Option<String>, _>("installation_type").ok().flatten(),
        "installed_power_kwp": p.try_get::<Option<String>, _>("installed_power_kwp").ok().flatten(),
        "description": p.try_get::<Option<String>, _>("description").ok().flatten(),
        "installation_date": p.try_get::<Option<String>, _>("installation_date").ok().flatten(),
        "technology_used": p.try_get::<Option<String>, _>("technology_used").ok().flatten(),
        "is_featured": p.try_get::<bool, _>("is_featured").ok(),
    })).collect();

    Ok(Json(json!({"success": true, "data": data})))
}

#[derive(Debug, Deserialize)]
pub struct ContactRequest {
    pub full_name: String,
    pub phone: String,
    pub email: Option<String>,
    pub project_type: Option<String>,
    pub message: String,
    pub privacy_accepted: bool,
}

pub async fn submit_contact(
    State(state): State<AppState>,
    Json(req): Json<ContactRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    if !req.privacy_accepted {
        return Err((StatusCode::BAD_REQUEST, Json(json!({"error": "Debe aceptar la política de privacidad"}))));
    }
    if req.full_name.trim().is_empty() || req.phone.trim().is_empty() || req.message.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, Json(json!({"error": "Nombre, teléfono y mensaje son obligatorios"}))));
    }

    sqlx::query(
        "INSERT INTO contact_requests (full_name, phone, email, project_type, message, privacy_accepted)
         VALUES ($1, $2, $3, $4, $5, $6)"
    )
    .bind(&req.full_name)
    .bind(&req.phone)
    .bind(&req.email)
    .bind(&req.project_type)
    .bind(&req.message)
    .bind(req.privacy_accepted)
    .execute(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({
        "success": true,
        "message": "Su mensaje fue recibido. Nos comunicaremos con usted a la brevedad."
    }))))
}
