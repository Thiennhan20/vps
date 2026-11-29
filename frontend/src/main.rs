use std::{net::SocketAddr, path::Path};

use cinema_frontend::{build_router, FrontendState};
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let port: u16 = std::env::var("FRONTEND_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3030);

    let backend_url = std::env::var("BACKEND_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:3031".to_string());

    let static_dir = if Path::new("frontend/static").exists() {
        "frontend/static".to_string()
    } else {
        "static".to_string()
    };

    let state = FrontendState::new(backend_url.clone(), static_dir.clone());
    let router = build_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!(
        %addr,
        backend = %backend_url,
        static_dir = %static_dir,
        "Nocturne Cinema Frontend listening on http://{} (proxying /api -> {})",
        addr,
        backend_url
    );

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Không thể mở cổng frontend 3030");
    axum::serve(listener, router)
        .await
        .expect("Lỗi máy chủ frontend");
}

