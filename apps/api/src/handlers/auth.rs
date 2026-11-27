// Auth handlers

use axum::{extract::State, http::StatusCode, response::Json};
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::CookieJar;
use serde_json::json;
use time::Duration;

use reniu_authentication::{
    authenticate, create_session, invalidate_session, validate_session, LoginRequest,
    SESSION_COOKIE_NAME, SESSION_DURATION_DAYS,
};
use crate::AppState;

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let user = authenticate(&state.db, &req).await.map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"success": false, "message": "Credenciales inválidas"})),
        )
    })?;

    let session = create_session(&state.db, user.id, None, None)
        .await
        .map_err(|e| {
            tracing::error!("Error creating session: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"success": false, "message": "Error interno"})),
            )
        })?;

    let cookie = Cookie::build((SESSION_COOKIE_NAME, session.token))
        .http_only(true)
        .secure(cfg!(not(debug_assertions)))
        .same_site(SameSite::Lax)
        .max_age(Duration::days(SESSION_DURATION_DAYS))
        .path("/")
        .build();

    Ok((
        jar.add(cookie),
        Json(json!({
            "success": true,
            "data": {
                "id": user.id,
                "email": user.email,
                "display_name": user.display_name
            }
        })),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> (CookieJar, Json<serde_json::Value>) {
    if let Some(cookie) = jar.get(SESSION_COOKIE_NAME) {
        let _ = invalidate_session(&state.db, cookie.value()).await;
    }
    let removal = Cookie::build((SESSION_COOKIE_NAME, ""))
        .path("/")
        .max_age(Duration::seconds(-1))
        .build();
    (
        jar.add(removal),
        Json(json!({"success": true, "message": "Sesión cerrada"})),
    )
}

pub async fn me(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let token = jar
        .get(SESSION_COOKIE_NAME)
        .map(|c| c.value().to_string())
        .ok_or((
            StatusCode::UNAUTHORIZED,
            Json(json!({"success": false, "message": "No autenticado"})),
        ))?;

    let user = validate_session(&state.db, &token).await.map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"success": false, "message": "Sesión inválida"})),
        )
    })?;

    Ok(Json(json!({
        "success": true,
        "data": {
            "id": user.id,
            "email": user.email,
            "display_name": user.display_name
        }
    })))
}
