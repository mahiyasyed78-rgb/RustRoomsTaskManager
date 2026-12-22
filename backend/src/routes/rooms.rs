use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    auth::{require_admin, AuthUser},
    error::{AppError, AppResult},
    models::{
        CreateRoomRequest, CreateSeatRequest, CreateTableRequest, FloorPlanResponse, FloorPlanSeat,
        FloorPlanTable, Room, RoomDetail, RoomSummary, Seat, TableRecord, TableWithSeats,
        TaskCounts, TaskWithDetails, UpdateRoomRequest,
    },
    routes::tasks::fetch_tasks_with_details,
    AppState,
};

fn add_task_to_counts(counts: &mut TaskCounts, status: &str) {
    counts.total += 1;
    match status {
        "todo" => counts.todo += 1,
        "in_progress" => counts.in_progress += 1,
        "done" => counts.done += 1,
        _ => {}
    }
}

pub async fn list_rooms(
    State(state): State<AppState>,
    AuthUser(_user): AuthUser,
) -> AppResult<Json<Vec<RoomSummary>>> {
    let rooms = sqlx::query_as::<_, Room>(
        "SELECT id, name, description, created_at FROM rooms ORDER BY id ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut summaries = Vec::with_capacity(rooms.len());
    for room in rooms {
        let table_count: i64 =
            sqlx::query_scalar(r#"SELECT COUNT(*) FROM "tables" WHERE room_id = ?"#)
                .bind(room.id)
                .fetch_one(&state.pool)
                .await?;
        let seat_count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM seats s
            JOIN "tables" t ON t.id = s.table_id
            WHERE t.room_id = ?
            "#,
        )
        .bind(room.id)
        .fetch_one(&state.pool)
        .await?;
        let task_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE room_id = ?")
            .bind(room.id)
            .fetch_one(&state.pool)
            .await?;

        summaries.push(RoomSummary {
            id: room.id,
            name: room.name,
            description: room.description,
            table_count,
            seat_count,
            task_count,
            created_at: room.created_at,
        });
    }

    Ok(Json(summaries))
}

pub async fn create_room(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<CreateRoomRequest>,
) -> AppResult<(StatusCode, Json<Room>)> {
    require_admin(&user)?;

    let name = payload.name.trim();
    if name.len() < 2 || name.len() > 100 {
        return Err(AppError::BadRequest(
            "Room name must be between 2 and 100 characters.".to_string(),
        ));
    }

    let description = payload.description.trim();
    let room = sqlx::query_as::<_, Room>(
        "INSERT INTO rooms (name, description) VALUES (?, ?) RETURNING id, name, description, created_at",
    )
    .bind(name)
    .bind(description)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(room)))
}

pub async fn get_room(
    State(state): State<AppState>,
    AuthUser(_user): AuthUser,
    Path(room_id): Path<i64>,
) -> AppResult<Json<RoomDetail>> {
    if room_id <= 0 {
        return Err(AppError::BadRequest("Invalid room ID.".to_string()));
    }

    let room = sqlx::query_as::<_, Room>(
        "SELECT id, name, description, created_at FROM rooms WHERE id = ?",
    )
    .bind(room_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Room not found.".to_string()))?;

    let tables = sqlx::query_as::<_, TableRecord>(
        r#"SELECT id, room_id, name, capacity, created_at FROM "tables" WHERE room_id = ? ORDER BY id ASC"#,
    )
    .bind(room_id)
    .fetch_all(&state.pool)
    .await?;

    let mut tables_with_seats = Vec::with_capacity(tables.len());
    for table in tables {
        let seats = sqlx::query_as::<_, Seat>(
            "SELECT id, table_id, label, created_at FROM seats WHERE table_id = ? ORDER BY id ASC",
        )
        .bind(table.id)
        .fetch_all(&state.pool)
        .await?;

        tables_with_seats.push(TableWithSeats {
            id: table.id,
            room_id: table.room_id,
            name: table.name,
            capacity: table.capacity,
            created_at: table.created_at,
            seats,
        });
    }

    Ok(Json(RoomDetail {
        room,
        tables: tables_with_seats,
    }))
}

pub async fn update_room(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(room_id): Path<i64>,
    Json(payload): Json<UpdateRoomRequest>,
) -> AppResult<Json<Room>> {
    require_admin(&user)?;

    if room_id <= 0 {
        return Err(AppError::BadRequest("Invalid room ID.".to_string()));
    }

    let existing = sqlx::query_as::<_, Room>(
        "SELECT id, name, description, created_at FROM rooms WHERE id = ?",
    )
    .bind(room_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Room not found.".to_string()))?;

    let next_name = match payload.name {
        Some(n) => {
            let trimmed = n.trim().to_string();
            if trimmed.len() < 2 || trimmed.len() > 100 {
                return Err(AppError::BadRequest(
                    "Room name must be between 2 and 100 characters.".to_string(),
                ));
            }
            trimmed
        }
        None => existing.name,
    };

    let next_description = payload
        .description
        .map(|d| d.trim().to_string())
        .unwrap_or(existing.description);

    let updated = sqlx::query_as::<_, Room>(
        "UPDATE rooms SET name = ?, description = ? WHERE id = ? RETURNING id, name, description, created_at",
    )
    .bind(next_name)
    .bind(next_description)
    .bind(room_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

pub async fn delete_room(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(room_id): Path<i64>,
) -> AppResult<StatusCode> {
    require_admin(&user)?;

    if room_id <= 0 {
        return Err(AppError::BadRequest("Invalid room ID.".to_string()));
    }

    let result = sqlx::query("DELETE FROM rooms WHERE id = ?")
        .bind(room_id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Room not found.".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_table(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(room_id): Path<i64>,
    Json(payload): Json<CreateTableRequest>,
) -> AppResult<(StatusCode, Json<TableRecord>)> {
    require_admin(&user)?;

    if room_id <= 0 {
        return Err(AppError::BadRequest("Invalid room ID.".to_string()));
    }

    let name = payload.name.trim();
    if name.len() < 2 || name.len() > 80 {
        return Err(AppError::BadRequest(
            "Table name must be between 2 and 80 characters.".to_string(),
        ));
    }

    let capacity = payload.capacity.unwrap_or(2);
    if !(2..=50).contains(&capacity) {
        return Err(AppError::BadRequest(
            "Table capacity must be between 2 and 50 seats.".to_string(),
        ));
    }

    let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM rooms WHERE id = ?")
        .bind(room_id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Room not found.".to_string()));
    }

    let table = sqlx::query_as::<_, TableRecord>(
        r#"INSERT INTO "tables" (room_id, name, capacity) VALUES (?, ?, ?) RETURNING id, room_id, name, capacity, created_at"#,
    )
    .bind(room_id)
    .bind(name)
    .bind(capacity)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(table)))
}

pub async fn create_seat(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(table_id): Path<i64>,
    Json(payload): Json<CreateSeatRequest>,
) -> AppResult<(StatusCode, Json<Seat>)> {
    require_admin(&user)?;

    if table_id <= 0 {
        return Err(AppError::BadRequest("Invalid table ID.".to_string()));
    }

    let label = payload.label.trim();
    if label.is_empty() || label.len() > 40 {
        return Err(AppError::BadRequest(
            "Seat label must be between 1 and 40 characters.".to_string(),
        ));
    }

    let exists: Option<(i64,)> = sqlx::query_as(r#"SELECT id FROM "tables" WHERE id = ?"#)
        .bind(table_id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Table not found.".to_string()));
    }

    let seat = sqlx::query_as::<_, Seat>(
        "INSERT INTO seats (table_id, label) VALUES (?, ?) RETURNING id, table_id, label, created_at",
    )
    .bind(table_id)
    .bind(label)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(seat)))
}

/// Returns live floor-plan state queried directly from the same `tasks` & `subtasks`
/// tables used by the Kanban board.
pub async fn get_floor_plan(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(room_id): Path<i64>,
) -> AppResult<Json<FloorPlanResponse>> {
    if room_id <= 0 {
        return Err(AppError::BadRequest("Invalid room ID.".to_string()));
    }

    let room = sqlx::query_as::<_, Room>(
        "SELECT id, name, description, created_at FROM rooms WHERE id = ?",
    )
    .bind(room_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Room not found.".to_string()))?;

    let tables = sqlx::query_as::<_, TableRecord>(
        r#"SELECT id, room_id, name, capacity, created_at FROM "tables" WHERE room_id = ? ORDER BY id ASC"#,
    )
    .bind(room_id)
    .fetch_all(&state.pool)
    .await?;

    let all_room_tasks = fetch_tasks_with_details(&state.pool, &user, Some(room_id)).await?;

    let mut room_counts = TaskCounts::default();
    for task in &all_room_tasks {
        add_task_to_counts(&mut room_counts, &task.status);
    }

    let mut floor_tables = Vec::with_capacity(tables.len());
    for table in tables {
        let group_tasks: Vec<TaskWithDetails> = all_room_tasks
            .iter()
            .filter(|t| t.assignment_type == "group" && t.table_id == Some(table.id))
            .cloned()
            .collect();

        let mut group_counts = TaskCounts::default();
        let mut total_counts = TaskCounts::default();
        for task in &group_tasks {
            add_task_to_counts(&mut group_counts, &task.status);
            add_task_to_counts(&mut total_counts, &task.status);
        }

        let seats = sqlx::query_as::<_, Seat>(
            "SELECT id, table_id, label, created_at FROM seats WHERE table_id = ? ORDER BY id ASC",
        )
        .bind(table.id)
        .fetch_all(&state.pool)
        .await?;

        let mut floor_seats = Vec::with_capacity(seats.len());
        for seat in seats {
            let assigned_user: Option<String> = sqlx::query_scalar(
                "SELECT display_name FROM users WHERE assigned_seat_id = ? LIMIT 1",
            )
            .bind(seat.id)
            .fetch_optional(&state.pool)
            .await?;

            let seat_tasks: Vec<TaskWithDetails> = all_room_tasks
                .iter()
                .filter(|t| t.assignment_type == "individual" && t.seat_id == Some(seat.id))
                .cloned()
                .collect();

            let mut seat_counts = TaskCounts::default();
            for task in &seat_tasks {
                add_task_to_counts(&mut seat_counts, &task.status);
                add_task_to_counts(&mut total_counts, &task.status);
            }

            floor_seats.push(FloorPlanSeat {
                id: seat.id,
                table_id: seat.table_id,
                label: seat.label,
                assigned_user,
                counts: seat_counts,
                tasks: seat_tasks,
            });
        }

        floor_tables.push(FloorPlanTable {
            id: table.id,
            room_id: table.room_id,
            name: table.name,
            capacity: table.capacity,
            group_counts,
            total_counts,
            group_tasks,
            seats: floor_seats,
        });
    }

    Ok(Json(FloorPlanResponse {
        room,
        room_counts,
        tables: floor_tables,
    }))
}
