// RENIU Solar Platform — Recuperación de contraseña para el equipo
//
// Flujo:
// 1. `/app/recuperar` (GET) muestra el formulario de correo.
// 2. `/app/recuperar` (POST) genera un token de un solo uso y envía el enlace
//    SOLO si el correo pertenece a la lista blanca del equipo.
// 3. `/app/restablecer?token=...` (GET) muestra el formulario de nueva contraseña.
// 4. `/app/restablecer` (POST) valida el token, guarda la nueva contraseña y
//    cierra todas las sesiones activas del usuario.
//
// La lista blanca se configura con `TEAM_EMAILS` (separada por comas). Si no
// está definida se usan las cuentas del equipo RENIU.

use axum::{
    extract::{Extension, Form, Query},
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
};
use serde::Deserialize;
use sqlx::PgPool;
use tracing::{error, info, warn};
use uuid::Uuid;

use reniu_authentication::hash_password;
use reniu_database::DbPool;

use crate::mailer;

const RESET_TTL_MINUTES: i64 = 30;
const RESET_COOLDOWN_SECONDS: i64 = 120;
const RESET_MAX_PER_HOUR: i64 = 5;

const DEFAULT_TEAM_EMAILS: &[&str] = &[
    "ozabala@reniusrl.com",
    "msandi@reniusrl.com",
    "rrueda@reniusrl.com",
    "mlopes@reniusrl.com",
];

#[derive(Debug, Deserialize)]
pub struct ForgotForm {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct ResetQuery {
    pub token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ResetForm {
    pub token: String,
    pub password: String,
    pub confirm: String,
}

/// Lista blanca de correos que pueden solicitar el restablecimiento.
fn team_emails() -> Vec<String> {
    let configured: Vec<String> = std::env::var("TEAM_EMAILS")
        .unwrap_or_default()
        .split(',')
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .collect();

    if configured.is_empty() {
        DEFAULT_TEAM_EMAILS
            .iter()
            .map(|value| value.to_string())
            .collect()
    } else {
        configured
    }
}

fn is_team_email(email: &str) -> bool {
    let email = email.trim().to_ascii_lowercase();
    team_emails().iter().any(|allowed| *allowed == email)
}

fn base_url() -> String {
    std::env::var("BASE_URL")
        .ok()
        .map(|value| value.trim().trim_end_matches('/').to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "https://www.reniusrl.com".to_string())
}

fn new_token() -> String {
    use rand::RngCore;

    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hash_token(token: &str) -> String {
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn page(status: StatusCode, title: &str, body_html: &str) -> Response {
    let html = format!(
        r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title} — RENIU</title>
</head>
<body style="font-family: system-ui, -apple-system, 'Segoe UI', sans-serif; background:#F4F6F8; display:flex; min-height:100vh; align-items:center; justify-content:center; margin:0; padding:1rem;">
  <div style="background:white; padding:2rem; border-radius:16px; border:1px solid #E8EEF4; max-width:440px; width:100%; box-shadow:0 12px 30px rgba(11,60,115,0.06);">
    <div style="text-align:center; margin-bottom:1.25rem;">
      <span style="color:#0B3C73; font-weight:800; letter-spacing:0.05em; font-size:1.25rem;">RENIU</span>
    </div>
    <h1 style="color:#0B3C73; margin:0 0 1rem; font-size:1.35rem; text-align:center;">{title}</h1>
    {body_html}
  </div>
</body>
</html>"#
    );

    let mut response = (status, Html(html)).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn input_style() -> &'static str {
    "width:100%; padding:0.75rem; border:1px solid #E8EEF4; border-radius:8px; box-sizing:border-box;"
}

fn link_style() -> &'static str {
    "color:#20A564; font-weight:600; text-decoration:none;"
}

/// Mensaje genérico: no revela si el correo existe.
fn generic_sent() -> Response {
    page(
        StatusCode::OK,
        "Revisa tu correo",
        r#"<p style="color:#17324D; line-height:1.6;">
            Si el correo pertenece al equipo RENIU, enviamos un enlace para crear una nueva contraseña.
            Revisa también la carpeta de spam. El enlace vence en 30 minutos.
        </p>
        <p style="text-align:center; margin-top:1.25rem;">
            <a href="/app/login" style="color:#20A564; font-weight:600; text-decoration:none;">← Volver al inicio de sesión</a>
        </p>"#,
    )
}

fn invalid_token() -> Response {
    page(
        StatusCode::BAD_REQUEST,
        "Enlace no válido",
        r#"<p style="color:#17324D; line-height:1.6;">
            El enlace expiró o ya fue utilizado. Solicita uno nuevo para continuar.
        </p>
        <p style="text-align:center; margin-top:1.25rem;">
            <a href="/app/recuperar" style="color:#20A564; font-weight:600; text-decoration:none;">Solicitar un nuevo enlace</a>
        </p>"#,
    )
}

fn service_unavailable(message: &str) -> Response {
    page(
        StatusCode::SERVICE_UNAVAILABLE,
        "Servicio no disponible",
        &format!(
            r#"<p style="color:#17324D; line-height:1.6;">{message}</p>
            <p style="text-align:center; margin-top:1.25rem;">
                <a href="/app/login" style="color:#20A564; font-weight:600; text-decoration:none;">Volver al inicio de sesión</a>
            </p>"#
        ),
    )
}

pub async fn forgot_page() -> Response {
    page(
        StatusCode::OK,
        "Recuperar acceso",
        &format!(
            r#"<p style="color:#17324D; line-height:1.6; margin-bottom:1.25rem;">
                Ingresa tu correo corporativo. Solo las cuentas del equipo RENIU pueden solicitar el restablecimiento.
            </p>
            <form action="/app/recuperar" method="post">
                <div style="margin-bottom:1.25rem;">
                    <label for="email" style="display:block; margin-bottom:0.4rem; color:#17324D;">Correo electrónico</label>
                    <input id="email" type="email" name="email" required autocomplete="email"
                        placeholder="correo@reniusrl.com" style="{}"/>
                </div>
                <button type="submit" class="btn-primary" style="width:100%; background:#20A564; color:#fff; border:0; border-radius:10px; padding:0.85rem; font-weight:700; cursor:pointer;">
                    Enviar enlace de restablecimiento
                </button>
            </form>
            <p style="text-align:center; margin-top:1rem;">
                <a href="/app/login" style="{}">← Volver al inicio de sesión</a>
            </p>"#,
            input_style(),
            link_style()
        ),
    )
}

pub async fn forgot_action(
    Extension(pool): Extension<Option<DbPool>>,
    Form(form): Form<ForgotForm>,
) -> Response {
    let email = form.email.trim().to_ascii_lowercase();

    // Fuera de la lista blanca: misma respuesta que un envío correcto.
    if !is_team_email(&email) {
        warn!("Solicitud de restablecimiento para correo no autorizado: {email}");
        return generic_sent();
    }

    let Some(pool) = pool else {
        return service_unavailable(
            "La base de datos no está configurada, por lo que el restablecimiento no está disponible.",
        );
    };

    let user: Option<(Uuid, String)> = match sqlx::query_as(
        "SELECT id, display_name FROM users WHERE email = $1 AND is_active = true",
    )
    .bind(&email)
    .fetch_optional(&pool)
    .await
    {
        Ok(user) => user,
        Err(error) => {
            error!("Error consultando usuario para restablecimiento: {error}");
            return generic_sent();
        }
    };

    let Some((user_id, display_name)) = user else {
        // Aunque esté en la lista blanca, si no existe la cuenta no se crea ni se revela.
        warn!(
            "Solicitud de restablecimiento para cuenta inexistente: {email}. \
             Define la contraseña inicial en Dokploy (p. ej. MARCOS_PASSWORD) y redespliega para crearla."
        );
        return generic_sent();
    };

    if let Err(error) = enforce_rate_limit(&pool, user_id).await {
        warn!("Límite de restablecimientos para {email}: {error}");
        return generic_sent();
    }

    let token = new_token();
    let token_hash = hash_token(&token);

    let insert = sqlx::query(
        "INSERT INTO password_reset_tokens (id, user_id, token_hash, expires_at)
         VALUES ($1, $2, $3, NOW() + make_interval(mins => $4))",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(&token_hash)
    .bind(RESET_TTL_MINUTES as i32)
    .execute(&pool)
    .await;

    if let Err(error) = insert {
        error!("No se pudo guardar el token de restablecimiento: {error}");
        return page(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo procesar",
            r#"<p style="color:#17324D; line-height:1.6;">Ocurrió un error al generar el enlace. Intenta nuevamente en unos minutos.</p>"#,
        );
    }

    // Limpieza oportunista de tokens vencidos.
    let _ = sqlx::query(
        "DELETE FROM password_reset_tokens WHERE expires_at < NOW() - interval '1 day'",
    )
    .execute(&pool)
    .await;

    let link = format!("{}/app/restablecer?token={}", base_url(), token);

    if mailer::is_configured() {
        match mailer::send_password_reset(&email, &display_name, &link, RESET_TTL_MINUTES).await {
            Ok(()) => {
                info!("Enlace de restablecimiento enviado a {email}");
                return generic_sent();
            }
            Err(error) => {
                warn!("Falló el envío del correo a {email}: {error}");
            }
        }
    } else {
        warn!("SMTP no configurado; se usará el enlace de los logs para {email}");
    }

    // Respaldo: el administrador puede leer el enlace en los logs del servidor.
    info!(
        "Enlace de restablecimiento para {email} (válido {} min): {link}",
        RESET_TTL_MINUTES
    );

    page(
        StatusCode::OK,
        "Revisa tu correo",
        r#"<p style="color:#17324D; line-height:1.6;">
            Si el correo pertenece al equipo RENIU, generamos un enlace para crear una nueva contraseña.
            El envío automático de correo no está disponible en este momento; un administrador puede
            obtener el enlace en los registros del servidor.
        </p>
        <p style="text-align:center; margin-top:1.25rem;">
            <a href="/app/login" style="color:#20A564; font-weight:600; text-decoration:none;">← Volver al inicio de sesión</a>
        </p>"#,
    )
}

async fn enforce_rate_limit(pool: &PgPool, user_id: Uuid) -> anyhow::Result<()> {
    let recent: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM password_reset_tokens
            WHERE user_id = $1 AND created_at > NOW() - make_interval(secs => $2)
        )",
    )
    .bind(user_id)
    .bind(RESET_COOLDOWN_SECONDS as f64)
    .fetch_one(pool)
    .await?;

    if recent {
        anyhow::bail!("solicitud demasiado reciente");
    }

    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM password_reset_tokens
         WHERE user_id = $1 AND created_at > NOW() - interval '1 hour'",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    if count >= RESET_MAX_PER_HOUR {
        anyhow::bail!("demasiadas solicitudes por hora");
    }

    Ok(())
}

async fn find_token(pool: &PgPool, token: &str) -> anyhow::Result<Option<(Uuid, String)>> {
    if token.len() < 32 {
        return Ok(None);
    }

    let found: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT u.id, u.email
         FROM password_reset_tokens t
         JOIN users u ON u.id = t.user_id
         WHERE t.token_hash = $1
           AND t.used_at IS NULL
           AND t.expires_at > NOW()
           AND u.is_active = true",
    )
    .bind(hash_token(token))
    .fetch_optional(pool)
    .await?;

    Ok(found)
}

pub async fn reset_page(
    Extension(pool): Extension<Option<DbPool>>,
    Query(query): Query<ResetQuery>,
) -> Response {
    let Some(pool) = pool else {
        return service_unavailable("La base de datos no está configurada.");
    };

    let token = query.token.unwrap_or_default();
    let found = match find_token(&pool, &token).await {
        Ok(found) => found,
        Err(error) => {
            error!("Error validando token de restablecimiento: {error}");
            return service_unavailable("No se pudo validar el enlace. Intenta nuevamente.");
        }
    };

    let Some((_, email)) = found else {
        return invalid_token();
    };

    page(
        StatusCode::OK,
        "Nueva contraseña",
        &format!(
            r#"<p style="color:#17324D; line-height:1.6; margin-bottom:1.25rem;">
                Cuenta: <strong>{email}</strong><br>
                Define una contraseña de al menos 8 caracteres.
            </p>
            <form action="/app/restablecer" method="post">
                <input type="hidden" name="token" value="{token}">
                <div style="margin-bottom:1rem;">
                    <label for="password" style="display:block; margin-bottom:0.4rem; color:#17324D;">Nueva contraseña</label>
                    <input id="password" type="password" name="password" required minlength="8"
                        autocomplete="new-password" style="{input}"/>
                </div>
                <div style="margin-bottom:1.25rem;">
                    <label for="confirm" style="display:block; margin-bottom:0.4rem; color:#17324D;">Repetir contraseña</label>
                    <input id="confirm" type="password" name="confirm" required minlength="8"
                        autocomplete="new-password" style="{input}"/>
                </div>
                <button type="submit" style="width:100%; background:#20A564; color:#fff; border:0; border-radius:10px; padding:0.85rem; font-weight:700; cursor:pointer;">
                    Guardar nueva contraseña
                </button>
            </form>"#,
            email = esc(&email),
            token = esc(&token),
            input = input_style()
        ),
    )
}

pub async fn reset_action(
    Extension(pool): Extension<Option<DbPool>>,
    Form(form): Form<ResetForm>,
) -> Response {
    if form.password.len() < 8 {
        return page(
            StatusCode::BAD_REQUEST,
            "Contraseña demasiado corta",
            r#"<p style="color:#17324D; line-height:1.6;">La contraseña debe tener al menos 8 caracteres.</p>
            <p style="text-align:center; margin-top:1.25rem;"><a href="/app/recuperar" style="color:#20A564; font-weight:600; text-decoration:none;">Solicitar un nuevo enlace</a></p>"#,
        );
    }

    if form.password != form.confirm {
        return page(
            StatusCode::BAD_REQUEST,
            "Las contraseñas no coinciden",
            r#"<p style="color:#17324D; line-height:1.6;">Vuelve a intentarlo escribiendo la misma contraseña en ambos campos.</p>
            <p style="text-align:center; margin-top:1.25rem;"><a href="/app/recuperar" style="color:#20A564; font-weight:600; text-decoration:none;">Solicitar un nuevo enlace</a></p>"#,
        );
    }

    let Some(pool) = pool else {
        return service_unavailable("La base de datos no está configurada.");
    };

    let found = match find_token(&pool, &form.token).await {
        Ok(found) => found,
        Err(error) => {
            error!("Error validando token al guardar contraseña: {error}");
            return service_unavailable("No se pudo validar el enlace. Intenta nuevamente.");
        }
    };

    let Some((user_id, email)) = found else {
        return invalid_token();
    };

    let hash = match hash_password(&form.password) {
        Ok(hash) => hash,
        Err(error) => {
            error!("Error hasheando la nueva contraseña: {error}");
            return service_unavailable("No se pudo guardar la contraseña. Intenta nuevamente.");
        }
    };

    if let Err(error) =
        sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
            .bind(&hash)
            .bind(user_id)
            .execute(&pool)
            .await
    {
        error!("Error actualizando contraseña: {error}");
        return service_unavailable("No se pudo guardar la contraseña. Intenta nuevamente.");
    }

    if let Err(error) = sqlx::query(
        "UPDATE password_reset_tokens SET used_at = NOW()
         WHERE user_id = $1 AND used_at IS NULL",
    )
    .bind(user_id)
    .execute(&pool)
    .await
    {
        warn!("No se pudieron invalidar los tokens de {email}: {error}");
    }

    if let Err(error) = sqlx::query("DELETE FROM sessions WHERE user_id = $1")
        .bind(user_id)
        .execute(&pool)
        .await
    {
        warn!("No se pudieron cerrar las sesiones de {email}: {error}");
    }

    info!("Contraseña restablecida para {email}");

    Redirect::to("/app/login?reset=ok").into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_unique_and_hashed() {
        let first = new_token();
        let second = new_token();

        assert_eq!(first.len(), 64);
        assert_ne!(first, second);
        assert_eq!(hash_token(&first).len(), 64);
        assert_ne!(hash_token(&first), first);
        assert_eq!(hash_token(&first), hash_token(&first));
    }

    #[test]
    fn default_whitelist_contains_team() {
        let saved = std::env::var("TEAM_EMAILS").ok();
        std::env::remove_var("TEAM_EMAILS");

        assert!(is_team_email("ozabala@reniusrl.com"));
        assert!(is_team_email("  MLOPES@ReniuSRL.com "));
        assert!(!is_team_email("cliente@gmail.com"));

        if let Some(value) = saved {
            std::env::set_var("TEAM_EMAILS", value);
        }
    }
}
