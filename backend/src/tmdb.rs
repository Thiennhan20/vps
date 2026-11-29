use cinema_shared::{MediaKind, Movie, TmdbSearchItem, TmdbSearchResponse};
use serde::Deserialize;
use tracing::warn;

use crate::{
    seed::{DEFAULT_BACKDROP_PATH, DEFAULT_POSTER_PATH, DEFAULT_STREAM_URL},
    store::{slugify, AppState},
};

#[derive(Debug, Deserialize)]
struct TmdbMultiResponse {
    #[serde(default)]
    results: Vec<TmdbRawEntry>,
}

#[derive(Debug, Deserialize)]
struct TmdbRawEntry {
    id: u64,
    media_type: Option<String>,
    title: Option<String>,
    name: Option<String>,
    original_title: Option<String>,
    original_name: Option<String>,
    overview: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    vote_average: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct TmdbDetailRaw {
    #[allow(dead_code)]
    id: u64,
    title: Option<String>,
    name: Option<String>,
    original_title: Option<String>,
    original_name: Option<String>,
    overview: Option<String>,
    tagline: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    runtime: Option<u32>,
    vote_average: Option<f32>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    #[serde(default)]
    genres: Vec<TmdbGenre>,
    #[serde(default)]
    production_countries: Vec<TmdbCountry>,
    number_of_episodes: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct TmdbGenre {
    name: String,
}

#[derive(Debug, Deserialize)]
struct TmdbCountry {
    name: String,
}

pub fn tmdb_api_key() -> Option<String> {
    std::env::var("TMDB_API_KEY")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn is_tmdb_configured() -> bool {
    tmdb_api_key().is_some()
}

/// Searches live TMDB when `TMDB_API_KEY` is configured, falling back seamlessly to the local archive.
pub async fn search_catalog_or_tmdb(state: &AppState, query: &str) -> TmdbSearchResponse {
    let q = query.trim();
    if let Some(key) = tmdb_api_key() {
        let search_q = if q.is_empty() { "noir cinema" } else { q };
        let url = format!(
            "https://api.themoviedb.org/3/search/multi?api_key={}&language=vi-VN&include_adult=false&query={}",
            key,
            urlencoding_simple(search_q)
        );
        match state.http.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(parsed) = resp.json::<TmdbMultiResponse>().await {
                    let existing = state.db.read().await;
                    let mut items = Vec::new();
                    for raw in parsed.results.into_iter().take(12) {
                        let kind = match raw.media_type.as_deref() {
                            Some("tv") => MediaKind::Series,
                            Some("movie") => MediaKind::Movie,
                            _ => continue,
                        };
                        let title = raw
                            .title
                            .or(raw.name)
                            .unwrap_or_else(|| "Không rõ nhan đề".to_string());
                        let original = raw
                            .original_title
                            .or(raw.original_name)
                            .unwrap_or_else(|| title.clone());
                        let date_str = raw.release_date.or(raw.first_air_date).unwrap_or_default();
                        let year = parse_year(&date_str).unwrap_or(2024);
                        let poster = raw
                            .poster_path
                            .map(|p| format!("https://image.tmdb.org/t/p/w780{p}"))
                            .unwrap_or_else(|| DEFAULT_POSTER_PATH.to_string());
                        let backdrop = raw
                            .backdrop_path
                            .map(|p| format!("https://image.tmdb.org/t/p/w1280{p}"))
                            .unwrap_or_else(|| poster.clone());
                        let already_in_catalog = existing
                            .movies
                            .iter()
                            .any(|m| m.title.eq_ignore_ascii_case(&title) && m.year == year);

                        items.push(TmdbSearchItem {
                            tmdb_id: raw.id,
                            title,
                            original_title: original,
                            kind,
                            year,
                            rating: ((raw.vote_average.unwrap_or(7.5) * 10.0).round()) / 10.0,
                            overview: raw
                                .overview
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or_else(|| "Thông tin phim được đồng bộ từ kho TMDB.".to_string()),
                            poster_url: poster,
                            backdrop_url: backdrop,
                            already_in_catalog,
                        });
                    }
                    return TmdbSearchResponse {
                        source: "tmdb-live".to_string(),
                        items,
                    };
                }
            }
            Ok(resp) => {
                warn!(status = %resp.status(), "TMDB search returned non-200 status, falling back to curated archive");
            }
            Err(err) => {
                warn!(error = %err, "TMDB search request failed, falling back to curated archive");
            }
        }
    }

    search_curated_archive(state, q).await
}

/// Imports a movie or series either from TMDB or from the built-in extended cinema archive.
pub async fn import_movie(
    state: &AppState,
    tmdb_id: u64,
    kind: MediaKind,
) -> Result<Movie, String> {
    if let Some(key) = tmdb_api_key() {
        let kind_seg = match kind {
            MediaKind::Movie => "movie",
            MediaKind::Series => "tv",
        };
        let url = format!(
            "https://api.themoviedb.org/3/{kind_seg}/{tmdb_id}?api_key={key}&language=vi-VN"
        );
        if let Ok(resp) = state.http.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(detail) = resp.json::<TmdbDetailRaw>().await {
                    let title = detail
                        .title
                        .or(detail.name)
                        .unwrap_or_else(|| format!("TMDB #{tmdb_id}"));
                    let original_title = detail
                        .original_title
                        .or(detail.original_name)
                        .unwrap_or_else(|| title.clone());
                    let year = parse_year(
                        detail
                            .release_date
                            .as_deref()
                            .or(detail.first_air_date.as_deref())
                            .unwrap_or(""),
                    )
                    .unwrap_or(2024);
                    let poster = detail
                        .poster_path
                        .map(|p| format!("https://image.tmdb.org/t/p/w780{p}"))
                        .unwrap_or_else(|| DEFAULT_POSTER_PATH.to_string());
                    let backdrop = detail
                        .backdrop_path
                        .map(|p| format!("https://image.tmdb.org/t/p/w1280{p}"))
                        .unwrap_or_else(|| DEFAULT_BACKDROP_PATH.to_string());
                    let genres: Vec<String> = if detail.genres.is_empty() {
                        vec!["Điện ảnh".to_string()]
                    } else {
                        detail.genres.into_iter().map(|g| g.name).collect()
                    };
                    let country = detail
                        .production_countries
                        .first()
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "Quốc tế".to_string());
                    let ep_count = detail.number_of_episodes.unwrap_or(1).clamp(1, 3);
                    let overview = detail
                        .overview
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| "Phim nhập từ kho TMDB kèm bản phát mở thử nghiệm.".to_string());
                    let episodes = if kind == MediaKind::Series {
                        (1..=ep_count)
                            .map(|n| cinema_shared::Episode {
                                number: n,
                                title: format!("Tập {n}: {}", title),
                                duration_min: 44,
                                stream_url: DEFAULT_STREAM_URL.to_string(),
                                synopsis: overview.clone(),
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };

                    let movie = Movie {
                        id: format!("tmdb-{tmdb_id}-{}", slugify(&title)),
                        title,
                        original_title,
                        year,
                        kind,
                        genres,
                        runtime_min: detail.runtime.unwrap_or(114).max(1),
                        rating: ((detail.vote_average.unwrap_or(7.8) * 10.0).round()) / 10.0,
                        director: "TMDB Curated".to_string(),
                        country,
                        tagline: detail
                            .tagline
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or_else(|| "Đồng bộ từ kho dữ liệu TMDB.".to_string()),
                        overview,
                        poster_url: poster,
                        backdrop_url: backdrop,
                        stream_url: DEFAULT_STREAM_URL.to_string(),
                        featured: false,
                        episodes,
                        reviews: Vec::new(),
                        custom_added: true,
                    };
                    return Ok(state.insert_imported_movie(movie).await);
                }
            }
        }
    }

    let archive = curated_archive_entries();
    let Some(entry) = archive.into_iter().find(|e| e.tmdb_id == tmdb_id) else {
        return Err(format!("Không tìm thấy bản ghi #{tmdb_id} trong kho mở rộng."));
    };

    let movie = Movie {
        id: format!("arc-{}-{}", entry.tmdb_id, slugify(&entry.title)),
        title: entry.title,
        original_title: entry.original_title,
        year: entry.year,
        kind: entry.kind.clone(),
        genres: entry.genres,
        runtime_min: entry.runtime_min,
        rating: entry.rating,
        director: entry.director,
        country: entry.country,
        tagline: entry.tagline,
        overview: entry.overview,
        poster_url: entry.poster_url,
        backdrop_url: entry.backdrop_url,
        stream_url: entry.stream_url.clone(),
        featured: false,
        episodes: if entry.kind == MediaKind::Series {
            vec![
                cinema_shared::Episode {
                    number: 1,
                    title: "Tập 1: Tiếng vọng hành lang".to_string(),
                    duration_min: 48,
                    stream_url: entry.stream_url.clone(),
                    synopsis: "Cuộc gặp bất ngờ lúc nửa đêm mở ra hồ sơ lưu trữ cũ.".to_string(),
                },
                cinema_shared::Episode {
                    number: 2,
                    title: "Tập 2: Đường ray ven vịnh".to_string(),
                    duration_min: 52,
                    stream_url: DEFAULT_STREAM_URL.to_string(),
                    synopsis: "Manh mối từ cuốn băng 35mm dẫn ra bến phà cuối ngày.".to_string(),
                },
            ]
        } else {
            Vec::new()
        },
        reviews: Vec::new(),
        custom_added: true,
    };
    Ok(state.insert_imported_movie(movie).await)
}

async fn search_curated_archive(state: &AppState, q: &str) -> TmdbSearchResponse {
    let existing = state.db.read().await;
    let q_lower = q.to_lowercase();
    let items = curated_archive_entries()
        .into_iter()
        .filter(|entry| {
            q_lower.is_empty()
                || entry.title.to_lowercase().contains(&q_lower)
                || entry.original_title.to_lowercase().contains(&q_lower)
                || entry.director.to_lowercase().contains(&q_lower)
                || entry.overview.to_lowercase().contains(&q_lower)
        })
        .map(|entry| {
            let already_in_catalog = existing
                .movies
                .iter()
                .any(|m| m.title.eq_ignore_ascii_case(&entry.title) && m.year == entry.year);
            TmdbSearchItem {
                tmdb_id: entry.tmdb_id,
                title: entry.title,
                original_title: entry.original_title,
                kind: entry.kind,
                year: entry.year,
                rating: entry.rating,
                overview: entry.overview,
                poster_url: entry.poster_url,
                backdrop_url: entry.backdrop_url,
                already_in_catalog,
            }
        })
        .collect();

    TmdbSearchResponse {
        source: "curated-archive".to_string(),
        items,
    }
}

struct ArchiveSeed {
    tmdb_id: u64,
    title: String,
    original_title: String,
    kind: MediaKind,
    year: u16,
    runtime_min: u32,
    rating: f32,
    director: String,
    country: String,
    genres: Vec<String>,
    tagline: String,
    overview: String,
    poster_url: String,
    backdrop_url: String,
    stream_url: String,
}

fn curated_archive_entries() -> Vec<ArchiveSeed> {
    vec![
        ArchiveSeed {
            tmdb_id: 90101,
            title: "Bức Thư Từ Phòng Chiếu Số 4".to_string(),
            original_title: "Letter from Booth Four".to_string(),
            kind: MediaKind::Movie,
            year: 2025,
            runtime_min: 112,
            rating: 8.6,
            director: "Trần Khải Minh".to_string(),
            country: "Việt Nam".to_string(),
            genres: vec!["Chính kịch".to_string(), "Hoài niệm".to_string()],
            tagline: "Mỗi cuộn phim nhựa còn lại là một lời hẹn chưa kịp gửi.".to_string(),
            overview: "Trong tuần cuối cùng trước khi rạp chiếu bóng cũ đóng cửa cải tạo, người kỹ thuật viên trẻ phát hiện ba hộp phim chưa từng công chiếu kèm nhật ký viết tay của thế hệ trước.".to_string(),
            poster_url: DEFAULT_POSTER_PATH.to_string(),
            backdrop_url: DEFAULT_BACKDROP_PATH.to_string(),
            stream_url: "/static/media/sintel-trailer.mp4".to_string(),
        },
        ArchiveSeed {
            tmdb_id: 90102,
            title: "Biên Niên Ký Đèn Hải Đăng".to_string(),
            original_title: "Chronicles of the Sea Beacon".to_string(),
            kind: MediaKind::Series,
            year: 2024,
            runtime_min: 50,
            rating: 8.8,
            director: "Hanna Lindqvist".to_string(),
            country: "Na Uy".to_string(),
            genres: vec!["Bí ẩn".to_string(), "Tâm lý".to_string()],
            tagline: "Ánh đèn quét qua mặt biển lạnh giữ lại những tín hiệu radio bị lãng quên.".to_string(),
            overview: "Loạt phim nhiều tập xoay quanh trạm khí tượng hải đảo nơi các bản ghi âm tần số ngắn từ thập niên 1980 bỗng vang lên trở lại đúng mỗi đêm sương dày.".to_string(),
            poster_url: DEFAULT_BACKDROP_PATH.to_string(),
            backdrop_url: DEFAULT_POSTER_PATH.to_string(),
            stream_url: "/static/media/bunny-clip.mp4".to_string(),
        },
        ArchiveSeed {
            tmdb_id: 90103,
            title: "Hòa Tấu Sân Ga Chiều Mưa".to_string(),
            original_title: "Platform Concerto".to_string(),
            kind: MediaKind::Movie,
            year: 2026,
            runtime_min: 98,
            rating: 8.4,
            director: "Sato Haruka".to_string(),
            country: "Nhật Bản".to_string(),
            genres: vec!["Âm nhạc".to_string(), "Lãng mạn".to_string()],
            tagline: "Một bản cello lỡ nhịp khiến hai chuyến tàu rẽ về cùng một ga.".to_string(),
            overview: "Nghệ sĩ vĩ cầm lưu diễn và kỹ sư âm thanh thu âm tiếng ồn đô thị cùng hợp tác ghi lại album cuối mùa thu dọc tuyến đường sắt ven biển.".to_string(),
            poster_url: DEFAULT_POSTER_PATH.to_string(),
            backdrop_url: DEFAULT_BACKDROP_PATH.to_string(),
            stream_url: "/static/media/flower-cc0.mp4".to_string(),
        },
    ]
}

fn parse_year(s: &str) -> Option<u16> {
    s.get(0..4).and_then(|y| y.parse::<u16>().ok())
}

fn urlencoding_simple(input: &str) -> String {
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

