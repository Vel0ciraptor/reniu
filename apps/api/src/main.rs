// RENIU Solar Platform — Axum API Backend
// Punto de entrada del servidor HTTP (API-only).
//
// La lógica del router vive en `lib.rs` para que `reniu-web` también pueda
// montarlo y servir todo desde un solo contenedor.

use anyhow::Context;
use std::net::SocketAddr;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "reniu_api=debug,tower_http=debug,axum=trace".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting RENIU Solar Platform API...");

    let database_url = std::env::var("DATABASE_URL")
        .context("DATABASE_URL environment variable required")?;

    let pool = reniu_database::create_pool(&database_url).await?;
    reniu_database::run_migrations(&pool).await?;

    // Crea el administrador inicial solo si ADMIN_EMAIL/ADMIN_PASSWORD están definidos.
    reniu_api::bootstrap::seed_admin(&pool).await?;

    let state = reniu_api::AppState {
        db: pool,
        base_url: std::env::var("BASE_URL")
            .unwrap_or_else(|_| "https://www.reniusrl.com".to_string()),
        storage_path: std::env::var("STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string()),
    };

    let app = reniu_api::build_router(state);

    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("API server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
