// Bootstrap: siembra idempotente del usuario administrador inicial.
//
// La contraseña NUNCA se hardcodea en el repositorio. Se lee de la variable
// de entorno `ADMIN_PASSWORD`, que se configura en Dokploy (o en `.env` local).
//
// Si el usuario ya existe, NO se modifica su contraseña. Para cambiarla,
// hazlo desde la aplicación o con un script administrativo.

use anyhow::Context;
use sqlx::PgPool;
use tracing::{info, warn};
use uuid::Uuid;

use reniu_authentication::hash_password;

/// Crea el usuario administrador si no existe y le asigna el rol `Admin`.
///
/// Variables de entorno:
/// - `ADMIN_EMAIL`        (obligatoria para sembrar)
/// - `ADMIN_PASSWORD`     (obligatoria para sembrar; mínimo 8 caracteres)
/// - `ADMIN_DISPLAY_NAME` (opcional; por defecto "Administrador RENIU")
pub async fn seed_admin(pool: &PgPool) -> anyhow::Result<()> {
    let email = match std::env::var("ADMIN_EMAIL") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_lowercase(),
        _ => {
            info!("ADMIN_EMAIL no configurado; se omite el seed del administrador");
            return Ok(());
        }
    };

    let password = match std::env::var("ADMIN_PASSWORD") {
        Ok(v) if !v.is_empty() => v,
        _ => {
            warn!("ADMIN_EMAIL configurado pero ADMIN_PASSWORD vacío; se omite el seed");
            return Ok(());
        }
    };

    if password.len() < 8 {
        anyhow::bail!("ADMIN_PASSWORD debe tener al menos 8 caracteres");
    }

    let existing: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(pool)
        .await
        .context("No se pudo consultar el usuario administrador")?;

    let user_id = match existing {
        Some(id) => {
            info!("El usuario administrador ya existe: {email}");
            id
        }
        None => {
            let display_name = std::env::var("ADMIN_DISPLAY_NAME")
                .unwrap_or_else(|_| "Administrador RENIU".to_string());

            let hash = hash_password(&password)
                .map_err(|e| anyhow::anyhow!("No se pudo hashear la contraseña: {e}"))?;

            let id = Uuid::new_v4();

            sqlx::query(
                "INSERT INTO users (id, email, display_name, password_hash)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(id)
            .bind(&email)
            .bind(&display_name)
            .bind(&hash)
            .execute(pool)
            .await
            .context("No se pudo crear el usuario administrador")?;

            info!("Usuario administrador creado: {email}");
            id
        }
    };

    let role_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM roles WHERE name = 'Admin'")
        .fetch_optional(pool)
        .await
        .context("No se pudo consultar el rol Admin")?;

    let role_id = role_id.context("El rol 'Admin' no existe; revisa las migraciones")?;

    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id)
         VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(role_id)
    .execute(pool)
    .await
    .context("No se pudo asignar el rol Admin")?;

    info!("Rol Admin asegurado para {email}");
    Ok(())
}
