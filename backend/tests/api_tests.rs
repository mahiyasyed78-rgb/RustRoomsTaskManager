use axum::{
    body::Body,
    http::{header, Request, StatusCode},
};
use http_body_util::BodyExt;
use rust_rooms_task_manager::{
    build_app,
    config::AppConfig,
    db::{init_db, seed_db},
    AppState,
};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn setup_test_app() -> axum::Router {
    let config = AppConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_url: "sqlite::memory:".to_string(),
        frontend_origin: "*".to_string(),
        token_secret: "isolated-test-secret-key".to_string(),
        session_ttl_hours: 1,
        run_seed: true,
    };

    let pool = init_db(&config.database_url)
        .await
        .expect("test db init failed");
    seed_db(&pool).await.expect("test db seed failed");

    build_app(AppState { pool, config })
}

async fn send_json(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }

    let req_body = match body {
        Some(v) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(req_body).expect("build request"))
        .await
        .expect("send request");

    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("read body")
        .to_bytes();
    let json_val: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, json_val)
}

async fn login_as(app: &axum::Router, username: &str, password: &str) -> String {
    let (status, body) = send_json(
        app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "username": username, "password": password })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "login failed for {username}: {body}"
    );
    body["token"].as_str().expect("missing token").to_string()
}

#[tokio::test]
async fn regular_user_cannot_create_rooms_or_update_unrelated_tasks() {
    let app = setup_test_app().await;
    let member_token = login_as(&app, "member", "MemberPass123!").await;

    // 1. Unauthenticated access must fail with 401
    let (unauth_status, _) = send_json(&app, "GET", "/api/rooms", None, None).await;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    // 2. Regular user cannot create a room (403 Forbidden)
    let (create_room_status, _) = send_json(
        &app,
        "POST",
        "/api/rooms",
        Some(&member_token),
        Some(json!({ "name": "Unauthorized Room", "description": "Should fail" })),
    )
    .await;
    assert_eq!(create_room_status, StatusCode::FORBIDDEN);

    // 3. Regular user cannot update the task assigned to Table Beta (member is on Seat A1 / Table Alpha)
    let (_, tasks) = send_json(&app, "GET", "/api/tasks", Some(&member_token), None).await;
    let beta_task = tasks
        .as_array()
        .expect("tasks array")
        .iter()
        .find(|t| t["table_name"] == "Table Beta")
        .expect("seeded Table Beta task not found");
    let beta_task_id = beta_task["id"].as_i64().unwrap();

    let (patch_status, _) = send_json(
        &app,
        "PATCH",
        &format!("/api/tasks/{beta_task_id}/status"),
        Some(&member_token),
        Some(json!({ "status": "done" })),
    )
    .await;
    assert_eq!(patch_status, StatusCode::FORBIDDEN);

    // 4. Regular user cannot create a task (403 Forbidden)
    let (create_task_status, _) = send_json(
        &app,
        "POST",
        "/api/tasks",
        Some(&member_token),
        Some(json!({
            "room_id": 1,
            "title": "Illegal Task",
            "assignment_type": "group",
            "table_id": 1
        })),
    )
    .await;
    assert_eq!(create_task_status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn completing_all_subtasks_marks_parent_done_and_reopening_updates_parent() {
    let app = setup_test_app().await;
    let member_token = login_as(&app, "member", "MemberPass123!").await;

    // Fetch member's individual task at Seat A1 (starts todo with 2 incomplete subtasks)
    let (status, my_tasks) =
        send_json(&app, "GET", "/api/me/tasks", Some(&member_token), None).await;
    assert_eq!(status, StatusCode::OK);

    let seat_task = my_tasks
        .as_array()
        .expect("my tasks array")
        .iter()
        .find(|t| t["assignment_type"] == "individual")
        .expect("seeded individual task not found");

    let task_id = seat_task["id"].as_i64().unwrap();
    let subtasks = seat_task["subtasks"].as_array().unwrap();
    assert_eq!(subtasks.len(), 2);
    let sub1_id = subtasks[0]["id"].as_i64().unwrap();
    let sub2_id = subtasks[1]["id"].as_i64().unwrap();

    // Direct mark Done while subtasks incomplete must be rejected
    let (premature_status, _) = send_json(
        &app,
        "PATCH",
        &format!("/api/tasks/{task_id}/status"),
        Some(&member_token),
        Some(json!({ "status": "done" })),
    )
    .await;
    assert_eq!(premature_status, StatusCode::BAD_REQUEST);

    // Complete first subtask -> parent becomes in_progress
    let (s1_status, after_s1) = send_json(
        &app,
        "PATCH",
        &format!("/api/subtasks/{sub1_id}"),
        Some(&member_token),
        Some(json!({ "is_completed": true })),
    )
    .await;
    assert_eq!(s1_status, StatusCode::OK);
    assert_eq!(after_s1["status"], "in_progress");

    // Complete second subtask -> ALL complete -> parent automatically becomes done!
    let (s2_status, after_s2) = send_json(
        &app,
        "PATCH",
        &format!("/api/subtasks/{sub2_id}"),
        Some(&member_token),
        Some(json!({ "is_completed": true })),
    )
    .await;
    assert_eq!(s2_status, StatusCode::OK);
    assert_eq!(after_s2["status"], "done");
    assert_eq!(after_s2["subtask_completed"], 2);

    // Reopen one subtask -> parent automatically reopens to in_progress
    let (reopen_status, after_reopen) = send_json(
        &app,
        "PATCH",
        &format!("/api/subtasks/{sub2_id}"),
        Some(&member_token),
        Some(json!({ "is_completed": false })),
    )
    .await;
    assert_eq!(reopen_status, StatusCode::OK);
    assert_eq!(after_reopen["status"], "in_progress");
    assert_eq!(after_reopen["subtask_completed"], 1);
}

#[tokio::test]
async fn task_status_updates_stay_consistent_between_kanban_and_floor_plan_apis() {
    let app = setup_test_app().await;
    let admin_token = login_as(&app, "admin", "AdminPass123!").await;

    // Create a room, a table, and 2 seats as admin
    let (room_status, room) = send_json(
        &app,
        "POST",
        "/api/rooms",
        Some(&admin_token),
        Some(json!({ "name": "Design Lab", "description": "Consistency test room" })),
    )
    .await;
    assert_eq!(room_status, StatusCode::CREATED);
    let room_id = room["id"].as_i64().unwrap();

    let (table_status, table) = send_json(
        &app,
        "POST",
        &format!("/api/rooms/{room_id}/tables"),
        Some(&admin_token),
        Some(json!({ "name": "Table One", "capacity": 2 })),
    )
    .await;
    assert_eq!(table_status, StatusCode::CREATED);
    let table_id = table["id"].as_i64().unwrap();

    let (seat1_status, seat1) = send_json(
        &app,
        "POST",
        &format!("/api/tables/{table_id}/seats"),
        Some(&admin_token),
        Some(json!({ "label": "Seat 1" })),
    )
    .await;
    assert_eq!(seat1_status, StatusCode::CREATED);
    let seat1_id = seat1["id"].as_i64().unwrap();

    let (seat2_status, _) = send_json(
        &app,
        "POST",
        &format!("/api/tables/{table_id}/seats"),
        Some(&admin_token),
        Some(json!({ "label": "Seat 2" })),
    )
    .await;
    assert_eq!(seat2_status, StatusCode::CREATED);

    // Create a task without subtasks so it can be marked Done directly
    let (task_status, task) = send_json(
        &app,
        "POST",
        "/api/tasks",
        Some(&admin_token),
        Some(json!({
            "room_id": room_id,
            "title": "Calibrate Display",
            "description": "No subtasks required",
            "assignment_type": "individual",
            "seat_id": seat1_id
        })),
    )
    .await;
    assert_eq!(task_status, StatusCode::CREATED);
    let task_id = task["id"].as_i64().unwrap();

    // Update status directly to Done
    let (patch_status, patched) = send_json(
        &app,
        "PATCH",
        &format!("/api/tasks/{task_id}/status"),
        Some(&admin_token),
        Some(json!({ "status": "done" })),
    )
    .await;
    assert_eq!(patch_status, StatusCode::OK);
    assert_eq!(patched["status"], "done");

    // Verify Kanban API (GET /api/tasks?room_id=...) reflects Done
    let (_, kanban_tasks) = send_json(
        &app,
        "GET",
        &format!("/api/tasks?room_id={room_id}"),
        Some(&admin_token),
        None,
    )
    .await;
    let found_kanban = kanban_tasks
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"].as_i64() == Some(task_id))
        .expect("task missing from kanban");
    assert_eq!(found_kanban["status"], "done");

    // Verify Floor Plan API (GET /api/rooms/:id/floor-plan) reflects the exact same Done status & counts
    let (fp_status, floor_plan) = send_json(
        &app,
        "GET",
        &format!("/api/rooms/{room_id}/floor-plan"),
        Some(&admin_token),
        None,
    )
    .await;
    assert_eq!(fp_status, StatusCode::OK);
    assert_eq!(floor_plan["room_counts"]["total"], 1);
    assert_eq!(floor_plan["room_counts"]["done"], 1);
    assert_eq!(floor_plan["room_counts"]["todo"], 0);
    assert_eq!(
        floor_plan["tables"][0]["seats"][0]["tasks"][0]["status"],
        "done"
    );
}

#[tokio::test]
async fn sqlite_crud_cascade_delete_and_restart_persistence() {
    let temp_db_path = std::env::temp_dir().join(format!(
        "rust_rooms_persist_test_{}.db",
        uuid::Uuid::new_v4()
    ));
    let db_url = format!("sqlite://{}?mode=rwc", temp_db_path.to_string_lossy());

    let make_config = || AppConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_url: db_url.clone(),
        frontend_origin: "*".to_string(),
        token_secret: "persistence-test-secret".to_string(),
        session_ttl_hours: 1,
        run_seed: true,
    };

    // --- Boot 1: Create room, table, tasks, update room/task, change status, delete task ---
    let created_room_id: i64;
    let kept_task_id: i64;
    {
        let pool1 = init_db(&db_url).await.expect("boot1 init_db");
        seed_db(&pool1).await.expect("boot1 seed_db");
        let app1 = build_app(AppState {
            pool: pool1.clone(),
            config: make_config(),
        });
        let admin_token = login_as(&app1, "admin", "AdminPass123!").await;

        // 1. Create room
        let (st, room) = send_json(
            &app1,
            "POST",
            "/api/rooms",
            Some(&admin_token),
            Some(json!({ "name": "Quiet Pod", "description": "Initial desc" })),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        created_room_id = room["id"].as_i64().unwrap();

        // Update room
        let (upd_room_st, upd_room) = send_json(
            &app1,
            "PATCH",
            &format!("/api/rooms/{created_room_id}"),
            Some(&admin_token),
            Some(json!({ "name": "Quiet Pod Updated", "description": "Updated desc" })),
        )
        .await;
        assert_eq!(upd_room_st, StatusCode::OK);
        assert_eq!(upd_room["name"], "Quiet Pod Updated");

        // Add table
        let (tbl_st, table) = send_json(
            &app1,
            "POST",
            &format!("/api/rooms/{created_room_id}/tables"),
            Some(&admin_token),
            Some(json!({ "name": "Pod Table", "capacity": 2 })),
        )
        .await;
        assert_eq!(tbl_st, StatusCode::CREATED);
        let table_id = table["id"].as_i64().unwrap();

        // 2. Create two tasks inside that room
        let (t1_st, task1) = send_json(
            &app1,
            "POST",
            "/api/tasks",
            Some(&admin_token),
            Some(json!({
                "room_id": created_room_id,
                "title": "Task To Keep Across Restart",
                "description": "Before update",
                "assignment_type": "group",
                "table_id": table_id
            })),
        )
        .await;
        assert_eq!(t1_st, StatusCode::CREATED);
        kept_task_id = task1["id"].as_i64().unwrap();

        let (t2_st, task2) = send_json(
            &app1,
            "POST",
            "/api/tasks",
            Some(&admin_token),
            Some(json!({
                "room_id": created_room_id,
                "title": "Task To Delete",
                "assignment_type": "group",
                "table_id": table_id
            })),
        )
        .await;
        assert_eq!(t2_st, StatusCode::CREATED);
        let delete_task_id = task2["id"].as_i64().unwrap();

        // 3. Retrieve room & its tasks
        let (get_room_st, room_detail) = send_json(
            &app1,
            "GET",
            &format!("/api/rooms/{created_room_id}"),
            Some(&admin_token),
            None,
        )
        .await;
        assert_eq!(get_room_st, StatusCode::OK);
        assert_eq!(room_detail["room"]["name"], "Quiet Pod Updated");

        // 4. Update task details
        let (upd_t_st, upd_task) = send_json(
            &app1,
            "PATCH",
            &format!("/api/tasks/{kept_task_id}"),
            Some(&admin_token),
            Some(json!({ "title": "Updated Task Title", "description": "After update" })),
        )
        .await;
        assert_eq!(upd_t_st, StatusCode::OK);
        assert_eq!(upd_task["title"], "Updated Task Title");

        // 5. Change task status
        let (st_ch, status_task) = send_json(
            &app1,
            "PATCH",
            &format!("/api/tasks/{kept_task_id}/status"),
            Some(&admin_token),
            Some(json!({ "status": "in_progress" })),
        )
        .await;
        assert_eq!(st_ch, StatusCode::OK);
        assert_eq!(status_task["status"], "in_progress");

        // 6. Delete second task
        let (del_t_st, _) = send_json(
            &app1,
            "DELETE",
            &format!("/api/tasks/{delete_task_id}"),
            Some(&admin_token),
            None,
        )
        .await;
        assert_eq!(del_t_st, StatusCode::NO_CONTENT);

        pool1.close().await;
    }

    // --- Boot 2 (Simulated Server Restart): Verify persistence, then delete room & verify no orphans ---
    {
        let pool2 = init_db(&db_url).await.expect("boot2 init_db");
        seed_db(&pool2).await.expect("boot2 seed_db");
        let app2 = build_app(AppState {
            pool: pool2.clone(),
            config: make_config(),
        });
        let admin_token = login_as(&app2, "admin", "AdminPass123!").await;

        let (get_room_st, persisted_room) = send_json(
            &app2,
            "GET",
            &format!("/api/rooms/{created_room_id}"),
            Some(&admin_token),
            None,
        )
        .await;
        assert_eq!(get_room_st, StatusCode::OK);
        assert_eq!(persisted_room["room"]["name"], "Quiet Pod Updated");

        let (list_t_st, persisted_tasks) = send_json(
            &app2,
            "GET",
            &format!("/api/tasks?room_id={created_room_id}"),
            Some(&admin_token),
            None,
        )
        .await;
        assert_eq!(list_t_st, StatusCode::OK);
        let arr = persisted_tasks.as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["id"], kept_task_id);
        assert_eq!(arr[0]["title"], "Updated Task Title");
        assert_eq!(arr[0]["status"], "in_progress");

        // 7. Delete room and verify cascading delete removes its task (no orphaned tasks)
        let (del_r_st, _) = send_json(
            &app2,
            "DELETE",
            &format!("/api/rooms/{created_room_id}"),
            Some(&admin_token),
            None,
        )
        .await;
        assert_eq!(del_r_st, StatusCode::NO_CONTENT);

        let (get_deleted_task_st, _) = send_json(
            &app2,
            "GET",
            &format!("/api/tasks/{kept_task_id}"),
            Some(&admin_token),
            None,
        )
        .await;
        assert_eq!(get_deleted_task_st, StatusCode::NOT_FOUND);

        pool2.close().await;
    }

    for suffix in ["", "-wal", "-shm"] {
        let p = format!("{}{}", temp_db_path.to_string_lossy(), suffix);
        let _ = std::fs::remove_file(p);
    }
}
