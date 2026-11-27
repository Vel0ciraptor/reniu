// RENIU Solar Platform — Audit crate
// Registro inmutable de auditoría de acciones críticas

use reniu_core::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub old_data: Option<Value>,
    pub new_data: Option<Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub user_id: Option<Uuid>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub old_data: Option<Value>,
    pub new_data: Option<Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Registrar un evento en audit_logs
pub async fn record_audit(pool: &PgPool, entry: AuditEntry) -> Result<AuditLog> {
    let log = sqlx::query_as::<_, AuditLog>(
        "INSERT INTO audit_logs (
            id, user_id, action, entity_type, entity_id, old_data, new_data, ip_address, user_agent
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(entry.user_id)
    .bind(&entry.action)
    .bind(&entry.entity_type)
    .bind(entry.entity_id)
    .bind(&entry.old_data)
    .bind(&entry.new_data)
    .bind(&entry.ip_address)
    .bind(&entry.user_agent)
    .fetch_one(pool)
    .await?;

    Ok(log)
}

/// Listar los últimos eventos de auditoría con paginación
pub async fn list_audit_logs(
    pool: &PgPool,
    entity_type: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<AuditLog>> {
    let logs = if let Some(et) = entity_type {
        sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs WHERE entity_type = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3"
        )
        .bind(et)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs ORDER BY created_at DESC LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?
    };
    Ok(logs)
}
