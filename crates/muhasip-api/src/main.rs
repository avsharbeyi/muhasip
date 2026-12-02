use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use muhasip_api::{build_router, AppState, LocalFsStorage, TenantDb};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);

    let storage_root = std::env::var("MUHASIP_STORAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./data/storage"));

    let storage = Arc::new(
        LocalFsStorage::new(&storage_root)
            .expect("failed to initialize local filesystem storage"),
    );

    let state = match std::env::var("DATABASE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        Some(database_url) => {
            let dispatcher_url = std::env::var("DISPATCHER_DATABASE_URL")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| database_url.clone());

            let db = TenantDb::connect(&database_url, &dispatcher_url)
                .await
                .expect("failed to connect to PostgreSQL 16 RLS pools");
            db.health_check()
                .await
                .expect("PostgreSQL 16 health check failed");

            tracing::info!("PostgreSQL 16 SQLx RLS pool connected (app_pool + dispatcher_pool)");
            AppState::with_demo_seed_and_storage(storage).with_db(db)
        }
        None => {
            let state_file = std::env::var("MUHASIP_STATE_FILE")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("./data/state.json"));

            let loaded = AppState::load_or_seed_from_file(&state_file, storage)
                .expect("failed to initialize crash-safe local JSON state persistence");
            tracing::info!(
                "DATABASE_URL not set; using crash-safe local JSON persistence at {}",
                state_file.display()
            );
            loaded
        }
    };

    let app = build_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    tracing::info!("muhasip-api listening on http://{addr}");
    axum::serve(listener, app)
        .await
        .expect("muhasip-api server failed");
}
