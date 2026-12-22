use std::{fs, path::Path, str::FromStr};

use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};

use crate::auth::hash_password;

/// Opens SQLite connection pool, enables foreign keys, and runs SQLx migrations.
pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    // Ensure parent directory exists for file-backed SQLite URLs
    if let Some(stripped) = database_url.strip_prefix("sqlite://") {
        let file_part = stripped.split('?').next().unwrap_or(stripped);
        if file_part != ":memory:" && !file_part.is_empty() {
            if let Some(parent) = Path::new(file_part).parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = fs::create_dir_all(parent);
                }
            }
        }
    }

    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Populates fictional demo seed data idempotently when the database has no users yet.
pub async fn seed_db(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let existing_users: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    if existing_users.0 > 0 {
        return Ok(());
    }

    // 1. Room
    let room_id: i64 =
        sqlx::query_scalar("INSERT INTO rooms (name, description) VALUES (?, ?) RETURNING id")
            .bind("Innovation Studio")
            .bind("Main collaborative workspace with two team tables and four seats.")
            .fetch_one(pool)
            .await?;

    // 2. Two tables inside the room
    let table_alpha_id: i64 = sqlx::query_scalar(
        r#"INSERT INTO "tables" (room_id, name, capacity) VALUES (?, ?, ?) RETURNING id"#,
    )
    .bind(room_id)
    .bind("Table Alpha")
    .bind(2_i64)
    .fetch_one(pool)
    .await?;

    let table_beta_id: i64 = sqlx::query_scalar(
        r#"INSERT INTO "tables" (room_id, name, capacity) VALUES (?, ?, ?) RETURNING id"#,
    )
    .bind(room_id)
    .bind("Table Beta")
    .bind(2_i64)
    .fetch_one(pool)
    .await?;

    // 3. Two seats per table
    let seat_a1_id: i64 =
        sqlx::query_scalar("INSERT INTO seats (table_id, label) VALUES (?, ?) RETURNING id")
            .bind(table_alpha_id)
            .bind("Seat A1")
            .fetch_one(pool)
            .await?;

    sqlx::query("INSERT INTO seats (table_id, label) VALUES (?, ?)")
        .bind(table_alpha_id)
        .bind("Seat A2")
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO seats (table_id, label) VALUES (?, ?)")
        .bind(table_beta_id)
        .bind("Seat B1")
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO seats (table_id, label) VALUES (?, ?)")
        .bind(table_beta_id)
        .bind("Seat B2")
        .execute(pool)
        .await?;

    // 4. Fictional test accounts (Argon2-hashed passwords)
    let admin_hash = hash_password("AdminPass123!")
        .map_err(|e| format!("Failed to hash admin password: {e:?}"))?;
    let member_hash = hash_password("MemberPass123!")
        .map_err(|e| format!("Failed to hash member password: {e:?}"))?;

    let admin_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, display_name, email, password_hash, role, assigned_seat_id) VALUES (?, ?, ?, ?, 'admin', NULL) RETURNING id",
    )
    .bind("admin")
    .bind("Alex Admin (Demo)")
    .bind("admin@demo.local")
    .bind(admin_hash)
    .fetch_one(pool)
    .await?;

    // Regular user assigned to Seat A1 (and therefore Table Alpha for group tasks)
    sqlx::query(
        "INSERT INTO users (username, display_name, email, password_hash, role, assigned_seat_id) VALUES (?, ?, ?, ?, 'user', ?)",
    )
    .bind("member")
    .bind("Sam Member (Demo)")
    .bind("member@demo.local")
    .bind(member_hash)
    .bind(seat_a1_id)
    .execute(pool)
    .await?;

    // 5. Group task assigned to Table Alpha (with subtasks)
    let group_task_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO tasks (room_id, title, description, status, assignment_type, table_id, seat_id, created_by)
        VALUES (?, ?, ?, 'in_progress', 'group', ?, NULL, ?)
        RETURNING id
        "#,
    )
    .bind(room_id)
    .bind("Prepare Table Alpha Whiteboards")
    .bind("Clean the glass boards and restock markers before the morning workshop.")
    .bind(table_alpha_id)
    .bind(admin_id)
    .fetch_one(pool)
    .await?;

    sqlx::query("INSERT INTO subtasks (task_id, title, is_completed) VALUES (?, ?, 1)")
        .bind(group_task_id)
        .bind("Clean whiteboard surface")
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO subtasks (task_id, title, is_completed) VALUES (?, ?, 0)")
        .bind(group_task_id)
        .bind("Restock black and blue markers")
        .execute(pool)
        .await?;

    // 6. Individual task assigned to Seat A1 (with subtasks)
    let individual_task_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO tasks (room_id, title, description, status, assignment_type, table_id, seat_id, created_by)
        VALUES (?, ?, ?, 'todo', 'individual', NULL, ?, ?)
        RETURNING id
        "#,
    )
    .bind(room_id)
    .bind("Verify Seat A1 Monitor Setup")
    .bind("Ensure the HDMI cable and display settings are ready at Seat A1.")
    .bind(seat_a1_id)
    .bind(admin_id)
    .fetch_one(pool)
    .await?;

    sqlx::query("INSERT INTO subtasks (task_id, title, is_completed) VALUES (?, ?, 0)")
        .bind(individual_task_id)
        .bind("Inspect HDMI cable connection")
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO subtasks (task_id, title, is_completed) VALUES (?, ?, 0)")
        .bind(individual_task_id)
        .bind("Set resolution to 1920x1080")
        .execute(pool)
        .await?;

    // 7. Additional group task on Table Beta (so regular user on Table Alpha can verify permission denial)
    sqlx::query(
        r#"
        INSERT INTO tasks (room_id, title, description, status, assignment_type, table_id, seat_id, created_by)
        VALUES (?, ?, ?, 'todo', 'group', ?, NULL, ?)
        "#,
    )
    .bind(room_id)
    .bind("Organize Table Beta Power Strips")
    .bind("Label surge protectors and coil spare laptop chargers under Table Beta.")
    .bind(table_beta_id)
    .bind(admin_id)
    .execute(pool)
    .await?;

    Ok(())
}
