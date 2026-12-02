use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use muhasip_api::{build_router, AppState, LocalFsStorage};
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

    let storage = LocalFsStorage::new(&storage_root)
        .expect("failed to initialize local filesystem storage");

    let state = AppState::with_demo_seed_and_storage(Arc::new(storage));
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
