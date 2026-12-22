use axum::{extract::State, Json};

use crate::{
    auth::{create_session_token, load_user_public, require_admin, verify_password, AuthUser},
    error::{AppError, AppResult},
    models::{LoginRequest, LoginResponse, UserPublic, UserRow},
    AppState,
};

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    let username = payload.username.trim();
    if username.is_empty() || payload.password.is_empty() {
        return Err(AppError::BadRequest(
            "Username and password are required.".to_string(),
        ));
    }

    let user_row = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, username, display_name, email, password_hash, role, assigned_seat_id
        FROM users
        WHERE username = ? OR email = ?
        "#,
    )
    .bind(username)
    .bind(username)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Invalid username or password.".to_string()))?;

    if !verify_password(&payload.password, &user_row.password_hash) {
        return Err(AppError::Unauthorized(
            "Invalid username or password.".to_string(),
        ));
    }

    let token = create_session_token(
        user_row.id,
        &state.config.token_secret,
        state.config.session_ttl_hours,
    )?;
    let user = load_user_public(&state.pool, user_row.id).await?;

    Ok(Json(LoginResponse { token, user }))
}

pub async fn me(AuthUser(user): AuthUser) -> AppResult<Json<UserPublic>> {
    Ok(Json(user))
}

pub async fn list_users(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> AppResult<Json<Vec<UserPublic>>> {
    require_admin(&user)?;

    let users = sqlx::query_as::<_, UserPublic>(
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
        ORDER BY u.id ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(users))
}
