pub mod routes;
pub mod seed;
pub mod store;
pub mod tmdb;

#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use cinema_shared::{
        CatalogResponse, CreateMoviePayload, CreateReviewPayload, HealthResponse, MediaKind, Movie,
        MovieDetailResponse, SaveHistoryPayload, TmdbSearchResponse, WatchHistoryEntry,
    };
    use http_body_util::BodyExt;
    use serde_json::Value;
    use tower::ServiceExt;

    use crate::{routes::build_router, store::AppState};

    async fn json_body<T: serde::de::DeserializeOwned>(resp: axum::response::Response) -> T {
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn health_and_catalog_filters_work() {
        let state = AppState::new_in_memory(3031);
        let app = build_router(state);

        let health_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health_resp.status(), StatusCode::OK);
        let health: HealthResponse = json_body(health_resp).await;
        assert!(health.ok);
        assert_eq!(health.port, 3031);
        assert!(health.total_titles >= 8);

        let series_resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/movies?kind=series")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(series_resp.status(), StatusCode::OK);
        let catalog: CatalogResponse = json_body(series_resp).await;
        assert!(!catalog.items.is_empty());
        assert!(catalog.items.iter().all(|m| m.kind == MediaKind::Series));
    }

    #[tokio::test]
    async fn watchlist_history_review_and_crud_lifecycle() {
        let state = AppState::new_in_memory(3031);
        let app = build_router(state);

        // Create movie
        let create_payload = CreateMoviePayload {
            title: "Đêm Sân Ga Mưa".to_string(),
            original_title: "Rainy Station Night".to_string(),
            year: 2026,
            kind: MediaKind::Movie,
            genres: vec!["Tâm lý".to_string()],
            runtime_min: 104,
            director: "Lê Quang Huy".to_string(),
            country: "Việt Nam".to_string(),
            tagline: "Chuyến tàu cuối cùng luôn chờ một người.".to_string(),
            overview: "Hai người xa lạ trú mưa tại nhà ga ven biển suốt một đêm.".to_string(),
            poster_url: String::new(),
            backdrop_url: String::new(),
            stream_url: String::new(),
        };

        let create_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/movies")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&create_payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_resp.status(), StatusCode::CREATED);
        let created: Movie = json_body(create_resp).await;
        assert_eq!(created.title, "Đêm Sân Ga Mưa");
        assert!(created.custom_added);

        // Toggle watchlist on -> off -> on
        let toggle_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/watchlist/{}", created.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(toggle_resp.status(), StatusCode::OK);
        let toggle_json: Value = json_body(toggle_resp).await;
        assert_eq!(toggle_json["in_watchlist"], Value::Bool(true));

        // Save history
        let hist_payload = SaveHistoryPayload {
            movie_id: created.id.clone(),
            episode_number: None,
            position_sec: 142.5,
            duration_sec: 596.0,
            sub_mode: "both".to_string(),
        };
        let hist_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/history")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&hist_payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(hist_resp.status(), StatusCode::OK);
        let hist: WatchHistoryEntry = json_body(hist_resp).await;
        assert!((hist.position_sec - 142.5).abs() < 0.01);

        // Add review
        let rev_payload = CreateReviewPayload {
            author: "Ngọc Anh".to_string(),
            rating: 5,
            comment: "Ánh sáng và nhịp dựng rất điện ảnh.".to_string(),
        };
        let rev_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/movies/{}/reviews", created.id))
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&rev_payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(rev_resp.status(), StatusCode::CREATED);
        let updated: Movie = json_body(rev_resp).await;
        assert_eq!(updated.reviews.len(), 1);

        // Check detail endpoint + subtitles
        let detail_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/movies/{}", created.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let detail: MovieDetailResponse = json_body(detail_resp).await;
        assert!(detail.in_watchlist);
        assert!(detail.history.is_some());

        let vtt_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/subtitles/{}?mode=vi", created.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(vtt_resp.status(), StatusCode::OK);
        let vtt_bytes = vtt_resp.into_body().collect().await.unwrap().to_bytes();
        let vtt_text = String::from_utf8(vtt_bytes.to_vec()).unwrap();
        assert!(vtt_text.starts_with("WEBVTT"));

        // Delete movie
        let del_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/movies/{}", created.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_resp.status(), StatusCode::NO_CONTENT);

        // TMDB/archive search works without external key
        let tmdb_resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/tmdb/search?q=Ph%C3%B2ng")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let tmdb: TmdbSearchResponse = json_body(tmdb_resp).await;
        assert!(!tmdb.items.is_empty());
    }
}

