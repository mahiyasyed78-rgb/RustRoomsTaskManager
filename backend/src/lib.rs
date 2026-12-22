pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod models;
pub mod routes;

use axum::{
    http::{header, HeaderValue, Method},
    routing::{get, patch, post},
    Json, Router,
};
use serde_json::json;
use sqlx::SqlitePool;
use tower_http::cors::CorsLayer;

use config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: AppConfig,
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "service": "RustRoomsTaskManager Backend (Axum + SQLx + SQLite)"
    }))
}

pub fn build_app(state: AppState) -> Router {
    let origin = state.config.frontend_origin.clone();
    let cors = if origin == "*" {
        CorsLayer::permissive()
    } else {
        let mut allowed = Vec::new();
        if let Ok(parsed) = origin.parse::<HeaderValue>() {
            allowed.push(parsed);
        }
        if let Ok(local) = "http://127.0.0.1:5173".parse::<HeaderValue>() {
            allowed.push(local);
        }
        CorsLayer::new()
            .allow_origin(allowed)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PATCH,
                Method::PUT,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
    };

    Router::new()
        .route("/api/health", get(health))
        // Auth & Users
        .route("/api/auth/login", post(routes::auth::login))
        .route("/api/me", get(routes::auth::me))
        .route("/api/users", get(routes::auth::list_users))
        // Rooms, Tables, Seats & Floor Plan
        .route(
            "/api/rooms",
            get(routes::rooms::list_rooms).post(routes::rooms::create_room),
        )
        .route(
            "/api/rooms/:id",
            get(routes::rooms::get_room)
                .patch(routes::rooms::update_room)
                .put(routes::rooms::update_room)
                .delete(routes::rooms::delete_room),
        )
        .route("/api/rooms/:id/tables", post(routes::rooms::create_table))
        .route(
            "/api/rooms/:id/floor-plan",
            get(routes::rooms::get_floor_plan),
        )
        .route("/api/tables/:id/seats", post(routes::rooms::create_seat))
        // Tasks & Subtasks
        .route(
            "/api/tasks",
            get(routes::tasks::list_tasks).post(routes::tasks::create_task),
        )
        .route(
            "/api/tasks/:id",
            get(routes::tasks::get_task)
                .patch(routes::tasks::update_task)
                .put(routes::tasks::update_task)
                .delete(routes::tasks::delete_task),
        )
        .route(
            "/api/tasks/:id/status",
            patch(routes::tasks::update_task_status),
        )
        .route(
            "/api/tasks/:id/subtasks",
            post(routes::tasks::create_subtask),
        )
        .route("/api/subtasks/:id", patch(routes::tasks::update_subtask))
        .route("/api/me/tasks", get(routes::tasks::list_my_tasks))
        .layer(cors)
        .with_state(state)
}
