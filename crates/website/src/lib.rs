// RENIU Solar Platform — Website crate
// Gestión de contenido institucional, servicios, proyectos públicos y solicitudes de contacto

use reniu_core::Result;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CompanySetting {
    pub id: Uuid,
    pub key: String,
    pub value: Option<String>,
    pub description: Option<String>,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ServiceItem {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ContactSubmission {
    pub id: Uuid,
    pub full_name: String,
    pub phone: String,
    pub email: Option<String>,
    pub project_type: Option<String>,
    pub message: String,
    pub privacy_accepted: bool,
    pub is_read: bool,
    pub created_at: OffsetDateTime,
}

pub async fn upsert_setting(pool: &PgPool, key: &str, value: &str, updated_by: Uuid) -> Result<()> {
    sqlx::query(
        "INSERT INTO company_settings (id, key, value, updated_by, updated_at)
         VALUES ($1, $2, $3, $4, NOW())
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_by = EXCLUDED.updated_by, updated_at = NOW()"
    )
    .bind(Uuid::new_v4())
    .bind(key)
    .bind(value)
    .bind(updated_by)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_contact_requests(pool: &PgPool) -> Result<Vec<ContactSubmission>> {
    let rows = sqlx::query_as::<_, ContactSubmission>(
        "SELECT id, full_name, phone, email, project_type, message, privacy_accepted, is_read, created_at
         FROM contact_requests ORDER BY created_at DESC LIMIT 200"
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
