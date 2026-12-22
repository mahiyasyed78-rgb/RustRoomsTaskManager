use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{async_trait, extract::FromRequestParts, http::request::Parts};
use chrono::Utc;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use sqlx::SqlitePool;

use crate::{error::AppError, models::UserPublic, AppState};

type HmacSha256 = Hmac<Sha256>;

pub fn hash_password(plain: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(plain.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hashing failed: {e}")))
}

pub fn verify_password(plain: &str, hash: &str) -> bool {
    let parsed = match PasswordHash::new(hash) {
        Ok(h) => h,
        Err(_) => return false,
    };
    Argon2::default()
        .verify_password(plain.as_bytes(), &parsed)
        .is_ok()
}

/// Issues a signed stateless bearer token: `<user_id>.<exp_unix>.<hex_hmac_sha256>`.
pub fn create_session_token(
    user_id: i64,
    secret: &str,
    ttl_hours: i64,
) -> Result<String, AppError> {
    let exp = Utc::now().timestamp() + (ttl_hours * 3600);
    let payload = format!("{user_id}.{exp}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("Token signing init failed: {e}")))?;
    mac.update(payload.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    Ok(format!("{payload}.{signature}"))
}

/// Verifies HMAC signature and expiration, returning the embedded user ID.
pub fn verify_session_token(token: &str, secret: &str) -> Result<i64, AppError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(AppError::Unauthorized(
            "Invalid authentication token format.".to_string(),
        ));
    }

    let user_id = parts[0]
        .parse::<i64>()
        .map_err(|_| AppError::Unauthorized("Invalid token user identifier.".to_string()))?;
    let exp = parts[1]
        .parse::<i64>()
        .map_err(|_| AppError::Unauthorized("Invalid token expiration.".to_string()))?;
    let sig_bytes = hex::decode(parts[2])
        .map_err(|_| AppError::Unauthorized("Invalid token signature encoding.".to_string()))?;

    let payload = format!("{user_id}.{exp}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("Token verify init failed: {e}")))?;
    mac.update(payload.as_bytes());
    mac.verify_slice(&sig_bytes).map_err(|_| {
        AppError::Unauthorized("Invalid authentication token signature.".to_string())
    })?;

    if Utc::now().timestamp() > exp {
        return Err(AppError::Unauthorized(
            "Session expired. Please sign in again.".to_string(),
        ));
    }

    Ok(user_id)
}

pub async fn load_user_public(pool: &SqlitePool, user_id: i64) -> Result<UserPublic, AppError> {
    let user = sqlx::query_as::<_, UserPublic>(
        r#"
        SELECT
            u.id,
            u.username,
            u.display_name,
            u.email,
            u.role,
            u.assigned_seat_id,
            s.label AS assigned_seat_label,
            t.id AS assigned_table_id,
            t.name AS assigned_table_name,
            r.id AS assigned_room_id,
            r.name AS assigned_room_name
        FROM users u
        LEFT JOIN seats s ON s.id = u.assigned_seat_id
        LEFT JOIN "tables" t ON t.id = s.table_id
        LEFT JOIN rooms r ON r.id = t.room_id
        WHERE u.id = ?
        "#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Account not found.".to_string()))?;

    Ok(user)
}

/// Authenticated user extracted from the `Authorization: Bearer <token>` header.
/// Always reloads current role and seat/table assignment from SQLite.
#[derive(Debug, Clone)]
pub struct AuthUser(pub UserPublic);

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header_value = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                AppError::Unauthorized("Authentication required. Please log in.".to_string())
            })?;

        let token = header_value
            .strip_prefix("Bearer ")
            .or_else(|| header_value.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                AppError::Unauthorized(
                    "Authorization header must use Bearer token format.".to_string(),
                )
            })?;

        let user_id = verify_session_token(token, &state.config.token_secret)?;
        let user = load_user_public(&state.pool, user_id).await?;
        Ok(AuthUser(user))
    }
}

pub fn require_admin(user: &UserPublic) -> Result<(), AppError> {
    if user.role != "admin" {
        return Err(AppError::Forbidden(
            "Admin permission is required for this action.".to_string(),
        ));
    }
    Ok(())
}

/// Returns true if the user can update status/subtasks on a task:
/// - Admins can manage all tasks.
/// - Regular users can only update tasks assigned to their own seat or their seat's table.
pub fn can_user_modify_task(
    user: &UserPublic,
    assignment_type: &str,
    task_table_id: Option<i64>,
    task_seat_id: Option<i64>,
) -> bool {
    if user.role == "admin" {
        return true;
    }

    match assignment_type {
        "individual" => user.assigned_seat_id.is_some() && user.assigned_seat_id == task_seat_id,
        "group" => user.assigned_table_id.is_some() && user.assigned_table_id == task_table_id,
        _ => false,
    }
}
