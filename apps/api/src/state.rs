// AppState shared across handlers

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub base_url: String,
    pub storage_path: String,
}

