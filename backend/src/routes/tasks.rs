use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::{
    auth::{can_user_modify_task, require_admin, AuthUser},
    error::{AppError, AppResult},
    models::{
        CreateSubtaskRequest, CreateTaskRequest, Subtask, TaskWithDetails, UpdateSubtaskRequest,
        UpdateTaskRequest, UpdateTaskStatusRequest, UserPublic,
    },
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct TaskFilterQuery {
    pub room_id: Option<i64>,
}

#[derive(Debug, sqlx::FromRow)]
struct TaskRawRow {
    id: i64,
    room_id: i64,
    room_name: String,
    title: String,
    description: String,
    status: String,
    assignment_type: String,
    table_id: Option<i64>,
    table_name: Option<String>,
    seat_id: Option<i64>,
    seat_label: Option<String>,
    seat_table_id: Option<i64>,
    seat_table_name: Option<String>,
    created_by: Option<i64>,
    created_at: String,
    updated_at: String,
}

fn is_valid_status(status: &str) -> bool {
    matches!(status, "todo" | "in_progress" | "done")
}

async fn validate_assignment(
    pool: &SqlitePool,
    room_id: i64,
    assignment_type: &str,
    table_id: Option<i64>,
    seat_id: Option<i64>,
) -> AppResult<(Option<i64>, Option<i64>)> {
    let room_exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM rooms WHERE id = ?")
        .bind(room_id)
        .fetch_optional(pool)
        .await?;
    if room_exists.is_none() {
        return Err(AppError::NotFound("Selected room not found.".to_string()));
    }

    match assignment_type {
        "group" => {
            let tid = table_id.ok_or_else(|| {
                AppError::BadRequest("Group tasks require a table_id assignment.".to_string())
            })?;
            let table_room: Option<(i64,)> =
                sqlx::query_as(r#"SELECT room_id FROM "tables" WHERE id = ?"#)
                    .bind(tid)
                    .fetch_optional(pool)
                    .await?;
            match table_room {
                None => Err(AppError::NotFound("Selected table not found.".to_string())),
                Some((r_id,)) if r_id != room_id => Err(AppError::BadRequest(
                    "Selected table does not belong to the chosen room.".to_string(),
                )),
                Some(_) => Ok((Some(tid), None)),
            }
        }
        "individual" => {
            let sid = seat_id.ok_or_else(|| {
                AppError::BadRequest("Individual tasks require a seat_id assignment.".to_string())
            })?;
            let seat_room: Option<(i64,)> = sqlx::query_as(
                r#"
                SELECT t.room_id
                FROM seats s
                JOIN "tables" t ON t.id = s.table_id
                WHERE s.id = ?
                "#,
            )
            .bind(sid)
            .fetch_optional(pool)
            .await?;
            match seat_room {
                None => Err(AppError::NotFound("Selected seat not found.".to_string())),
                Some((r_id,)) if r_id != room_id => Err(AppError::BadRequest(
                    "Selected seat does not belong to the chosen room.".to_string(),
                )),
                Some(_) => Ok((None, Some(sid))),
            }
        }
        _ => Err(AppError::BadRequest(
            "assignment_type must be either 'group' or 'individual'.".to_string(),
        )),
    }
}

async fn hydrate_task_row(
    pool: &SqlitePool,
    user: &UserPublic,
    row: TaskRawRow,
) -> AppResult<TaskWithDetails> {
    let subtasks = sqlx::query_as::<_, Subtask>(
        "SELECT id, task_id, title, is_completed, created_at, updated_at FROM subtasks WHERE task_id = ? ORDER BY id ASC",
    )
    .bind(row.id)
    .fetch_all(pool)
    .await?;

    let subtask_total = subtasks.len() as i64;
    let subtask_completed = subtasks.iter().filter(|s| s.is_completed == 1).count() as i64;
    let can_edit = can_user_modify_task(user, &row.assignment_type, row.table_id, row.seat_id);

    Ok(TaskWithDetails {
        id: row.id,
        room_id: row.room_id,
        room_name: row.room_name,
        title: row.title,
        description: row.description,
        status: row.status,
        assignment_type: row.assignment_type,
        table_id: row.table_id,
        table_name: row.table_name,
        seat_id: row.seat_id,
        seat_label: row.seat_label,
        seat_table_id: row.seat_table_id,
        seat_table_name: row.seat_table_name,
        created_by: row.created_by,
        created_at: row.created_at,
        updated_at: row.updated_at,
        subtasks,
        subtask_total,
        subtask_completed,
        can_edit,
    })
}

pub async fn fetch_tasks_with_details(
    pool: &SqlitePool,
    user: &UserPublic,
    room_id: Option<i64>,
) -> AppResult<Vec<TaskWithDetails>> {
    let rows = if let Some(rid) = room_id {
        sqlx::query_as::<_, TaskRawRow>(
            r#"
            SELECT
                tk.id, tk.room_id, r.name AS room_name,
                tk.title, tk.description, tk.status, tk.assignment_type,
                tk.table_id, t.name AS table_name,
                tk.seat_id, s.label AS seat_label,
                st.id AS seat_table_id, st.name AS seat_table_name,
                tk.created_by, tk.created_at, tk.updated_at
            FROM tasks tk
            JOIN rooms r ON r.id = tk.room_id
            LEFT JOIN "tables" t ON t.id = tk.table_id
            LEFT JOIN seats s ON s.id = tk.seat_id
            LEFT JOIN "tables" st ON st.id = s.table_id
            WHERE tk.room_id = ?
            ORDER BY tk.id DESC
            "#,
        )
        .bind(rid)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, TaskRawRow>(
            r#"
            SELECT
                tk.id, tk.room_id, r.name AS room_name,
                tk.title, tk.description, tk.status, tk.assignment_type,
                tk.table_id, t.name AS table_name,
                tk.seat_id, s.label AS seat_label,
                st.id AS seat_table_id, st.name AS seat_table_name,
                tk.created_by, tk.created_at, tk.updated_at
            FROM tasks tk
            JOIN rooms r ON r.id = tk.room_id
            LEFT JOIN "tables" t ON t.id = tk.table_id
            LEFT JOIN seats s ON s.id = tk.seat_id
            LEFT JOIN "tables" st ON st.id = s.table_id
            ORDER BY tk.id DESC
            "#,
        )
        .fetch_all(pool)
        .await?
    };

    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        result.push(hydrate_task_row(pool, user, row).await?);
    }
    Ok(result)
}

pub async fn fetch_task_by_id(
    pool: &SqlitePool,
    user: &UserPublic,
    task_id: i64,
) -> AppResult<TaskWithDetails> {
    let row = sqlx::query_as::<_, TaskRawRow>(
        r#"
        SELECT
            tk.id, tk.room_id, r.name AS room_name,
            tk.title, tk.description, tk.status, tk.assignment_type,
            tk.table_id, t.name AS table_name,
            tk.seat_id, s.label AS seat_label,
            st.id AS seat_table_id, st.name AS seat_table_name,
            tk.created_by, tk.created_at, tk.updated_at
        FROM tasks tk
        JOIN rooms r ON r.id = tk.room_id
        LEFT JOIN "tables" t ON t.id = tk.table_id
        LEFT JOIN seats s ON s.id = tk.seat_id
        LEFT JOIN "tables" st ON st.id = s.table_id
        WHERE tk.id = ?
        "#,
    )
    .bind(task_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Task not found.".to_string()))?;

    hydrate_task_row(pool, user, row).await
}

/// Synchronizes parent task status based on subtask completion counts.
async fn sync_parent_task_from_subtasks(pool: &SqlitePool, task_id: i64) -> AppResult<()> {
    let (total, completed): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(CASE WHEN is_completed = 1 THEN 1 ELSE 0 END), 0) FROM subtasks WHERE task_id = ?",
    )
    .bind(task_id)
    .fetch_one(pool)
    .await?;

    if total == 0 {
        return Ok(());
    }

    let current_status: String = sqlx::query_scalar("SELECT status FROM tasks WHERE id = ?")
        .bind(task_id)
        .fetch_one(pool)
        .await?;

    let next_status = if completed == total {
        "done"
    } else if current_status == "done" {
        // When a completed subtask is reopened, reopen the parent task consistently
        if completed > 0 {
            "in_progress"
        } else {
            "todo"
        }
    } else if completed > 0 && current_status == "todo" {
        "in_progress"
    } else {
        current_status.as_str()
    };

    if next_status != current_status {
        sqlx::query("UPDATE tasks SET status = ?, updated_at = datetime('now') WHERE id = ?")
            .bind(next_status)
            .bind(task_id)
            .execute(pool)
            .await?;
    }

    Ok(())
}

// GET /api/tasks
pub async fn list_tasks(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Query(query): Query<TaskFilterQuery>,
) -> AppResult<Json<Vec<TaskWithDetails>>> {
    let tasks = fetch_tasks_with_details(&state.pool, &user, query.room_id).await?;
    Ok(Json(tasks))
}

// GET /api/me/tasks
pub async fn list_my_tasks(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> AppResult<Json<Vec<TaskWithDetails>>> {
    let all_tasks = fetch_tasks_with_details(&state.pool, &user, None).await?;
    let my_tasks = if user.role == "admin" {
        all_tasks
    } else {
        all_tasks.into_iter().filter(|t| t.can_edit).collect()
    };
    Ok(Json(my_tasks))
}

// GET /api/tasks/:id
pub async fn get_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(task_id): Path<i64>,
) -> AppResult<Json<TaskWithDetails>> {
    if task_id <= 0 {
        return Err(AppError::BadRequest("Invalid task ID.".to_string()));
    }
    let task = fetch_task_by_id(&state.pool, &user, task_id).await?;
    Ok(Json(task))
}

// POST /api/tasks (Admin only)
pub async fn create_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<CreateTaskRequest>,
) -> AppResult<(StatusCode, Json<TaskWithDetails>)> {
    require_admin(&user)?;

    let title = payload.title.trim();
    if title.len() < 2 || title.len() > 140 {
        return Err(AppError::BadRequest(
            "Task title must be between 2 and 140 characters.".to_string(),
        ));
    }

    let status = payload.status.as_deref().unwrap_or("todo");
    if !is_valid_status(status) {
        return Err(AppError::BadRequest(
            "Status must be 'todo', 'in_progress', or 'done'.".to_string(),
        ));
    }

    let (table_id, seat_id) = validate_assignment(
        &state.pool,
        payload.room_id,
        &payload.assignment_type,
        payload.table_id,
        payload.seat_id,
    )
    .await?;

    let cleaned_subtasks: Vec<String> = payload
        .subtasks
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    // Prevent creating a task already marked "done" with incomplete subtasks
    let initial_status = if !cleaned_subtasks.is_empty() && status == "done" {
        "todo"
    } else {
        status
    };

    let task_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO tasks (room_id, title, description, status, assignment_type, table_id, seat_id, created_by)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        RETURNING id
        "#,
    )
    .bind(payload.room_id)
    .bind(title)
    .bind(payload.description.trim())
    .bind(initial_status)
    .bind(&payload.assignment_type)
    .bind(table_id)
    .bind(seat_id)
    .bind(user.id)
    .fetch_one(&state.pool)
    .await?;

    for sub_title in cleaned_subtasks {
        sqlx::query("INSERT INTO subtasks (task_id, title, is_completed) VALUES (?, ?, 0)")
            .bind(task_id)
            .bind(sub_title)
            .execute(&state.pool)
            .await?;
    }

    let created = fetch_task_by_id(&state.pool, &user, task_id).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

// PATCH /api/tasks/:id (Admin full edit)
pub async fn update_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(task_id): Path<i64>,
    Json(payload): Json<UpdateTaskRequest>,
) -> AppResult<Json<TaskWithDetails>> {
    require_admin(&user)?;

    if task_id <= 0 {
        return Err(AppError::BadRequest("Invalid task ID.".to_string()));
    }

    let existing = fetch_task_by_id(&state.pool, &user, task_id).await?;

    let next_title = match payload.title {
        Some(t) => {
            let trimmed = t.trim().to_string();
            if trimmed.len() < 2 || trimmed.len() > 140 {
                return Err(AppError::BadRequest(
                    "Task title must be between 2 and 140 characters.".to_string(),
                ));
            }
            trimmed
        }
        None => existing.title.clone(),
    };

    let next_description = payload
        .description
        .map(|d| d.trim().to_string())
        .unwrap_or_else(|| existing.description.clone());

    let next_room_id = payload.room_id.unwrap_or(existing.room_id);
    let next_assignment_type = payload
        .assignment_type
        .unwrap_or_else(|| existing.assignment_type.clone());

    let raw_table_id = if payload.table_id.is_some() {
        payload.table_id
    } else if next_assignment_type == "group" {
        existing.table_id
    } else {
        None
    };

    let raw_seat_id = if payload.seat_id.is_some() {
        payload.seat_id
    } else if next_assignment_type == "individual" {
        existing.seat_id
    } else {
        None
    };

    let (next_table_id, next_seat_id) = validate_assignment(
        &state.pool,
        next_room_id,
        &next_assignment_type,
        raw_table_id,
        raw_seat_id,
    )
    .await?;

    let next_status = match payload.status {
        Some(s) => {
            if !is_valid_status(&s) {
                return Err(AppError::BadRequest(
                    "Status must be 'todo', 'in_progress', or 'done'.".to_string(),
                ));
            }
            if s == "done"
                && existing.subtask_total > 0
                && existing.subtask_completed < existing.subtask_total
            {
                return Err(AppError::BadRequest(
                    "Complete all subtasks before marking this task Done.".to_string(),
                ));
            }
            s
        }
        None => existing.status.clone(),
    };

    sqlx::query(
        r#"
        UPDATE tasks
        SET room_id = ?, title = ?, description = ?, status = ?, assignment_type = ?, table_id = ?, seat_id = ?, updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(next_room_id)
    .bind(next_title)
    .bind(next_description)
    .bind(next_status)
    .bind(next_assignment_type)
    .bind(next_table_id)
    .bind(next_seat_id)
    .bind(task_id)
    .execute(&state.pool)
    .await?;

    let updated = fetch_task_by_id(&state.pool, &user, task_id).await?;
    Ok(Json(updated))
}

// PATCH /api/tasks/:id/status (Admin OR authorized regular user)
pub async fn update_task_status(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(task_id): Path<i64>,
    Json(payload): Json<UpdateTaskStatusRequest>,
) -> AppResult<Json<TaskWithDetails>> {
    if task_id <= 0 {
        return Err(AppError::BadRequest("Invalid task ID.".to_string()));
    }

    let next_status = payload.status.trim();
    if !is_valid_status(next_status) {
        return Err(AppError::BadRequest(
            "Status must be 'todo', 'in_progress', or 'done'.".to_string(),
        ));
    }

    let task = fetch_task_by_id(&state.pool, &user, task_id).await?;
    if !can_user_modify_task(&user, &task.assignment_type, task.table_id, task.seat_id) {
        return Err(AppError::Forbidden(
            "You are not authorized to update this task.".to_string(),
        ));
    }

    // Enforce consistency when subtasks exist
    if next_status == "done"
        && task.subtask_total > 0
        && task.subtask_completed < task.subtask_total
    {
        return Err(AppError::BadRequest(
            "Cannot mark task Done while subtasks remain incomplete.".to_string(),
        ));
    }

    sqlx::query("UPDATE tasks SET status = ?, updated_at = datetime('now') WHERE id = ?")
        .bind(next_status)
        .bind(task_id)
        .execute(&state.pool)
        .await?;

    let updated = fetch_task_by_id(&state.pool, &user, task_id).await?;
    Ok(Json(updated))
}

// DELETE /api/tasks/:id (Admin only)
pub async fn delete_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(task_id): Path<i64>,
) -> AppResult<StatusCode> {
    require_admin(&user)?;

    if task_id <= 0 {
        return Err(AppError::BadRequest("Invalid task ID.".to_string()));
    }

    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(task_id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Task not found.".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}

// POST /api/tasks/:id/subtasks (Admin only)
pub async fn create_subtask(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(task_id): Path<i64>,
    Json(payload): Json<CreateSubtaskRequest>,
) -> AppResult<(StatusCode, Json<TaskWithDetails>)> {
    require_admin(&user)?;

    if task_id <= 0 {
        return Err(AppError::BadRequest("Invalid task ID.".to_string()));
    }

    let title = payload.title.trim();
    if title.is_empty() || title.len() > 140 {
        return Err(AppError::BadRequest(
            "Subtask title must be between 1 and 140 characters.".to_string(),
        ));
    }

    let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM tasks WHERE id = ?")
        .bind(task_id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Task not found.".to_string()));
    }

    sqlx::query("INSERT INTO subtasks (task_id, title, is_completed) VALUES (?, ?, 0)")
        .bind(task_id)
        .bind(title)
        .execute(&state.pool)
        .await?;

    // Re-sync parent status in case task was already Done before adding a new incomplete subtask
    sync_parent_task_from_subtasks(&state.pool, task_id).await?;

    let updated_task = fetch_task_by_id(&state.pool, &user, task_id).await?;
    Ok((StatusCode::CREATED, Json(updated_task)))
}

// PATCH /api/subtasks/:id (Admin OR authorized regular user)
pub async fn update_subtask(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(subtask_id): Path<i64>,
    Json(payload): Json<UpdateSubtaskRequest>,
) -> AppResult<Json<TaskWithDetails>> {
    if subtask_id <= 0 {
        return Err(AppError::BadRequest("Invalid subtask ID.".to_string()));
    }

    let subtask = sqlx::query_as::<_, Subtask>(
        "SELECT id, task_id, title, is_completed, created_at, updated_at FROM subtasks WHERE id = ?",
    )
    .bind(subtask_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Subtask not found.".to_string()))?;

    let parent_task = fetch_task_by_id(&state.pool, &user, subtask.task_id).await?;
    if !can_user_modify_task(
        &user,
        &parent_task.assignment_type,
        parent_task.table_id,
        parent_task.seat_id,
    ) {
        return Err(AppError::Forbidden(
            "You are not authorized to update subtasks on this task.".to_string(),
        ));
    }

    let next_completed = match payload.is_completed {
        Some(flag) => {
            if flag {
                1_i64
            } else {
                0_i64
            }
        }
        None => subtask.is_completed,
    };

    let next_title = match payload.title {
        Some(t) => {
            require_admin(&user)?;
            let trimmed = t.trim().to_string();
            if trimmed.is_empty() || trimmed.len() > 140 {
                return Err(AppError::BadRequest(
                    "Subtask title must be between 1 and 140 characters.".to_string(),
                ));
            }
            trimmed
        }
        None => subtask.title,
    };

    sqlx::query(
        "UPDATE subtasks SET title = ?, is_completed = ?, updated_at = datetime('now') WHERE id = ?",
    )
    .bind(next_title)
    .bind(next_completed)
    .bind(subtask_id)
    .execute(&state.pool)
    .await?;

    // Automatically update parent task Done/In Progress/To Do status
    sync_parent_task_from_subtasks(&state.pool, subtask.task_id).await?;

    let updated_task = fetch_task_by_id(&state.pool, &user, subtask.task_id).await?;
    Ok(Json(updated_task))
}
