use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::PathBuf,
    sync::Arc,
    time::Instant,
};

use chrono::Utc;
use cinema_shared::{
    BatchImportResponse, CatalogResponse, CreateMoviePayload, CreateReviewPayload,
    CreateSourceLinkPayload, CustomFeedRequest, CustomSourceLink, GenreCount, MediaKind, Movie,
    MovieDetailResponse, Review, SaveHistoryPayload, StatsResponse, UpdateStreamPayload,
    WatchHistoryEntry,
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::seed::{
    initial_movies, DEFAULT_BACKDROP_PATH, DEFAULT_POSTER_PATH, DEFAULT_STREAM_URL,
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CinemaDb {
    pub movies: Vec<Movie>,
    pub watchlist: Vec<String>,
    pub history: Vec<WatchHistoryEntry>,
    #[serde(default)]
    pub custom_sources: Vec<CustomSourceLink>,
}

/// Thread-safe application state backed by atomic JSON persistence on disk.
pub struct AppState {
    pub db: RwLock<CinemaDb>,
    pub data_file: Option<PathBuf>,
    pub started_at: Instant,
    pub port: u16,
    pub http: reqwest::Client,
}

impl AppState {
    /// Initializes persistent state from `data_file`, seeding initial titles if absent.
    pub fn load_or_seed(data_file: PathBuf, port: u16) -> Arc<Self> {
        let db = match fs::read_to_string(&data_file) {
            Ok(raw) => serde_json::from_str::<CinemaDb>(&raw).unwrap_or_else(|_| seed_db()),
            Err(_) => seed_db(),
        };

        let state = Arc::new(Self {
            db: RwLock::new(db),
            data_file: Some(data_file),
            started_at: Instant::now(),
            port,
            http: build_http_client(),
        });

        // Persist synchronously once on startup if file didn't exist yet
        if let Some(path) = &state.data_file {
            if !path.exists() {
                if let Ok(guard) = state.db.try_read() {
                    let _ = write_db_atomic(path, &guard);
                }
            }
        }

        state
    }

    /// Creates an ephemeral in-memory store for isolated unit & HTTP tests.
    pub fn new_in_memory(port: u16) -> Arc<Self> {
        Arc::new(Self {
            db: RwLock::new(seed_db()),
            data_file: None,
            started_at: Instant::now(),
            port,
            http: build_http_client(),
        })
    }

    async fn persist_snapshot(&self, snapshot: &CinemaDb) {
        let Some(path) = self.data_file.clone() else {
            return;
        };
        let cloned = snapshot.clone();
        let _ = tokio::task::spawn_blocking(move || write_db_atomic(&path, &cloned)).await;
    }

    /// Queries the catalog with optional full-text search, media kind, genre filter, and sort.
    pub async fn list_catalog(
        &self,
        q: Option<&str>,
        kind: Option<&MediaKind>,
        genre: Option<&str>,
        sort: Option<&str>,
    ) -> CatalogResponse {
        let db = self.db.read().await;

        let mut genres_set: Vec<String> = Vec::new();
        let mut seen_genres = HashSet::new();
        for m in &db.movies {
            for g in &m.genres {
                if seen_genres.insert(g.to_lowercase()) {
                    genres_set.push(g.clone());
                }
            }
        }
        genres_set.sort();

        let query_norm = q.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
        let genre_norm = genre
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty() && s != "all");

        let mut items: Vec<Movie> = db
            .movies
            .iter()
            .filter(|m| {
                if let Some(k) = kind {
                    if &m.kind != k {
                        return false;
                    }
                }
                if let Some(ref g) = genre_norm {
                    if !m.genres.iter().any(|item| item.to_lowercase() == *g) {
                        return false;
                    }
                }
                if let Some(ref term) = query_norm {
                    let hay = format!(
                        "{} {} {} {} {} {}",
                        m.title,
                        m.original_title,
                        m.director,
                        m.country,
                        m.tagline,
                        m.genres.join(" ")
                    )
                    .to_lowercase();
                    if !hay.contains(term) {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        match sort.unwrap_or("featured") {
            "rating" => items.sort_by(|a, b| {
                b.rating
                    .partial_cmp(&a.rating)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
            "year" => items.sort_by(|a, b| b.year.cmp(&a.year)),
            "title" => items.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
            _ => items.sort_by(|a, b| {
                b.featured.cmp(&a.featured).then_with(|| {
                    b.rating
                        .partial_cmp(&a.rating)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            }),
        }

        let total = items.len();
        CatalogResponse {
            items,
            genres: genres_set,
            watchlist_ids: db.watchlist.clone(),
            history: db.history.clone(),
            total,
        }
    }

    pub async fn get_movie_detail(&self, id: &str) -> Option<MovieDetailResponse> {
        let db = self.db.read().await;
        let movie = db.movies.iter().find(|m| m.id == id)?.clone();
        let in_watchlist = db.watchlist.iter().any(|w| w == id);
        let history = db.history.iter().find(|h| h.movie_id == id).cloned();
        Some(MovieDetailResponse {
            movie,
            in_watchlist,
            history,
        })
    }

    pub async fn find_movie(&self, id: &str) -> Option<Movie> {
        let db = self.db.read().await;
        db.movies.iter().find(|m| m.id == id).cloned()
    }

    pub async fn create_movie(&self, payload: CreateMoviePayload) -> Result<Movie, String> {
        let title = payload.title.trim().to_string();
        if title.is_empty() {
            return Err("Tên phim không được để trống.".to_string());
        }
        let overview = payload.overview.trim().to_string();
        if overview.is_empty() {
            return Err("Tóm tắt nội dung không được để trống.".to_string());
        }

        let slug = slugify(&title);
        let short_id = Uuid::new_v4().to_string();
        let id = format!("{}-{}", slug, &short_id[..6]);

        let poster_url = non_empty_or(payload.poster_url, DEFAULT_POSTER_PATH);
        let backdrop_url = non_empty_or(payload.backdrop_url, DEFAULT_BACKDROP_PATH);
        let stream_url = normalize_http_url(
            Some(payload.stream_url.trim().to_string()).filter(|s| !s.is_empty()),
            "",
        );

        let genres = if payload.genres.is_empty() {
            vec!["Chính kịch".to_string()]
        } else {
            payload
                .genres
                .into_iter()
                .map(|g| g.trim().to_string())
                .filter(|g| !g.is_empty())
                .collect()
        };

        let episodes = if payload.kind == MediaKind::Series {
            vec![cinema_shared::Episode {
                number: 1,
                title: format!("Tập 1: Khởi đầu: {}", title),
                duration_min: payload.runtime_min.max(20),
                stream_url: stream_url.clone(),
                synopsis: overview.clone(),
            }]
        } else {
            Vec::new()
        };

        let movie = Movie {
            id,
            title: title.clone(),
            original_title: non_empty_or(payload.original_title, &title),
            year: payload.year.clamp(1900, 2100),
            kind: payload.kind,
            genres,
            runtime_min: payload.runtime_min.max(1),
            rating: 8.2,
            director: non_empty_or(payload.director, "Đạo diễn độc lập"),
            country: non_empty_or(payload.country, "Quốc tế"),
            tagline: non_empty_or(payload.tagline, "Bản chiếu tuyển chọn tại phòng máy Nocturne."),
            overview,
            poster_url,
            backdrop_url,
            stream_url,
            featured: false,
            episodes,
            reviews: Vec::new(),
            custom_added: true,
        };

        let snapshot = {
            let mut db = self.db.write().await;
            db.movies.insert(0, movie.clone());
            db.clone()
        };
        self.persist_snapshot(&snapshot).await;
        Ok(movie)
    }

    pub async fn insert_imported_movie(&self, movie: Movie) -> Movie {
        let snapshot = {
            let mut db = self.db.write().await;
            if let Some(existing) = db
                .movies
                .iter()
                .find(|m| m.title.eq_ignore_ascii_case(&movie.title) && m.year == movie.year)
            {
                return existing.clone();
            }
            db.movies.insert(0, movie.clone());
            db.clone()
        };
        self.persist_snapshot(&snapshot).await;
        movie
    }

    pub async fn delete_movie(&self, id: &str) -> bool {
        let (removed, snapshot) = {
            let mut db = self.db.write().await;
            let before = db.movies.len();
            db.movies.retain(|m| m.id != id);
            if db.movies.len() == before {
                return false;
            }
            db.watchlist.retain(|w| w != id);
            db.history.retain(|h| h.movie_id != id);
            (true, db.clone())
        };
        if removed {
            self.persist_snapshot(&snapshot).await;
        }
        removed
    }

    pub async fn toggle_watchlist(&self, id: &str) -> Option<bool> {
        let (added, snapshot) = {
            let mut db = self.db.write().await;
            if !db.movies.iter().any(|m| m.id == id) {
                return None;
            }
            let added = if let Some(pos) = db.watchlist.iter().position(|w| w == id) {
                db.watchlist.remove(pos);
                false
            } else {
                db.watchlist.insert(0, id.to_string());
                true
            };
            (added, db.clone())
        };
        self.persist_snapshot(&snapshot).await;
        Some(added)
    }

    pub async fn get_watchlist(&self) -> Vec<Movie> {
        let db = self.db.read().await;
        db.watchlist
            .iter()
            .filter_map(|id| db.movies.iter().find(|m| &m.id == id).cloned())
            .collect()
    }

    pub async fn save_history(&self, payload: SaveHistoryPayload) -> Option<WatchHistoryEntry> {
        let (entry, snapshot) = {
            let mut db = self.db.write().await;
            let movie = db.movies.iter().find(|m| m.id == payload.movie_id)?.clone();

            db.history.retain(|h| h.movie_id != payload.movie_id);
            let entry = WatchHistoryEntry {
                movie_id: movie.id,
                title: movie.title,
                poster_url: movie.poster_url,
                kind: movie.kind,
                episode_number: payload.episode_number,
                position_sec: payload.position_sec.max(0.0),
                duration_sec: payload.duration_sec.max(0.0),
                sub_mode: payload.sub_mode,
                updated_at: Utc::now().to_rfc3339(),
            };
            db.history.insert(0, entry.clone());
            if db.history.len() > 30 {
                db.history.truncate(30);
            }
            (entry, db.clone())
        };
        self.persist_snapshot(&snapshot).await;
        Some(entry)
    }

    pub async fn get_history(&self) -> Vec<WatchHistoryEntry> {
        let db = self.db.read().await;
        db.history.clone()
    }

    pub async fn delete_history_item(&self, movie_id: &str) -> bool {
        let (removed, snapshot) = {
            let mut db = self.db.write().await;
            let before = db.history.len();
            db.history.retain(|h| h.movie_id != movie_id);
            (db.history.len() != before, db.clone())
        };
        if removed {
            self.persist_snapshot(&snapshot).await;
        }
        removed
    }

    pub async fn add_review(
        &self,
        movie_id: &str,
        payload: CreateReviewPayload,
    ) -> Result<Option<Movie>, String> {
        let author = payload.author.trim().to_string();
        let comment = payload.comment.trim().to_string();
        if author.is_empty() || comment.is_empty() {
            return Err("Tên người xem và nội dung bình luận không được để trống.".to_string());
        }
        if !(1..=5).contains(&payload.rating) {
            return Err("Điểm đánh giá phải nằm trong khoảng 1 đến 5 sao.".to_string());
        }

        let (updated_movie, snapshot) = {
            let mut db = self.db.write().await;
            let Some(movie) = db.movies.iter_mut().find(|m| m.id == movie_id) else {
                return Ok(None);
            };

            movie.reviews.insert(
                0,
                Review {
                    id: Uuid::new_v4().to_string(),
                    author,
                    rating: payload.rating,
                    comment,
                    created_at: Utc::now().format("%Y-%m-%d %H:%M").to_string(),
                },
            );

            // Convert 1-5 star audience reviews to a balanced 10-point score blended with editorial baseline
            let sum: f32 = movie.reviews.iter().map(|r| f32::from(r.rating) * 2.0).sum();
            let count = movie.reviews.len() as f32;
            let weighted = ((movie.rating * 2.0) + sum) / (2.0 + count);
            movie.rating = (weighted * 10.0).round() / 10.0;

            (movie.clone(), db.clone())
        };
        self.persist_snapshot(&snapshot).await;
        Ok(Some(updated_movie))
    }

    pub async fn update_movie_stream(
        &self,
        movie_id: &str,
        payload: UpdateStreamPayload,
    ) -> Result<Option<Movie>, String> {
        let raw = payload.stream_url.trim().to_string();
        if !(raw.starts_with("http://") || raw.starts_with("https://") || raw.starts_with('/')) {
            return Err("Đường dẫn phát phải bắt đầu bằng http://, https:// hoặc /".to_string());
        }

        let (updated_movie, snapshot) = {
            let mut db = self.db.write().await;
            let Some(movie) = db.movies.iter_mut().find(|m| m.id == movie_id) else {
                return Ok(None);
            };
            if let Some(ep_num) = payload.episode_number {
                if let Some(ep) = movie.episodes.iter_mut().find(|e| e.number == ep_num) {
                    ep.stream_url = raw.clone();
                }
            }
            if payload.episode_number.is_none() || movie.episodes.is_empty() || payload.episode_number == Some(1) {
                movie.stream_url = raw;
            }
            (movie.clone(), db.clone())
        };
        self.persist_snapshot(&snapshot).await;
        Ok(Some(updated_movie))
    }

    pub async fn get_stats(&self) -> StatsResponse {
        let db = self.db.read().await;
        let movies_count = db.movies.iter().filter(|m| m.kind == MediaKind::Movie).count();
        let series_count = db
            .movies
            .iter()
            .filter(|m| m.kind == MediaKind::Series)
            .count();
        let total_episodes: usize = db.movies.iter().map(|m| m.episodes.len()).sum();
        let total_reviews: usize = db.movies.iter().map(|m| m.reviews.len()).sum();

        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for m in &db.movies {
            for g in &m.genres {
                *counts.entry(g.clone()).or_insert(0) += 1;
            }
        }
        let mut top_genres: Vec<GenreCount> = counts
            .into_iter()
            .map(|(genre, count)| GenreCount { genre, count })
            .collect();
        top_genres.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.genre.cmp(&b.genre)));
        top_genres.truncate(8);

        StatsResponse {
            total_titles: db.movies.len(),
            movies_count,
            series_count,
            total_episodes,
            total_reviews,
            watchlist_count: db.watchlist.len(),
            history_count: db.history.len(),
            top_genres,
        }
    }

    pub async fn total_titles(&self) -> usize {
        self.db.read().await.movies.len()
    }

    pub async fn list_sources(&self) -> Vec<CustomSourceLink> {
        self.db.read().await.custom_sources.clone()
    }

    pub async fn add_source(
        &self,
        payload: CreateSourceLinkPayload,
    ) -> Result<CustomSourceLink, String> {
        let label = payload.label.trim().to_string();
        let url = payload.url.trim().to_string();
        if label.is_empty() {
            return Err("Tên hiển thị không được để trống.".to_string());
        }
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err("Liên kết nguồn phải bắt đầu bằng http:// hoặc https://".to_string());
        }

        let item = CustomSourceLink {
            id: Uuid::new_v4().to_string(),
            label,
            url,
            note: payload.note.trim().to_string(),
            created_at: Utc::now().format("%Y-%m-%d %H:%M").to_string(),
        };

        let snapshot = {
            let mut db = self.db.write().await;
            db.custom_sources.insert(0, item.clone());
            db.clone()
        };
        self.persist_snapshot(&snapshot).await;
        Ok(item)
    }

    pub async fn delete_source(&self, id: &str) -> bool {
        let (removed, snapshot) = {
            let mut db = self.db.write().await;
            let before = db.custom_sources.len();
            db.custom_sources.retain(|s| s.id != id);
            (db.custom_sources.len() != before, db.clone())
        };
        if removed {
            self.persist_snapshot(&snapshot).await;
        }
        removed
    }

    /// Parses either pasted JSON text or fetches a remote JSON feed URL and batch-imports items cleanly.
    pub async fn import_json_feed(
        &self,
        payload: CustomFeedRequest,
    ) -> Result<BatchImportResponse, String> {
        let raw_text = if !payload.raw_json.trim().is_empty() {
            payload.raw_json
        } else {
            let url = payload.url.trim();
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return Err(
                    "Hãy dán chuỗi JSON hoặc nhập URL JSON bắt đầu bằng http:// hoặc https://"
                        .to_string(),
                );
            }
            let resp = self
                .http
                .get(url)
                .send()
                .await
                .map_err(|e| format!("Không gọi được tới URL nguồn: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("URL nguồn trả về lỗi HTTP {}", resp.status()));
            }
            resp.text()
                .await
                .map_err(|e| format!("Lỗi đọc nội dung từ URL nguồn: {e}"))?
        };

        let parsed: serde_json::Value = serde_json::from_str(&raw_text)
            .map_err(|e| format!("Dữ liệu không phải JSON hợp lệ: {e}"))?;

        let array_items = extract_json_items_owned(&parsed).ok_or_else(|| {
            "Không tìm thấy dữ liệu phim trong JSON (hỗ trợ mảng gốc, đối tượng movie+episodes, hoặc items/data/list/results).".to_string()
        })?;

        let default_kind = payload.default_kind.unwrap_or(MediaKind::Movie);
        let mut imported = Vec::new();
        let mut skipped_count = 0usize;

        let snapshot = {
            let mut db = self.db.write().await;
            for entry in array_items.iter().take(60) {
                let Some(movie) = json_value_to_movie(entry, &default_kind) else {
                    skipped_count += 1;
                    continue;
                };
                if let Some(existing) = db
                    .movies
                    .iter_mut()
                    .find(|m| m.title.eq_ignore_ascii_case(&movie.title) && m.year == movie.year)
                {
                    if existing.custom_added
                        && (existing.stream_url.is_empty() || existing.stream_url == DEFAULT_STREAM_URL)
                        && (!movie.stream_url.is_empty() && movie.stream_url != DEFAULT_STREAM_URL
                            || movie.episodes.len() > existing.episodes.len())
                    {
                        existing.stream_url = movie.stream_url.clone();
                        existing.episodes = movie.episodes.clone();
                        existing.kind = movie.kind.clone();
                        imported.push(existing.clone());
                    } else {
                        skipped_count += 1;
                    }
                    continue;
                }
                db.movies.insert(0, movie.clone());
                imported.push(movie);
            }
            db.clone()
        };

        if !imported.is_empty() {
            self.persist_snapshot(&snapshot).await;
        }

        Ok(BatchImportResponse {
            imported_count: imported.len(),
            skipped_count,
            items: imported,
        })
    }
}

fn seed_db() -> CinemaDb {
    let movies = initial_movies();
    let default_watchlist = movies
        .iter()
        .take(3)
        .map(|m| m.id.clone())
        .collect();
    CinemaDb {
        movies,
        watchlist: default_watchlist,
        history: Vec::new(),
        custom_sources: Vec::new(),
    }
}

fn build_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent("NocturneRustCinema/0.1")
        .build()
        .unwrap_or_default()
}

fn write_db_atomic(path: &PathBuf, db: &CinemaDb) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(db).map_err(std::io::Error::other)?;
    fs::write(&tmp, json)?;
    fs::rename(tmp, path)?;
    Ok(())
}

fn non_empty_or(val: String, fallback: &str) -> String {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "film".to_string()
    } else {
        trimmed.chars().take(28).collect()
    }
}

fn extract_json_items_owned(val: &serde_json::Value) -> Option<Vec<serde_json::Value>> {
    if let Some(arr) = val.as_array() {
        return Some(arr.clone());
    }
    let obj = val.as_object()?;
    for key in ["items", "list", "results", "movies", "vod", "data"] {
        if let Some(child) = obj.get(key) {
            if let Some(arr) = child.as_array() {
                return Some(arr.clone());
            }
            if let Some(nested) = child.as_object() {
                for subkey in ["items", "list", "results", "movies"] {
                    if let Some(arr) = nested.get(subkey).and_then(|v| v.as_array()) {
                        return Some(arr.clone());
                    }
                }
                if let Some(single) = merge_movie_and_episodes(nested, obj) {
                    return Some(vec![single]);
                }
            }
        }
    }
    if let Some(single) = merge_movie_and_episodes(obj, obj) {
        return Some(vec![single]);
    }
    None
}

fn merge_movie_and_episodes(
    container: &serde_json::Map<String, serde_json::Value>,
    root: &serde_json::Map<String, serde_json::Value>,
) -> Option<serde_json::Value> {
    if let Some(movie_obj) = container.get("movie").and_then(|v| v.as_object()) {
        let mut merged = movie_obj.clone();
        if !merged.contains_key("episodes") {
            if let Some(eps) = container.get("episodes").or_else(|| root.get("episodes")) {
                merged.insert("episodes".to_string(), eps.clone());
            }
        }
        return Some(serde_json::Value::Object(merged));
    }
    if pick_str(container, &["title", "name", "vod_name"]).is_some() {
        return Some(serde_json::Value::Object(container.clone()));
    }
    None
}

fn pick_str(obj: &serde_json::Map<String, serde_json::Value>, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(s) = obj.get(*k).and_then(|v| v.as_str()) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn normalize_http_url(raw: Option<String>, fallback: &str) -> String {
    match raw {
        Some(s) if s.starts_with("http://") || s.starts_with("https://") || s.starts_with('/') => {
            s
        }
        _ => fallback.to_string(),
    }
}

fn clean_stream_url(raw: Option<String>) -> String {
    let Some(s) = raw else {
        return String::new();
    };
    let candidate = s
        .split('#')
        .next()
        .unwrap_or(&s)
        .rsplit('$')
        .next()
        .unwrap_or(&s)
        .trim()
        .to_string();
    normalize_http_url(Some(candidate), "")
}

fn extract_nested_episodes(
    obj: &serde_json::Map<String, serde_json::Value>,
    fallback_synopsis: &str,
) -> Vec<cinema_shared::Episode> {
    let mut eps = Vec::new();
    let Some(arr) = obj.get("episodes").and_then(|v| v.as_array()) else {
        return eps;
    };

    for item in arr {
        if let Some(ep_obj) = item.as_object() {
            // Shape 1: Ophim/KKPhim style: episodes: [{ server_name, server_data: [{ name, link_m3u8, link_embed }] }]
            if let Some(sdata) = ep_obj.get("server_data").and_then(|v| v.as_array()) {
                for sd in sdata {
                    if let Some(sd_obj) = sd.as_object() {
                        let raw_link = pick_str(
                            sd_obj,
                            &[
                                "link_m3u8",
                                "m3u8",
                                "mp4",
                                "stream_url",
                                "video_url",
                                "link_embed",
                                "embed_url",
                                "url",
                            ],
                        );
                        if let Some(link) = raw_link {
                            let num = (eps.len() + 1) as u32;
                            let ep_name = pick_str(sd_obj, &["name", "title"])
                                .unwrap_or_else(|| format!("Tập {num}"));
                            eps.push(cinema_shared::Episode {
                                number: num,
                                title: ep_name,
                                duration_min: 45,
                                stream_url: clean_stream_url(Some(link)),
                                synopsis: fallback_synopsis.to_string(),
                            });
                        }
                    }
                }
                if !eps.is_empty() {
                    break;
                }
            }

            // Shape 2: Direct episode objects: episodes: [{ title, stream_url/link_m3u8/link_embed }]
            if let Some(link) = pick_str(
                ep_obj,
                &[
                    "stream_url",
                    "link_m3u8",
                    "m3u8",
                    "mp4",
                    "video_url",
                    "link_embed",
                    "embed_url",
                    "url",
                ],
            ) {
                let num = ep_obj
                    .get("number")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as u32)
                    .unwrap_or((eps.len() + 1) as u32);
                let ep_name =
                    pick_str(ep_obj, &["title", "name"]).unwrap_or_else(|| format!("Tập {num}"));
                let syn = pick_str(ep_obj, &["synopsis", "description"])
                    .unwrap_or_else(|| fallback_synopsis.to_string());
                eps.push(cinema_shared::Episode {
                    number: num,
                    title: ep_name,
                    duration_min: ep_obj
                        .get("duration_min")
                        .and_then(|v| v.as_u64())
                        .map(|d| d as u32)
                        .unwrap_or(45),
                    stream_url: clean_stream_url(Some(link)),
                    synopsis: syn,
                });
            }
        }
    }

    eps
}

fn json_value_to_movie(val: &serde_json::Value, default_kind: &MediaKind) -> Option<Movie> {
    let obj = val.as_object()?;
    let title = pick_str(obj, &["title", "name", "vod_name"])?;
    let original_title = pick_str(obj, &["original_title", "origin_name", "vod_en"])
        .unwrap_or_else(|| title.clone());
    let overview = pick_str(
        obj,
        &["overview", "description", "content", "vod_content", "vod_blurb"],
    )
    .unwrap_or_else(|| "Phim nhập từ nguồn JSON tùy chỉnh.".to_string());
    let tagline = pick_str(obj, &["tagline", "sub_title"])
        .unwrap_or_else(|| overview.chars().take(120).collect());

    let year = obj
        .get("year")
        .and_then(|v| {
            v.as_u64()
                .map(|n| n as u16)
                .or_else(|| v.as_str().and_then(|s| s.get(0..4)?.parse::<u16>().ok()))
        })
        .unwrap_or(2026)
        .clamp(1900, 2100);

    let mut kind = match pick_str(obj, &["kind", "type"])
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "series" | "tv" | "bo" => MediaKind::Series,
        "movie" | "single" | "le" => MediaKind::Movie,
        _ => default_kind.clone(),
    };

    let genres: Vec<String> = if let Some(arr) = obj.get("genres").and_then(|v| v.as_array()) {
        arr.iter()
            .filter_map(|v| {
                v.as_str()
                    .map(|s| s.to_string())
                    .or_else(|| v.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
            })
            .collect()
    } else if let Some(cat) = pick_str(obj, &["category", "type_name", "genre"]) {
        cat.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        vec!["Tổng hợp".to_string()]
    };

    let poster_url = normalize_http_url(
        pick_str(obj, &["poster_url", "poster", "thumb_url", "pic", "vod_pic"]),
        DEFAULT_POSTER_PATH,
    );
    let backdrop_url = normalize_http_url(
        pick_str(obj, &["backdrop_url", "backdrop", "thumb_url", "poster_url"]),
        DEFAULT_BACKDROP_PATH,
    );

    let nested_episodes = extract_nested_episodes(obj, &overview);
    let top_stream = pick_str(
        obj,
        &[
            "stream_url",
            "video_url",
            "video_src",
            "media_url",
            "play_url",
            "watch_url",
            "video",
            "stream",
            "hls",
            "hls_url",
            "playlist",
            "link_m3u8",
            "m3u8",
            "mp4",
            "mp4_url",
            "source",
            "src",
            "file",
            "link_embed",
            "embed_url",
            "embed",
            "iframe",
            "player_url",
            "vod_play_url",
            "link",
            "url",
        ],
    );
    let stream_url = if let Some(s) = top_stream {
        clean_stream_url(Some(s))
    } else if let Some(first_ep) = nested_episodes.first() {
        first_ep.stream_url.clone()
    } else {
        String::new()
    };

    if nested_episodes.len() > 1 {
        kind = MediaKind::Series;
    }

    let short_id = Uuid::new_v4().to_string();
    let id = format!("{}-{}", slugify(&title), &short_id[..6]);

    let episodes = if !nested_episodes.is_empty() {
        nested_episodes
    } else if kind == MediaKind::Series {
        vec![cinema_shared::Episode {
            number: 1,
            title: format!("Tập 1: {}", title),
            duration_min: 45,
            stream_url: stream_url.clone(),
            synopsis: overview.clone(),
        }]
    } else {
        Vec::new()
    };

    Some(Movie {
        id,
        title,
        original_title,
        year,
        kind,
        genres: if genres.is_empty() {
            vec!["Tổng hợp".to_string()]
        } else {
            genres
        },
        runtime_min: 95,
        rating: 8.0,
        director: pick_str(obj, &["director", "vod_director"])
            .unwrap_or_else(|| "Nguồn tự nhập".to_string()),
        country: pick_str(obj, &["country", "vod_area"]).unwrap_or_else(|| "Quốc tế".to_string()),
        tagline,
        overview,
        poster_url,
        backdrop_url,
        stream_url,
        featured: false,
        episodes,
        reviews: Vec::new(),
        custom_added: true,
    })
}

