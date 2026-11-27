// Employee handlers (public + protected with RBAC)

use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::Json,
    Extension,
};
use serde_json::{json, Value};
use uuid::Uuid;

use reniu_authentication::User;
use reniu_authorization::{require_permission, Permission};
use reniu_employees::{
    self as emp,
    qr::{generate_qr_png, generate_qr_svg},
    vcf::{generate_vcf, vcf_filename},
};
use reniu_public_profiles::build_share_metadata;
use crate::AppState;

// ─── Público ──────────────────────────────────────────────────────────────────

pub async fn get_share_metadata(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let profile = emp::get_employee_public_profile(&state.db, &slug).await.map_err(|_| {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Perfil no encontrado"})))
    })?;
    let meta = build_share_metadata(&profile, &state.base_url);
    Ok(Json(json!({"success": true, "data": meta})))
}

pub async fn list_team(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let team = emp::list_published_employees(&state.db).await.map_err(|e| {
        tracing::error!("Error listing team: {e}");
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Error interno"})))
    })?;
    Ok(Json(json!({"success": true, "data": team})))
}

pub async fn get_public_profile(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let profile = emp::get_employee_public_profile(&state.db, &slug).await.map_err(|_| {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Perfil no encontrado"})))
    })?;
    Ok(Json(json!({"success": true, "data": profile})))
}

pub async fn download_vcf(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<(HeaderMap, String), (StatusCode, Json<Value>)> {
    let profile = emp::get_employee_public_profile(&state.db, &slug).await.map_err(|_| {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Perfil no encontrado"})))
    })?;

    let vcf_content = generate_vcf(&profile, &state.base_url);
    let filename = vcf_filename(&profile);

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "text/vcard; charset=utf-8".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}\"", filename).parse().unwrap(),
    );

    Ok((headers, vcf_content))
}

pub async fn get_qr_png(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<(HeaderMap, Vec<u8>), (StatusCode, Json<Value>)> {
    let url = format!("{}/equipo/{}", state.base_url.trim_end_matches('/'), slug);

    let _ = emp::get_employee_public_profile(&state.db, &slug).await.map_err(|_| {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Perfil no encontrado"})))
    })?;

    let png = generate_qr_png(&url, 300).map_err(|e| {
        tracing::error!("Error generating QR: {e}");
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Error generando QR"})))
    })?;

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "image/png".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("inline; filename=\"qr_{}.png\"", slug).parse().unwrap(),
    );

    Ok((headers, png))
}

pub async fn get_qr_svg(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<(HeaderMap, String), (StatusCode, Json<Value>)> {
    let url = format!("{}/equipo/{}", state.base_url.trim_end_matches('/'), slug);

    let _ = emp::get_employee_public_profile(&state.db, &slug).await.map_err(|_| {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Perfil no encontrado"})))
    })?;

    let svg = generate_qr_svg(&url).map_err(|e| {
        tracing::error!("Error generating QR SVG: {e}");
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Error generando QR"})))
    })?;

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "image/svg+xml".parse().unwrap());

    Ok((headers, svg))
}

// ─── Protegido ────────────────────────────────────────────────────────────────

pub async fn list_employees(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EmployeesCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let employees = sqlx::query_as::<_, reniu_employees::Employee>(
        "SELECT * FROM employees ORDER BY sort_order ASC, full_name ASC"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| {
        tracing::error!("DB error: {e}");
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Error interno"})))
    })?;

    Ok(Json(json!({"success": true, "data": employees})))
}

pub async fn get_employee(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EmployeesUpdate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let employee = sqlx::query_as::<_, reniu_employees::Employee>(
        "SELECT * FROM employees WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?
    .ok_or((StatusCode::NOT_FOUND, Json(json!({"error": "No encontrado"}))))?;

    Ok(Json(json!({"success": true, "data": employee})))
}

pub async fn create_employee(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(data): Json<reniu_employees::CreateEmployee>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EmployeesCreate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let employee = emp::create_employee(&state.db, &data, user.id).await.map_err(|e| {
        (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()})))
    })?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": employee}))))
}

pub async fn update_employee(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
    Json(data): Json<reniu_employees::UpdateEmployee>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EmployeesUpdate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let updated = sqlx::query_as::<_, reniu_employees::Employee>(
        "UPDATE employees SET
            full_name = COALESCE($2, full_name),
            job_title = COALESCE($3, job_title),
            department_id = COALESCE($4, department_id),
            bio = COALESCE($5, bio),
            phone = COALESCE($6, phone),
            whatsapp = COALESCE($7, whatsapp),
            email = COALESCE($8, email),
            linkedin_url = COALESCE($9, linkedin_url),
            website_url = COALESCE($10, website_url),
            location = COALESCE($11, location),
            slug = COALESCE($12, slug),
            status = COALESCE($13, status),
            phone_public = COALESCE($14, phone_public),
            email_public = COALESCE($15, email_public),
            whatsapp_public = COALESCE($16, whatsapp_public),
            linkedin_public = COALESCE($17, linkedin_public),
            is_featured = COALESCE($18, is_featured),
            updated_at = NOW()
         WHERE id = $1
         RETURNING *"
    )
    .bind(id)
    .bind(&data.full_name)
    .bind(&data.job_title)
    .bind(data.department_id)
    .bind(&data.bio)
    .bind(&data.phone)
    .bind(&data.whatsapp)
    .bind(&data.email)
    .bind(&data.linkedin_url)
    .bind(&data.website_url)
    .bind(&data.location)
    .bind(&data.slug)
    .bind(&data.status)
    .bind(data.phone_public)
    .bind(data.email_public)
    .bind(data.whatsapp_public)
    .bind(data.linkedin_public)
    .bind(data.is_featured)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?
    .ok_or((StatusCode::NOT_FOUND, Json(json!({"error": "Trabajador no encontrado"}))))?;

    Ok(Json(json!({"success": true, "data": updated})))
}

pub async fn publish_employee(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EmployeesPublish)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    emp::publish_employee(&state.db, id).await.map_err(|e| {
        (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()})))
    })?;
    Ok(Json(json!({"success": true, "message": "Perfil publicado"})))
}

pub async fn deactivate_employee(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::EmployeesDeactivate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    emp::deactivate_employee(&state.db, id).await.map_err(|e| {
        (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()})))
    })?;
    Ok(Json(json!({"success": true, "message": "Trabajador desactivado"})))
}
