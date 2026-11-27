// RENIU Solar Platform — Database crate
// Pool de conexiones SQLx y helpers de migración

use anyhow::Context;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing::info;

/// Crear pool de PostgreSQL desde DATABASE_URL
pub async fn create_pool(database_url: &str) -> anyhow::Result<PgPool> {
    info!("Connecting to PostgreSQL...");
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .min_connections(2)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(database_url)
        .await
        .context("Failed to connect to PostgreSQL")?;

    info!("PostgreSQL connection established");
    Ok(pool)
}

/// Ejecutar migraciones SQLx
pub async fn run_migrations(pool: &PgPool) -> anyhow::Result<()> {
    info!("Running database migrations...");
    sqlx::migrate!("../../migrations")
        .run(pool)
        .await
        .context("Failed to run migrations")?;
    info!("Migrations completed");
    Ok(())
}

pub use sqlx::PgPool as DbPool;

