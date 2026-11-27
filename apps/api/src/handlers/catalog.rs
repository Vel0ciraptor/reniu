// Catalog & Excel Import handlers

use axum::{
    extract::{Multipart, Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use reniu_authentication::User;
use reniu_authorization::{require_permission, Permission};
use reniu_catalog::{
    self as cat, CreateProduct, ProductCommercialView, UpdateProduct,
};
use reniu_excel_import::{
    confirm_import, inspect_workbook, validate_import, ColumnMapping, ImportValidationReport,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use uuid::Uuid;

use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ProductListQuery {
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    pub only_active: Option<bool>,
}

pub async fn list_categories(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogView)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let cats = cat::list_categories(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;
    Ok(Json(json!({"success": true, "data": cats})))
}

pub async fn list_products(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Query(q): Query<ProductListQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogView)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let can_view_internal = reniu_authorization::has_permission(
        &state.db,
        user.id,
        &Permission::PricingViewInternal,
    )
    .await
    .unwrap_or(false);

    let products = cat::list_products(
        &state.db,
        q.category_id,
        q.search.as_deref(),
        q.only_active.unwrap_or(true),
    )
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    if can_view_internal {
        Ok(Json(json!({"success": true, "data": products})))
    } else {
        // Vendedores NO pueden ver cost_price (§6.4, §15.3)
        let commercial: Vec<ProductCommercialView> = products.into_iter().map(Into::into).collect();
        Ok(Json(json!({"success": true, "data": commercial})))
    }
}

pub async fn get_product(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogView)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let product = cat::get_product(&state.db, id)
        .await
        .map_err(|e| (StatusCode::NOT_FOUND, Json(json!({"error": e.to_string()}))))?;

    let can_view_internal = reniu_authorization::has_permission(
        &state.db,
        user.id,
        &Permission::PricingViewInternal,
    )
    .await
    .unwrap_or(false);

    if can_view_internal {
        Ok(Json(json!({"success": true, "data": product})))
    } else {
        Ok(Json(json!({"success": true, "data": ProductCommercialView::from(product)})))
    }
}

pub async fn create_product(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<CreateProduct>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogUpdate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let product = cat::create_product(&state.db, &payload, user.id, "manual", None)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": product}))))
}

pub async fn update_product(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateProduct>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogUpdate)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let product = cat::update_product(&state.db, id, &payload, user.id, "manual")
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": product})))
}

pub async fn price_history(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::PricingViewInternal)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let history = cat::list_price_history(&state.db, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": history})))
}

pub async fn catalog_versions(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogView)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let versions = cat::list_catalog_versions(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": versions})))
}

// ─── Excel Imports ────────────────────────────────────────────────────────────

pub async fn upload_excel_import(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogImport)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let orig_name = field.file_name().unwrap_or("catalogo.xlsx").to_string();
        let lower = orig_name.to_lowercase();
        if !lower.ends_with(".xlsx") && !lower.ends_with(".xls") && !lower.ends_with(".csv") {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Formato no permitido. Use .xlsx, .xls o .csv"})),
            ));
        }

        let bytes = field
            .bytes()
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

        let import_id = Uuid::new_v4();
        let dir = PathBuf::from(&state.storage_path).join("excel");
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

        let dest = dir.join(format!("{import_id}_{}", orig_name.replace(['/', '\\'], "_")));
        tokio::fs::write(&dest, &bytes)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

        let sheets = inspect_workbook(&dest)
            .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

        sqlx::query(
            "INSERT INTO excel_imports (id, file_name, file_path, file_size, status, imported_by, started_at)
             VALUES ($1, $2, $3, $4, 'preview', $5, NOW())"
        )
        .bind(import_id)
        .bind(&orig_name)
        .bind(dest.to_string_lossy().to_string())
        .bind(bytes.len() as i64)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

        return Ok((
            StatusCode::CREATED,
            Json(json!({
                "success": true,
                "data": {
                    "import_id": import_id,
                    "file_name": orig_name,
                    "sheets": sheets
                }
            })),
        ));
    }

    Err((
        StatusCode::BAD_REQUEST,
        Json(json!({"error": "No se adjuntó ningún archivo en el campo 'file'"})),
    ))
}

#[derive(Debug, Deserialize)]
pub struct ValidateImportPayload {
    pub sheet_name: String,
    pub mappings: Vec<ColumnMapping>,
}

pub async fn validate_excel_import(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(import_id): Path<Uuid>,
    Json(payload): Json<ValidateImportPayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogImport)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let file_path: String = sqlx::query_scalar("SELECT file_path FROM excel_imports WHERE id = $1")
        .bind(import_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?
        .ok_or((StatusCode::NOT_FOUND, Json(json!({"error": "Importación no encontrada"}))))?;

    let report = validate_import(
        &state.db,
        std::path::Path::new(&file_path),
        &payload.sheet_name,
        &payload.mappings,
    )
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({"success": true, "data": report})))
}

#[derive(Debug, Deserialize)]
pub struct ConfirmImportPayload {
    pub version_label: String,
    pub report: ImportValidationReport,
}

pub async fn confirm_excel_import(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(import_id): Path<Uuid>,
    Json(payload): Json<ConfirmImportPayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_permission(&state.db, user.id, &Permission::CatalogImport)
        .await
        .map_err(|e| (StatusCode::FORBIDDEN, Json(json!({"error": e.to_string()}))))?;

    let version_id = confirm_import(
        &state.db,
        import_id,
        &payload.version_label,
        &payload.report,
        user.id,
    )
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    Ok(Json(json!({
        "success": true,
        "data": { "catalog_version_id": version_id }
    })))
}

