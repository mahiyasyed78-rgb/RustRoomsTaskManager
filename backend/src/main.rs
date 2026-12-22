use std::net::SocketAddr;

use rust_rooms_task_manager::{
    build_app,
    config::AppConfig,
    db::{init_db, seed_db},
    AppState,
};

#[tokio::main]
async fn main() {
    let config = AppConfig::from_env();
    let pool = init_db(&config.database_url)
        .await
        .expect("Failed to initialize SQLite database and run migrations");

    if config.run_seed {
        seed_db(&pool)
            .await
            .expect("Failed to seed initial demo data");
    }

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("Invalid HOST or PORT configuration");

    println!("RustRoomsTaskManager backend listening on http://{addr}");
    println!("Database URL: {}", config.database_url);

    let app = build_app(AppState { pool, config });
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Axum server exited unexpectedly");
}
