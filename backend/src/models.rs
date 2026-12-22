use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct UserPublic {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub role: String,
    pub assigned_seat_id: Option<i64>,
    pub assigned_seat_label: Option<String>,
    pub assigned_table_id: Option<i64>,
    pub assigned_table_name: Option<String>,
    pub assigned_room_id: Option<i64>,
    pub assigned_room_name: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserRow {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub assigned_seat_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Room {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RoomSummary {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub table_count: i64,
    pub seat_count: i64,
    pub task_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct TableRecord {
    pub id: i64,
    pub room_id: i64,
    pub name: String,
    pub capacity: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Seat {
    pub id: i64,
    pub table_id: i64,
    pub label: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TableWithSeats {
    pub id: i64,
    pub room_id: i64,
    pub name: String,
    pub capacity: i64,
    pub created_at: String,
    pub seats: Vec<Seat>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RoomDetail {
    pub room: Room,
    pub tables: Vec<TableWithSeats>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Subtask {
    pub id: i64,
    pub task_id: i64,
    pub title: String,
    pub is_completed: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskWithDetails {
    pub id: i64,
    pub room_id: i64,
    pub room_name: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub assignment_type: String,
    pub table_id: Option<i64>,
    pub table_name: Option<String>,
    pub seat_id: Option<i64>,
    pub seat_label: Option<String>,
    pub seat_table_id: Option<i64>,
    pub seat_table_name: Option<String>,
    pub created_by: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
    pub subtasks: Vec<Subtask>,
    pub subtask_total: i64,
    pub subtask_completed: i64,
    pub can_edit: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct TaskCounts {
    pub total: i64,
    pub todo: i64,
    pub in_progress: i64,
    pub done: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FloorPlanSeat {
    pub id: i64,
    pub table_id: i64,
    pub label: String,
    pub assigned_user: Option<String>,
    pub counts: TaskCounts,
    pub tasks: Vec<TaskWithDetails>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FloorPlanTable {
    pub id: i64,
    pub room_id: i64,
    pub name: String,
    pub capacity: i64,
    pub group_counts: TaskCounts,
    pub total_counts: TaskCounts,
    pub group_tasks: Vec<TaskWithDetails>,
    pub seats: Vec<FloorPlanSeat>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FloorPlanResponse {
    pub room: Room,
    pub room_counts: TaskCounts,
    pub tables: Vec<FloorPlanTable>,
}

// --- Request DTOs ---

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserPublic,
}

#[derive(Debug, Deserialize)]
pub struct CreateRoomRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRoomRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTableRequest {
    pub name: String,
    pub capacity: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSeatRequest {
    pub label: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub room_id: i64,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status: Option<String>,
    pub assignment_type: String,
    pub table_id: Option<i64>,
    pub seat_id: Option<i64>,
    #[serde(default)]
    pub subtasks: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub room_id: Option<i64>,
    pub assignment_type: Option<String>,
    pub table_id: Option<i64>,
    pub seat_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSubtaskRequest {
    pub title: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSubtaskRequest {
    pub is_completed: Option<bool>,
    pub title: Option<String>,
}
