// Bootstrap: siembra idempotente del administrador y cuentas del equipo RENIU.
//
// Las contraseñas NUNCA se hardcodean en el repositorio. Se leen de variables
// de entorno en Dokploy (o en `.env` local).

use anyhow::Context;
use sqlx::PgPool;
use tracing::{info, warn};
use uuid::Uuid;

use reniu_authentication::hash_password;

struct TeamSeedSpec {
    email: &'static str,
    display_name: &'static str,
    role_name: &'static str,
    specific_pw_env: &'static str,
    group_pw_env: &'static str,
}

const TEAM_ACCOUNTS: &[TeamSeedSpec] = &[
    TeamSeedSpec {
        email: "ozabala@reniusrl.com",
        display_name: "Oscar Zabala",
        role_name: "Admin",
        specific_pw_env: "OSCAR_PASSWORD",
        group_pw_env: "TEAM_ADMIN_PASSWORD",
    },
    TeamSeedSpec {
        email: "msandi@reniusrl.com",
        display_name: "Mario Sandi",
        role_name: "Admin",
        specific_pw_env: "MARIO_PASSWORD",
        group_pw_env: "TEAM_ADMIN_PASSWORD",
    },
    TeamSeedSpec {
        email: "rrueda@reniusrl.com",
        display_name: "Rodrigo Rueda",
        role_name: "Admin",
        specific_pw_env: "RODRIGO_PASSWORD",
        group_pw_env: "TEAM_ADMIN_PASSWORD",
    },
    TeamSeedSpec {
        email: "mlopes@reniusrl.com",
        display_name: "Marcos Lopes",
        role_name: "Vendedor",
        specific_pw_env: "MARCOS_PASSWORD",
        group_pw_env: "TEAM_SALES_PASSWORD",
    },
];

/// Siembra el administrador configurado en `ADMIN_EMAIL`/`ADMIN_PASSWORD` y las
/// cuentas del equipo RENIU (Oscar, Mario, Rodrigo como Admin; Marcos como Vendedor/Cotizador).
pub async fn seed_admin(pool: &PgPool) -> anyhow::Result<()> {
    if let (Ok(email), Ok(password)) = (
        std::env::var("ADMIN_EMAIL"),
        std::env::var("ADMIN_PASSWORD"),
    ) {
        let email = email.trim().to_lowercase();
        if !email.is_empty() && !password.is_empty() {
            let display_name = std::env::var("ADMIN_DISPLAY_NAME")
                .unwrap_or_else(|_| "Administrador RENIU".to_string());
            ensure_user_with_role(pool, &email, &display_name, &password, "Admin").await?;
        }
    } else {
        info!("ADMIN_EMAIL/ADMIN_PASSWORD no configurado; revisando cuentas del equipo");
    }

    let admin_email_env = std::env::var("ADMIN_EMAIL")
        .ok()
        .map(|s| s.trim().to_lowercase());
    let admin_pw_env = std::env::var("ADMIN_PASSWORD").ok();
    let shared_pw_env = std::env::var("TEAM_INITIAL_PASSWORD").ok();

    for spec in TEAM_ACCOUNTS {
        let password = std::env::var(spec.specific_pw_env)
            .ok()
            .filter(|p| !p.is_empty())
            .or_else(|| std::env::var(spec.group_pw_env).ok().filter(|p| !p.is_empty()))
            .or_else(|| {
                if spec.role_name == "Admin" && admin_email_env.as_deref() == Some(spec.email) {
                    admin_pw_env.clone().filter(|p| !p.is_empty())
                } else {
                    None
                }
            })
            .or_else(|| shared_pw_env.clone().filter(|p| !p.is_empty()));

        let Some(pw) = password else {
            info!(
                "Sin variable {} / TEAM_INITIAL_PASSWORD para {}; se omite seed automático",
                spec.specific_pw_env, spec.email
            );
            continue;
        };

        ensure_user_with_role(pool, spec.email, spec.display_name, &pw, spec.role_name).await?;
    }

    Ok(())
}

async fn ensure_user_with_role(
    pool: &PgPool,
    email: &str,
    display_name: &str,
    password: &str,
    role_name: &str,
) -> anyhow::Result<()> {
    if password.len() < 8 {
        warn!("Contraseña menor a 8 caracteres para {email}; se omite seed");
        return Ok(());
    }

    let existing: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
        .context("No se pudo consultar usuario")?;

    let user_id = match existing {
        Some(id) => {
            info!("Cuenta ya existente: {email}");
            id
        }
        None => {
            let hash = hash_password(password)
                .map_err(|e| anyhow::anyhow!("No se pudo hashear la contraseña: {e}"))?;

            let id = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO users (id, email, display_name, password_hash)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(id)
            .bind(email)
            .bind(display_name)
            .bind(&hash)
            .execute(pool)
            .await
            .context("No se pudo crear usuario")?;

            info!("Usuario creado: {email} ({role_name})");
            id
        }
    };

    let role_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM roles WHERE name = $1")
        .bind(role_name)
        .fetch_optional(pool)
        .await
        .context("No se pudo consultar rol")?;

    let role_id = role_id.with_context(|| format!("El rol '{role_name}' no existe"))?;

    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id)
         VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(role_id)
    .execute(pool)
    .await
    .context("No se pudo asignar rol al usuario")?;

    Ok(())
}
