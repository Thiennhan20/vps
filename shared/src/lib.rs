use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Movie,
    Series,
}

impl MediaKind {
    pub fn label_vi(&self) -> &'static str {
        match self {
            MediaKind::Movie => "Phim lẻ",
            MediaKind::Series => "Phim bộ",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Episode {
    pub number: u32,
    pub title: String,
    pub duration_min: u32,
    pub stream_url: String,
    pub synopsis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: String,
    pub author: String,
    pub rating: u8,
    pub comment: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Movie {
    pub id: String,
    pub title: String,
    pub original_title: String,
    pub year: u16,
    pub kind: MediaKind,
    pub genres: Vec<String>,
    pub runtime_min: u32,
    pub rating: f32,
    pub director: String,
    pub country: String,
    pub tagline: String,
    pub overview: String,
    pub poster_url: String,
    pub backdrop_url: String,
    pub stream_url: String,
    pub featured: bool,
    pub episodes: Vec<Episode>,
    pub reviews: Vec<Review>,
    #[serde(default)]
    pub custom_added: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchHistoryEntry {
    pub movie_id: String,
    pub title: String,
    pub poster_url: String,
    pub kind: MediaKind,
    pub episode_number: Option<u32>,
    pub position_sec: f64,
    pub duration_sec: f64,
    pub sub_mode: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovieDetailResponse {
    pub movie: Movie,
    pub in_watchlist: bool,
    pub history: Option<WatchHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogResponse {
    pub items: Vec<Movie>,
    pub genres: Vec<String>,
    pub watchlist_ids: Vec<String>,
    pub history: Vec<WatchHistoryEntry>,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMoviePayload {
    pub title: String,
    #[serde(default)]
    pub original_title: String,
    pub year: u16,
    pub kind: MediaKind,
    pub genres: Vec<String>,
    pub runtime_min: u32,
    #[serde(default)]
    pub director: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub tagline: String,
    pub overview: String,
    #[serde(default)]
    pub poster_url: String,
    #[serde(default)]
    pub backdrop_url: String,
    #[serde(default)]
    pub stream_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateReviewPayload {
    pub author: String,
    pub rating: u8,
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveHistoryPayload {
    pub movie_id: String,
    pub episode_number: Option<u32>,
    pub position_sec: f64,
    pub duration_sec: f64,
    #[serde(default = "default_sub_mode")]
    pub sub_mode: String,
}

fn default_sub_mode() -> String {
    "both".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenreCount {
    pub genre: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsResponse {
    pub total_titles: usize,
    pub movies_count: usize,
    pub series_count: usize,
    pub total_episodes: usize,
    pub total_reviews: usize,
    pub watchlist_count: usize,
    pub history_count: usize,
    pub top_genres: Vec<GenreCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub service: String,
    pub port: u16,
    pub uptime_sec: u64,
    pub total_titles: usize,
    pub tmdb_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbSearchItem {
    pub tmdb_id: u64,
    pub title: String,
    pub original_title: String,
    pub kind: MediaKind,
    pub year: u16,
    pub rating: f32,
    pub overview: String,
    pub poster_url: String,
    pub backdrop_url: String,
    pub already_in_catalog: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbSearchResponse {
    pub source: String,
    pub items: Vec<TmdbSearchItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSourceLink {
    pub id: String,
    pub label: String,
    pub url: String,
    #[serde(default)]
    pub note: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSourceLinkPayload {
    pub label: String,
    pub url: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomFeedRequest {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub raw_json: String,
    pub default_kind: Option<MediaKind>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchImportResponse {
    pub imported_count: usize,
    pub skipped_count: usize,
    pub items: Vec<Movie>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStreamPayload {
    pub stream_url: String,
    #[serde(default)]
    pub episode_number: Option<u32>,
}

