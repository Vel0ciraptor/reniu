// RENIU Solar Platform — Authentication crate
// Argon2 password hashing, session management, secure cookies

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;
use reniu_core::{Result, ReniuError};

pub mod middleware;
pub mod session;

// ─── Password hashing ────────────────────────────────────────────────────────

/// Hash a password using Argon2id
pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("Password hash error: {e}"))
        .map_err(ReniuError::Internal)?;
    Ok(hash.to_string())
}

/// Verify a password against its Argon2 hash
pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| anyhow::anyhow!("Invalid hash: {e}"))
        .map_err(ReniuError::Internal)?;
    Ok(Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
}

// ─── User model ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub password_hash: String,
    pub is_active: bool,
    pub employee_id: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub is_active: bool,
    pub employee_id: Option<Uuid>,
}

impl From<User> for UserPublic {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            email: u.email,
            display_name: u.display_name,
            is_active: u.is_active,
            employee_id: u.employee_id,
        }
    }
}

// ─── Login ────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Authenticate user: returns User if credentials are valid
pub async fn authenticate(pool: &PgPool, req: &LoginRequest) -> Result<User> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1 AND is_active = true"
    )
    .bind(&req.email)
    .fetch_optional(pool)
    .await?
    .ok_or(ReniuError::Unauthenticated)?;

    if !verify_password(&req.password, &user.password_hash)? {
        return Err(ReniuError::Unauthenticated);
    }

    Ok(user)
}

// ─── Session ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token: String,
    pub expires_at: OffsetDateTime,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: OffsetDateTime,
}

pub const SESSION_COOKIE_NAME: &str = "reniu_session";
pub const SESSION_DURATION_DAYS: i64 = 7;

/// Create a new session for a user
pub async fn create_session(pool: &PgPool, user_id: Uuid, ip: Option<String>, ua: Option<String>) -> Result<Session> {
    let token = Uuid::new_v4().to_string() + &Uuid::new_v4().to_string();
    let expires_at = OffsetDateTime::now_utc() + time::Duration::days(SESSION_DURATION_DAYS);

    let session = sqlx::query_as::<_, Session>(
        "INSERT INTO sessions (id, user_id, token, expires_at, ip_address, user_agent)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(&token)
    .bind(expires_at)
    .bind(ip)
    .bind(ua)
    .fetch_one(pool)
    .await?;

    Ok(session)
}

/// Validate a session token and return the associated user
pub async fn validate_session(pool: &PgPool, token: &str) -> Result<User> {
    let session = sqlx::query_as::<_, Session>(
        "SELECT * FROM sessions WHERE token = $1 AND expires_at > NOW()"
    )
    .bind(token)
    .fetch_optional(pool)
    .await?
    .ok_or(ReniuError::Unauthenticated)?;

    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1 AND is_active = true"
    )
    .bind(session.user_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ReniuError::Unauthenticated)?;

    Ok(user)
}

/// Invalidate a session (logout)
pub async fn invalidate_session(pool: &PgPool, token: &str) -> Result<()> {
    sqlx::query("DELETE FROM sessions WHERE token = $1")
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_argon2_password() {
        let hash = hash_password("ReniuSolar2026!").unwrap();
        assert!(verify_password("ReniuSolar2026!", &hash).unwrap());
        assert!(!verify_password("WrongPass", &hash).unwrap());
    }
}

