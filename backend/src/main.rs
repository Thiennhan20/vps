use std::{net::SocketAddr, path::PathBuf};

use cinema_backend::{routes::build_router, store::AppState};
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let port: u16 = std::env::var("BACKEND_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3031);

    let data_file = std::env::var("CINEMA_DATA_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data/cinema_db.json"));

    let state = AppState::load_or_seed(data_file.clone(), port);
    let router = build_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!(
        %addr,
        data_file = %data_file.display(),
        "Nocturne Cinema Backend API listening on http://{}",
        addr
    );

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Không thể mở cổng backend 3031");
    axum::serve(listener, router)
        .await
        .expect("Lỗi máy chủ backend");
}

