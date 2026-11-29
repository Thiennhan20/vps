pub mod views;

use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Path, Query, Request, State},
    http::{header, Method, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{any, get},
    Router,
};
use cinema_shared::{
    CatalogResponse, CustomSourceLink, HealthResponse, Movie, MovieDetailResponse, StatsResponse,
    WatchHistoryEntry,
};
use serde::Deserialize;
use tower_http::services::ServeDir;

pub struct FrontendState {
    pub backend_url: String,
    pub backend_port: u16,
    pub static_dir: String,
    pub http: reqwest::Client,
}

impl FrontendState {
    pub fn new(backend_url: String, static_dir: String) -> Arc<Self> {
        let port = backend_url
            .rsplit(':')
            .next()
            .and_then(|s| s.split('/').next())
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(3031);

        Arc::new(Self {
            backend_url: backend_url.trim_end_matches('/').to_string(),
            backend_port: port,
            static_dir,
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(12))
                .build()
                .unwrap_or_default(),
        })
    }

    async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let url = format!("{}{}", self.backend_url, path);
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Không kết nối được backend ({url}): {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Backend trả về lỗi HTTP {}", resp.status()));
        }
        resp.json::<T>()
            .await
            .map_err(|e| format!("Lỗi đọc JSON từ backend: {e}"))
    }
}

#[derive(Debug, Deserialize)]
pub struct HomeQuery {
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DetailQuery {
    pub ep: Option<u32>,
}

pub fn build_router(state: Arc<FrontendState>) -> Router {
    let static_service = ServeDir::new(&state.static_dir);

    Router::new()
        .route("/", get(home_page))
        .route("/favicon.ico", get(favicon_ico))
        .route("/title/{id}", get(detail_page))
        .route("/watchlist", get(watchlist_page))
        .route("/studio", get(studio_page))
        .route("/api/{*path}", any(proxy_api))
        .route("/api", any(proxy_api_root))
        .nest_service("/static", static_service)
        .with_state(state)
}

async fn favicon_ico() -> impl IntoResponse {
    const FAVICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#d99a7e" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="24" height="24" rx="6" fill="#211d1a" stroke="none"/><rect x="3" y="5" width="18" height="14" rx="2.5"/><path d="M8 5v14M16 5v14M3 12h18"/></svg>"##;
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        FAVICON_SVG,
    )
}

async fn home_page(
    State(state): State<Arc<FrontendState>>,
    Query(query): Query<HomeQuery>,
) -> impl IntoResponse {
    let q_str = query.q.as_deref().unwrap_or("");
    let path = if q_str.trim().is_empty() {
        "/api/movies".to_string()
    } else {
        format!("/api/movies?q={}", encode_query_component(q_str))
    };

    match state.get_json::<CatalogResponse>(&path).await {
        Ok(catalog) => {
            let health = state.get_json::<HealthResponse>("/api/health").await.ok();
            let html = views::render_home(&catalog, health.as_ref(), q_str, state.backend_port);
            (StatusCode::OK, Html(html)).into_response()
        }
        Err(err) => render_backend_offline(state.backend_port, &err).into_response(),
    }
}

async fn detail_page(
    State(state): State<Arc<FrontendState>>,
    Path(id): Path<String>,
    Query(query): Query<DetailQuery>,
) -> impl IntoResponse {
    let detail_res = state
        .get_json::<MovieDetailResponse>(&format!("/api/movies/{id}"))
        .await;
    let watchlist_count = state
        .get_json::<Vec<Movie>>("/api/watchlist")
        .await
        .map(|w| w.len())
        .unwrap_or(0);

    match detail_res {
        Ok(detail) => {
            let html = views::render_detail(&detail, watchlist_count, query.ep, state.backend_port);
            (StatusCode::OK, Html(html)).into_response()
        }
        Err(err) => render_backend_offline(state.backend_port, &err).into_response(),
    }
}

async fn watchlist_page(State(state): State<Arc<FrontendState>>) -> impl IntoResponse {
    let watchlist = match state.get_json::<Vec<Movie>>("/api/watchlist").await {
        Ok(list) => list,
        Err(err) => return render_backend_offline(state.backend_port, &err).into_response(),
    };
    let history = state
        .get_json::<Vec<WatchHistoryEntry>>("/api/history")
        .await
        .unwrap_or_default();

    let html = views::render_watchlist_page(&watchlist, &history, state.backend_port);
    (StatusCode::OK, Html(html)).into_response()
}

async fn studio_page(State(state): State<Arc<FrontendState>>) -> impl IntoResponse {
    let stats = match state.get_json::<StatsResponse>("/api/stats").await {
        Ok(s) => s,
        Err(err) => return render_backend_offline(state.backend_port, &err).into_response(),
    };
    let catalog = state
        .get_json::<CatalogResponse>("/api/movies")
        .await
        .unwrap_or(CatalogResponse {
            items: Vec::new(),
            genres: Vec::new(),
            watchlist_ids: Vec::new(),
            history: Vec::new(),
            total: 0,
        });
    let health = state.get_json::<HealthResponse>("/api/health").await.ok();
    let sources = state
        .get_json::<Vec<CustomSourceLink>>("/api/sources")
        .await
        .unwrap_or_default();

    let html = views::render_studio_page(
        &stats,
        &catalog,
        &sources,
        health.as_ref(),
        state.backend_port,
    );
    (StatusCode::OK, Html(html)).into_response()
}

async fn proxy_api_root(State(state): State<Arc<FrontendState>>, req: Request) -> Response {
    forward_to_backend(&state, "", req).await
}

async fn proxy_api(
    State(state): State<Arc<FrontendState>>,
    Path(path): Path<String>,
    req: Request,
) -> Response {
    forward_to_backend(&state, &path, req).await
}

/// Transparently forwards browser `/api/*` requests from port 3030 to the Rust backend on 3031.
async fn forward_to_backend(state: &FrontendState, tail: &str, req: Request) -> Response {
    let query = req
        .uri()
        .query()
        .map(|q| format!("?{q}"))
        .unwrap_or_default();
    let target = if tail.is_empty() {
        format!("{}/api{query}", state.backend_url)
    } else {
        format!("{}/api/{tail}{query}", state.backend_url)
    };

    let method = match req.method().clone() {
        Method::GET => reqwest::Method::GET,
        Method::POST => reqwest::Method::POST,
        Method::PUT => reqwest::Method::PUT,
        Method::DELETE => reqwest::Method::DELETE,
        Method::PATCH => reqwest::Method::PATCH,
        other => reqwest::Method::from_bytes(other.as_str().as_bytes())
            .unwrap_or(reqwest::Method::GET),
    };

    let content_type = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let body_bytes = match axum::body::to_bytes(req.into_body(), 4 * 1024 * 1024).await {
        Ok(b) => b,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, format!("Invalid request body: {e}")).into_response();
        }
    };

    let mut builder = state.http.request(method, &target).body(body_bytes);
    if let Some(ct) = content_type {
        builder = builder.header("Content-Type", ct);
    }

    match builder.send().await {
        Ok(upstream) => {
            let status = StatusCode::from_u16(upstream.status().as_u16())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            let upstream_ct = upstream
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("application/json")
                .to_string();
            let bytes = upstream.bytes().await.unwrap_or_default();
            (
                status,
                [(header::CONTENT_TYPE, upstream_ct)],
                Body::from(bytes),
            )
                .into_response()
        }
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            [(header::CONTENT_TYPE, "application/json".to_string())],
            format!(
                r#"{{"error":"Backend ({}) chưa sẵn sàng: {}"}}"#,
                state.backend_url,
                err.to_string().replace('"', "'")
            ),
        )
            .into_response(),
    }
}

fn render_backend_offline(backend_port: u16, detail: &str) -> (StatusCode, Html<String>) {
    let html = format!(
        r#"<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8" />
  <title>Chờ kết nối máy chủ backend</title>
  <link rel="stylesheet" href="/static/css/page.css" />
</head>
<body>
  <main class="shell" style="padding-block: 72px;">
    <div class="panel-block" style="max-width: 640px; margin-inline: auto;">
      <h1 class="panel-heading">Chưa kết nối được Backend API (cổng {backend_port})</h1>
      <p style="color: var(--color-ink-2); line-height: 1.6;">Frontend đã chạy tại cổng 3030, hãy đảm bảo máy chủ backend đang chạy tại cổng {backend_port}.</p>
      <p style="color: var(--color-muted); font-size: 13px;">{}</p>
      <a class="btn btn--primary" href="/">Tải lại trang</a>
    </div>
  </main>
</body>
</html>"#,
        html_escape::encode_text(detail)
    );
    (StatusCode::SERVICE_UNAVAILABLE, Html(html))
}

fn encode_query_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use cinema_shared::{CatalogResponse, MediaKind, Movie};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use crate::{build_router, views::render_home, FrontendState};

    #[test]
    fn renders_home_without_middle_dot_slop() {
        let catalog = CatalogResponse {
            items: vec![Movie {
                id: "test-film".to_string(),
                title: "Đêm Ở Nhà Hát Lớn".to_string(),
                original_title: "La Fenice Nocturne".to_string(),
                year: 2026,
                kind: MediaKind::Movie,
                genres: vec!["Chính kịch".to_string()],
                runtime_min: 120,
                rating: 9.0,
                director: "Matteo Bellini".to_string(),
                country: "Ý".to_string(),
                tagline: "Bản tổng phổ thất lạc.".to_string(),
                overview: "Câu chuyện về nhà hát cổ.".to_string(),
                poster_url: "/static/images/la-fenice-opera-house-from-the-stage-1920.jpg"
                    .to_string(),
                backdrop_url: "/static/images/la-fenice-opera-house-from-the-stage-1920.jpg"
                    .to_string(),
                stream_url: "https://example.com/test.mp4".to_string(),
                featured: true,
                episodes: Vec::new(),
                reviews: Vec::new(),
                custom_added: false,
            }],
            genres: vec!["Chính kịch".to_string()],
            watchlist_ids: vec!["test-film".to_string()],
            history: Vec::new(),
            total: 1,
        };

        let html = render_home(&catalog, None, "", 3031);
        assert!(html.contains("Rạp chiếu đêm tuyển chọn."));
        assert!(html.contains("Đêm Ở Nhà Hát Lớn"));
        assert!(!html.contains(" · "));
    }

    #[tokio::test]
    async fn offline_backend_returns_friendly_503() {
        let state = FrontendState::new(
            "http://127.0.0.1:59999".to_string(),
            "static".to_string(),
        );
        let app = build_router(state);
        let resp = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(text.contains("Chưa kết nối được Backend API"));
    }
}

