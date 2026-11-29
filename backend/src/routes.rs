use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use cinema_shared::{
    CreateMoviePayload, CreateReviewPayload, CreateSourceLinkPayload, CustomFeedRequest,
    HealthResponse, MediaKind, SaveHistoryPayload, UpdateStreamPayload,
};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

use crate::{seed::build_webvtt, store::AppState, tmdb};

#[derive(Debug, Deserialize)]
pub struct CatalogQuery {
    pub q: Option<String>,
    pub kind: Option<String>,
    pub genre: Option<String>,
    pub sort: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SubtitleQuery {
    pub ep: Option<u32>,
    pub mode: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TmdbSearchQuery {
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TmdbImportPayload {
    pub tmdb_id: u64,
    pub kind: MediaKind,
}

#[derive(Debug, Serialize)]
pub struct WatchlistToggleResponse {
    pub movie_id: String,
    pub in_watchlist: bool,
}

#[derive(Debug, Serialize)]
struct ApiError {
    error: String,
}

/// Constructs the complete REST API router exposed on port 3031 (and proxied by the frontend on 3030).
pub fn build_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::permissive();

    Router::new()
        .route("/", get(api_root))
        .route("/api/health", get(health))
        .route("/api/stats", get(stats))
        .route("/api/movies", get(list_movies).post(create_movie))
        .route("/api/movies/{id}", get(get_movie).delete(delete_movie))
        .route("/api/movies/{id}/reviews", post(create_review))
        .route("/api/movies/{id}/stream", post(update_movie_stream))
        .route("/api/watchlist", get(get_watchlist))
        .route("/api/watchlist/{id}", post(toggle_watchlist))
        .route("/api/history", get(get_history).post(save_history))
        .route("/api/history/{id}", delete(delete_history))
        .route("/api/subtitles/{id}", get(get_subtitles))
        .route("/api/tmdb/search", get(tmdb_search))
        .route("/api/tmdb/import", post(tmdb_import))
        .route("/api/sources", get(list_sources).post(add_source))
        .route("/api/sources/{id}", delete(delete_source))
        .route("/api/import/json", post(import_json_feed))
        .layer(cors)
        .with_state(state)
}

async fn api_root(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(HealthResponse {
        ok: true,
        service: "nocturne-cinema-backend".to_string(),
        port: state.port,
        uptime_sec: state.started_at.elapsed().as_secs(),
        total_titles: state.total_titles().await,
        tmdb_configured: tmdb::is_tmdb_configured(),
    })
}

async fn health(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(HealthResponse {
        ok: true,
        service: "nocturne-cinema-backend".to_string(),
        port: state.port,
        uptime_sec: state.started_at.elapsed().as_secs(),
        total_titles: state.total_titles().await,
        tmdb_configured: tmdb::is_tmdb_configured(),
    })
}

async fn stats(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.get_stats().await)
}

async fn list_movies(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CatalogQuery>,
) -> impl IntoResponse {
    let kind = match query.kind.as_deref() {
        Some("movie") => Some(MediaKind::Movie),
        Some("series") => Some(MediaKind::Series),
        _ => None,
    };
    let catalog = state
        .list_catalog(
            query.q.as_deref(),
            kind.as_ref(),
            query.genre.as_deref(),
            query.sort.as_deref(),
        )
        .await;
    Json(catalog)
}

async fn get_movie(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.get_movie_detail(&id).await {
        Some(detail) => (StatusCode::OK, Json(detail)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không tìm thấy phim trong kho.".to_string(),
            }),
        )
            .into_response(),
    }
}

async fn create_movie(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateMoviePayload>,
) -> impl IntoResponse {
    match state.create_movie(payload).await {
        Ok(movie) => (StatusCode::CREATED, Json(movie)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn delete_movie(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if state.delete_movie(&id).await {
        StatusCode::NO_CONTENT.into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không tìm thấy phim để xóa.".to_string(),
            }),
        )
            .into_response()
    }
}

async fn create_review(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<CreateReviewPayload>,
) -> impl IntoResponse {
    match state.add_review(&id, payload).await {
        Ok(Some(movie)) => (StatusCode::CREATED, Json(movie)).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không tìm thấy phim để bình luận.".to_string(),
            }),
        )
            .into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn get_watchlist(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.get_watchlist().await)
}

async fn toggle_watchlist(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.toggle_watchlist(&id).await {
        Some(in_watchlist) => (
            StatusCode::OK,
            Json(WatchlistToggleResponse {
                movie_id: id,
                in_watchlist,
            }),
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không tìm thấy phim để cập nhật danh sách xem sau.".to_string(),
            }),
        )
            .into_response(),
    }
}

async fn get_history(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.get_history().await)
}

async fn save_history(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SaveHistoryPayload>,
) -> impl IntoResponse {
    match state.save_history(payload).await {
        Some(entry) => (StatusCode::OK, Json(entry)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không thể lưu lịch sử cho phim không tồn tại.".to_string(),
            }),
        )
            .into_response(),
    }
}

async fn delete_history(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if state.delete_history_item(&id).await {
        StatusCode::NO_CONTENT.into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không có mục lịch sử cần xóa.".to_string(),
            }),
        )
            .into_response()
    }
}

async fn get_subtitles(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<SubtitleQuery>,
) -> impl IntoResponse {
    let Some(movie) = state.find_movie(&id).await else {
        return (
            StatusCode::NOT_FOUND,
            [(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/plain; charset=utf-8"),
            )],
            "Subtitle movie not found".to_string(),
        )
            .into_response();
    };

    let mode = query.mode.as_deref().unwrap_or("both");
    let vtt = build_webvtt(&movie, query.ep, mode);
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/vtt; charset=utf-8"),
        )],
        vtt,
    )
        .into_response()
}

async fn tmdb_search(
    State(state): State<Arc<AppState>>,
    Query(query): Query<TmdbSearchQuery>,
) -> impl IntoResponse {
    let q = query.q.unwrap_or_default();
    Json(tmdb::search_catalog_or_tmdb(&state, &q).await)
}

async fn tmdb_import(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<TmdbImportPayload>,
) -> impl IntoResponse {
    match tmdb::import_movie(&state, payload.tmdb_id, payload.kind).await {
        Ok(movie) => (StatusCode::CREATED, Json(movie)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn list_sources(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.list_sources().await)
}

async fn add_source(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateSourceLinkPayload>,
) -> impl IntoResponse {
    match state.add_source(payload).await {
        Ok(item) => (StatusCode::CREATED, Json(item)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn delete_source(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if state.delete_source(&id).await {
        StatusCode::NO_CONTENT.into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không tìm thấy liên kết cần gỡ.".to_string(),
            }),
        )
            .into_response()
    }
}

async fn import_json_feed(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CustomFeedRequest>,
) -> impl IntoResponse {
    match state.import_json_feed(payload).await {
        Ok(res) => (StatusCode::CREATED, Json(res)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn update_movie_stream(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateStreamPayload>,
) -> impl IntoResponse {
    match state.update_movie_stream(&id, payload).await {
        Ok(Some(movie)) => (StatusCode::OK, Json(movie)).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: "Không tìm thấy phim để cập nhật URL phát.".to_string(),
            }),
        )
            .into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

