// RENIU Solar Platform — Control de acceso web/local por rol y permisos
// Cuando PostgreSQL está activo: exige sesión válida y aplica permisos reales
// (Admin: Oscar, Mario, Rodrigo; Vendedor/Cotizador: Marcos Lopes).
// Cuando no hay PostgreSQL (vista previa localhost): permite probar en modo local.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Redirect, Response},
};
use axum_extra::extract::CookieJar;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use reniu_authentication::{validate_session, SESSION_COOKIE_NAME};
use reniu_authorization::{has_permission, Permission};
use reniu_database::DbPool;

#[derive(Debug, Clone, Serialize)]
pub struct AccessContext {
    pub user_id: Option<Uuid>,
    pub display_name: String,
    pub email: String,
    pub role: String,
    pub is_admin: bool,
    pub can_view_internal: bool,
    pub can_edit_inventory: bool,
    pub can_edit_cre: bool,
    pub can_quote: bool,
    pub has_database: bool,
}

impl AccessContext {
    pub fn local_preview() -> Self {
        Self {
            user_id: None,
            display_name: "Vista Local (Sin PostgreSQL)".into(),
            email: "local@reniusrl.com".into(),
            role: "Local".into(),
            is_admin: true,
            can_view_internal: true,
            can_edit_inventory: true,
            can_edit_cre: true,
            can_quote: true,
            has_database: false,
        }
    }
}

/// Resuelve el contexto de acceso actual.
/// - Si `pool` es `None`: devuelve `Ok(AccessContext::local_preview())`.
/// - Si `pool` es `Some`: valida la cookie de sesión y consulta permisos en PostgreSQL.
pub async fn resolve_access(
    pool: Option<&DbPool>,
    jar: &CookieJar,
) -> Result<AccessContext, StatusCode> {
    let Some(pool) = pool else {
        return Ok(AccessContext::local_preview());
    };

    let token = jar
        .get(SESSION_COOKIE_NAME)
        .map(|c| c.value().to_string())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let user = validate_session(pool, &token)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let is_admin = has_permission(pool, user.id, &Permission::AdminFull)
        .await
        .unwrap_or(false);
    let can_view_internal = is_admin
        || has_permission(pool, user.id, &Permission::PricingViewInternal)
            .await
            .unwrap_or(false);
    let can_edit_inventory = is_admin
        || has_permission(pool, user.id, &Permission::CatalogUpdate)
            .await
            .unwrap_or(false);
    let can_quote = is_admin
        || has_permission(pool, user.id, &Permission::QuotationsCreate)
            .await
            .unwrap_or(false);

    let role: String = sqlx::query_scalar(
        "SELECT r.name FROM user_roles ur JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = $1 LIMIT 1",
    )
    .bind(user.id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .unwrap_or_else(|| {
        if is_admin {
            "Admin".into()
        } else {
            "Vendedor".into()
        }
    });

    Ok(AccessContext {
        user_id: Some(user.id),
        display_name: user.display_name,
        email: user.email,
        role,
        is_admin,
        can_view_internal,
        can_edit_inventory,
        can_edit_cre: is_admin,
        can_quote,
        has_database: true,
    })
}

pub fn unauthorized_json() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({"success": false, "error": "Debe iniciar sesión para acceder"})),
    )
}

pub fn forbidden_json(msg: &str) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::FORBIDDEN,
        Json(json!({"success": false, "error": msg})),
    )
}

pub fn redirect_login() -> Response {
    Redirect::to("/app/login").into_response()
}

pub fn redirect_cotizador() -> Response {
    Redirect::to("/app/cotizador").into_response()
}
