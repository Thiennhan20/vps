use cinema_shared::{Episode, MediaKind, Movie, Review};

pub const DEFAULT_POSTER_PATH: &str =
    "/static/images/jinan-grand-theater-20150520-rm-170343-1920.jpg";
pub const DEFAULT_BACKDROP_PATH: &str =
    "/static/images/la-fenice-opera-house-from-the-stage-1920.jpg";
pub const DEFAULT_STREAM_URL: &str =
    "/static/media/sintel-trailer.mp4";

/// Returns the curated catalog loaded cleanly on first boot with real open-license video streams.
pub fn initial_movies() -> Vec<Movie> {
    vec![
        Movie {
            id: "dem-o-nha-hat-lon".to_string(),
            title: "Đêm Ở Nhà Hát Lớn".to_string(),
            original_title: "La Fenice Nocturne".to_string(),
            year: 2026,
            kind: MediaKind::Movie,
            genres: vec!["Chính kịch".to_string(), "Âm nhạc".to_string()],
            runtime_min: 138,
            rating: 9.1,
            director: "Matteo Bellini".to_string(),
            country: "Ý".to_string(),
            tagline: "Khi màn nhung hạ xuống, bản tổng phổ thất lạc mới bắt đầu vang lên.".to_string(),
            overview: "Trước đêm tái khánh thành nhà hát cổ bên kênh đào Venice, người chỉ huy dàn nhạc trẻ tình cờ phát hiện bốn trang ký âm viết tay giấu sau cánh gà tầng ba.".to_string(),
            poster_url: "/static/images/la-fenice-opera-house-from-the-stage-1920.jpg".to_string(),
            backdrop_url: "/static/images/la-fenice-opera-house-from-the-stage-1920.jpg".to_string(),
            stream_url: "/static/media/sintel-trailer.mp4".to_string(),
            featured: true,
            episodes: Vec::new(),
            reviews: vec![
                Review {
                    id: "rev-fenice-1".to_string(),
                    author: "Minh Quân".to_string(),
                    rating: 5,
                    comment: "Âm thanh phòng hòa nhạc và nhịp cắt dựng chuyển cảnh rất đằm.".to_string(),
                    created_at: "2026-11-18 21:10".to_string(),
                },
                Review {
                    id: "rev-fenice-2".to_string(),
                    author: "Claire Vũ".to_string(),
                    rating: 5,
                    comment: "Gam màu hổ phách tối cực hợp không khí rạp đêm.".to_string(),
                    created_at: "2026-11-22 19:45".to_string(),
                },
            ],
            custom_added: false,
        },
        Movie {
            id: "duoi-giai-ngan-ha".to_string(),
            title: "Dưới Dải Ngân Hà Perseids".to_string(),
            original_title: "Under the Perseids Ridge".to_string(),
            year: 2025,
            kind: MediaKind::Movie,
            genres: vec!["Viễn tưởng".to_string(), "Phiêu lưu".to_string()],
            runtime_min: 124,
            rating: 8.9,
            director: "Giles Laurent".to_string(),
            country: "Thụy Sĩ".to_string(),
            tagline: "Một tín hiệu vô tuyến lặp lại sau đúng ba mươi ba năm trên đỉnh núi đá.".to_string(),
            overview: "Hai nhà thiên văn học cắm trại qua mùa mưa sao băng tháng Tám để giải mã chuỗi tọa độ phát ra từ đài quan trắc bị bỏ hoang.".to_string(),
            poster_url: "/static/images/018-human-looking-at-the-stars-during-perseids-with-the-milk-1920.jpg".to_string(),
            backdrop_url: "/static/images/018-human-looking-at-the-stars-during-perseids-with-the-milk-1920.jpg".to_string(),
            stream_url: "/static/media/sintel-trailer.mp4".to_string(),
            featured: true,
            episodes: Vec::new(),
            reviews: vec![
                Review {
                    id: "rev-perseids-1".to_string(),
                    author: "Hoàng Hải".to_string(),
                    rating: 5,
                    comment: "Phần thoại ít nhưng cảnh bầu trời đêm giữ nhịp căng thẳng từ đầu đến cuối.".to_string(),
                    created_at: "2026-11-14 23:05".to_string(),
                },
            ],
            custom_added: false,
        },
        Movie {
            id: "chuyen-tau-cau-da".to_string(),
            title: "Chuyến Tàu Qua Cầu Đá".to_string(),
            original_title: "The Viaduct Express".to_string(),
            year: 2024,
            kind: MediaKind::Series,
            genres: vec!["Bí ẩn".to_string(), "Lịch sử".to_string()],
            runtime_min: 48,
            rating: 8.8,
            director: "Ewan McAllister".to_string(),
            country: "Scotland".to_string(),
            tagline: "Mười chín nhịp cầu đá nối hai bờ sương mù và một toa tàu không có trong lịch trình.".to_string(),
            overview: "Loạt phim trinh thám theo chân một nhà báo điều tra chuyến tàu hơi nước chạy tuyến cao nguyên vào lúc sương giăng kín thung lũng.".to_string(),
            poster_url: "/static/images/jacobite-on-glenfinnan-viaduct-2-20211024-1920.jpg".to_string(),
            backdrop_url: "/static/images/jacobite-on-glenfinnan-viaduct-2-20211024-1920.jpg".to_string(),
            stream_url: "/static/media/bunny-clip.mp4".to_string(),
            featured: true,
            episodes: vec![
                Episode {
                    number: 1,
                    title: "Tập 1: Toa cuối không đánh số".to_string(),
                    duration_min: 48,
                    stream_url: "/static/media/bunny-clip.mp4".to_string(),
                    synopsis: "Hành khách ghế 14 biến mất ngay khi đoàn tàu đi qua nhịp cầu đá thứ chín.".to_string(),
                },
                Episode {
                    number: 2,
                    title: "Tập 2: Trạm bẻ ghi số 7".to_string(),
                    duration_min: 51,
                    stream_url: "/static/media/flower-cc0.mp4".to_string(),
                    synopsis: "Cuốn sổ trực ban năm 1978 hé lộ lý do chuyến tàu luôn giảm tốc ở hẻm núi.".to_string(),
                },
                Episode {
                    number: 3,
                    title: "Tập 3: Sương tan ở Glenfinnan".to_string(),
                    duration_min: 54,
                    stream_url: "/static/media/sintel-trailer.mp4".to_string(),
                    synopsis: "Mảnh vé đồng cũ khớp với bức điện tín cuối cùng gửi về ga trung tâm.".to_string(),
                },
            ],
            reviews: vec![
                Review {
                    id: "rev-viaduct-1".to_string(),
                    author: "Bảo Trâm".to_string(),
                    rating: 5,
                    comment: "Xem liền ba tập một mạch, tiếng đầu máy hơi nước rất chân thực.".to_string(),
                    created_at: "2026-11-12 20:30".to_string(),
                },
            ],
            custom_added: false,
        },
        Movie {
            id: "den-duong-gio-xanh".to_string(),
            title: "Phố Cũ Giờ Chạng Vạng".to_string(),
            original_title: "Blue Hour Street".to_string(),
            year: 2025,
            kind: MediaKind::Movie,
            genres: vec!["Hình sự".to_string(), "Tâm lý".to_string()],
            runtime_min: 116,
            rating: 8.6,
            director: "Piotr Kowalski".to_string(),
            country: "Hungary".to_string(),
            tagline: "Mọi manh mối đều hiện rõ trong hai mươi phút đèn đường vừa bật sáng.".to_string(),
            overview: "Một thợ sửa đồng hồ ban đêm tại khu phố lát đá vô tình trở thành nhân chứng duy nhất của vụ trao đổi chiếc vali bị đánh tráo.".to_string(),
            poster_url: "/static/images/esztergom-by-night-01-simor-janos-utca-1920.jpg".to_string(),
            backdrop_url: "/static/images/esztergom-by-night-01-simor-janos-utca-1920.jpg".to_string(),
            stream_url: "/static/media/flower-cc0.mp4".to_string(),
            featured: false,
            episodes: Vec::new(),
            reviews: vec![
                Review {
                    id: "rev-blue-1".to_string(),
                    author: "Đức Thịnh".to_string(),
                    rating: 4,
                    comment: "Không khí noir châu Âu đặc quánh, rất hợp màn hình tối.".to_string(),
                    created_at: "2026-11-10 22:00".to_string(),
                },
            ],
            custom_added: false,
        },
        Movie {
            id: "thu-vien-vom-go".to_string(),
            title: "Kho Lưu Trữ Vòm Gỗ".to_string(),
            original_title: "Timber Arch Archive".to_string(),
            year: 2026,
            kind: MediaKind::Series,
            genres: vec!["Bí ẩn".to_string(), "Chính kịch".to_string()],
            runtime_min: 46,
            rating: 8.7,
            director: "Ralf Weber".to_string(),
            country: "Đức".to_string(),
            tagline: "Tầng sách không có trên sơ đồ lưu giữ các cuộn băng ghi âm thất lạc.".to_string(),
            overview: "Nhóm phục chế văn bản cổ giải mã chuỗi ký hiệu viết bằng mực đồng trên lề những tập kịch bản điện ảnh thế kỷ trước.".to_string(),
            poster_url: "/static/images/13-11-02-olb-by-ralfr-03-1920.jpg".to_string(),
            backdrop_url: "/static/images/13-11-02-olb-by-ralfr-03-1920.jpg".to_string(),
            stream_url: "/static/media/bunny-clip.mp4".to_string(),
            featured: false,
            episodes: vec![
                Episode {
                    number: 1,
                    title: "Tập 1: Mục lục không số trang".to_string(),
                    duration_min: 46,
                    stream_url: "/static/media/bunny-clip.mp4".to_string(),
                    synopsis: "Chiếc chìa khóa đồng mở ngăn kéo khóa kép phía sau vòm sách phía Đông.".to_string(),
                },
                Episode {
                    number: 2,
                    title: "Tập 2: Chú thích bên lề".to_string(),
                    duration_min: 49,
                    stream_url: "/static/media/bunny-clip.mp4".to_string(),
                    synopsis: "Nét chữ của ba vị giám tuyển khác nhau trỏ về cùng một rạp chiếu bóng ngoại ô.".to_string(),
                },
            ],
            reviews: Vec::new(),
            custom_added: false,
        },
        Movie {
            id: "ben-cang-hoang-hon".to_string(),
            title: "Bến Cảng Giờ Thủy Triều".to_string(),
            original_title: "Conwy Dusk Harbor".to_string(),
            year: 2024,
            kind: MediaKind::Movie,
            genres: vec!["Chính kịch".to_string(), "Lãng mạn".to_string()],
            runtime_min: 109,
            rating: 8.5,
            director: "Morgan Davies".to_string(),
            country: "Anh".to_string(),
            tagline: "Thủy triều xuống để lộ con đường đá chỉ đi qua được một lần trong ngày.".to_string(),
            overview: "Người thợ đóng tàu gỗ trở về thị trấn cửa sông vào đúng mùa đông cuối cùng trước khi xưởng thuyền đóng cửa.".to_string(),
            poster_url: "/static/images/conwy-estuary-at-dusk-geograph-org-uk-4556293-1920.jpg".to_string(),
            backdrop_url: "/static/images/conwy-estuary-at-dusk-geograph-org-uk-4556293-1920.jpg".to_string(),
            stream_url: "/static/media/flower-cc0.mp4".to_string(),
            featured: false,
            episodes: Vec::new(),
            reviews: Vec::new(),
            custom_added: false,
        },
        Movie {
            id: "ba-ban-dap-duong-cam".to_string(),
            title: "Ba Bàn Đạp Dương Cầm".to_string(),
            original_title: "Brass Pedals".to_string(),
            year: 2025,
            kind: MediaKind::Movie,
            genres: vec!["Âm nhạc".to_string(), "Tâm lý".to_string()],
            runtime_min: 118,
            rating: 8.7,
            director: "Trần Nhật Nam".to_string(),
            country: "Việt Nam".to_string(),
            tagline: "Một vết xước nhỏ trên dây đàn giữ lại toàn bộ ký ức của người nghệ sĩ.".to_string(),
            overview: "Cuộc đối thoại kéo dài suốt đêm trước buổi độc tấu giữa người lên dây đàn khiếm thị và nữ nghệ sĩ dương cầm sắp giải nghệ.".to_string(),
            poster_url: "/static/images/steinway-grand-piano-pedals-1920.jpg".to_string(),
            backdrop_url: "/static/images/steinway-grand-piano-pedals-1920.jpg".to_string(),
            stream_url: "/static/media/bunny-clip.mp4".to_string(),
            featured: false,
            episodes: Vec::new(),
            reviews: Vec::new(),
            custom_added: false,
        },
        Movie {
            id: "nha-hat-thien-tan".to_string(),
            title: "Giao Hưởng Phòng Vòm".to_string(),
            original_title: "Grand Hall Resonance".to_string(),
            year: 2025,
            kind: MediaKind::Series,
            genres: vec!["Âm nhạc".to_string(), "Tài liệu".to_string()],
            runtime_min: 44,
            rating: 8.4,
            director: "Lâm Khải Phong".to_string(),
            country: "Trung Quốc".to_string(),
            tagline: "Âm vang kéo dài đúng bốn giây tạo nên kiến trúc vô hình của khán phòng.".to_string(),
            overview: "Hành trình thiết kế, thử âm và buổi tổng duyệt mở màn của các kỹ sư âm học tại năm nhà hát đương đại châu Á.".to_string(),
            poster_url: "/static/images/tianjin-grand-theater-concert-hall-1920.jpg".to_string(),
            backdrop_url: "/static/images/tianjin-grand-theater-concert-hall-1920.jpg".to_string(),
            stream_url: "/static/media/sintel-trailer.mp4".to_string(),
            featured: false,
            episodes: vec![
                Episode {
                    number: 1,
                    title: "Tập 1: Độ vang bốn giây".to_string(),
                    duration_min: 44,
                    stream_url: "/static/media/sintel-trailer.mp4".to_string(),
                    synopsis: "Đo kiểm phản xạ âm trên từng hàng ghế ban công trước giờ mở cửa.".to_string(),
                },
                Episode {
                    number: 2,
                    title: "Tập 2: Gỗ thông và kính".to_string(),
                    duration_min: 47,
                    stream_url: "/static/media/flower-cc0.mp4".to_string(),
                    synopsis: "Chọn vật liệu tiêu âm tự nhiên cho buổi thu âm trực tiếp đầu tiên.".to_string(),
                },
            ],
            reviews: Vec::new(),
            custom_added: false,
        },
        Movie {
            id: "song-suong-binh-minh".to_string(),
            title: "Bến Sông Sương Sớm".to_string(),
            original_title: "Mist Over Desna".to_string(),
            year: 2023,
            kind: MediaKind::Movie,
            genres: vec!["Tâm lý".to_string(), "Tài liệu".to_string()],
            runtime_min: 96,
            rating: 8.3,
            director: "Olena Kovalenko".to_string(),
            country: "Ukraina".to_string(),
            tagline: "Mặt nước tĩnh lặng phản chiếu ký ức của cả một vùng đồng bằng.".to_string(),
            overview: "Bốn mùa trôi qua dọc khúc sông phủ sương sớm qua góc nhìn chậm rãi của gia đình giữ trạm đo mực nước.".to_string(),
            poster_url: "/static/images/desna-river-vinn-meadow-2016-g9-1920.jpg".to_string(),
            backdrop_url: "/static/images/desna-river-vinn-meadow-2016-g9-1920.jpg".to_string(),
            stream_url: "/static/media/flower-cc0.mp4".to_string(),
            featured: false,
            episodes: Vec::new(),
            reviews: Vec::new(),
            custom_added: false,
        },
        Movie {
            id: "bien-bang-rang-dong".to_string(),
            title: "Bình Minh Trên Vịnh Lạnh".to_string(),
            original_title: "First Light Swimmer".to_string(),
            year: 2026,
            kind: MediaKind::Movie,
            genres: vec!["Phiêu lưu".to_string(), "Chính kịch".to_string()],
            runtime_min: 102,
            rating: 8.6,
            director: "Liam Fraser".to_string(),
            country: "Ireland".to_string(),
            tagline: "Bảy cây số giữa làn nước năm độ C để hoàn thành lời hứa mùa đông.".to_string(),
            overview: "Câu chuyện có thật về vận động viên bơi biển tự do tập luyện suốt sáu tháng trong ánh bình minh giá buốt phía bắc đại dương.".to_string(),
            poster_url: "/static/images/james-alexander-3rocks-at-sunrise-1920.jpg".to_string(),
            backdrop_url: "/static/images/james-alexander-3rocks-at-sunrise-1920.jpg".to_string(),
            stream_url: "/static/media/sintel-trailer.mp4".to_string(),
            featured: false,
            episodes: Vec::new(),
            reviews: Vec::new(),
            custom_added: false,
        },
    ]
}

/// Builds dynamic bilingual WebVTT subtitles tailored to the selected movie, episode, and language mode.
pub fn build_webvtt(movie: &Movie, ep: Option<u32>, mode: &str) -> String {
    let ep_info = ep.and_then(|num| movie.episodes.iter().find(|e| e.number == num));
    let subheading = ep_info
        .map(|e| format!("{} · {}", movie.title, e.title))
        .unwrap_or_else(|| movie.title.clone());
    let detail_line = ep_info
        .map(|e| e.synopsis.clone())
        .unwrap_or_else(|| movie.tagline.clone());

    let cues = [
        (
            "00:00:00.500",
            "00:00:04.800",
            format!("[Phòng chiếu Nocturne] {subheading}"),
            format!("[Nocturne Screening] {}", movie.original_title),
        ),
        (
            "00:00:05.000",
            "00:00:09.800",
            detail_line.clone(),
            format!("Directed by {} ({}, {})", movie.director, movie.country, movie.year),
        ),
        (
            "00:00:10.000",
            "00:00:15.500",
            "Khi ánh đèn rạp vừa tắt, mọi thanh âm ngoài kia đều lùi lại sau bức màn nhung.".to_string(),
            "As the house lights dim, every sound beyond the velvet curtain fades into stillness.".to_string(),
        ),
        (
            "00:00:16.000",
            "00:00:22.000",
            format!("Nội dung: {}", truncate_chars(&movie.overview, 96)),
            format!("Synopsis: {}", truncate_chars(&movie.tagline, 96)),
        ),
        (
            "00:00:22.500",
            "00:00:29.500",
            "Phim đang phát trực tiếp trên máy chủ Rust · Tự động lưu mốc xem và hỗ trợ phụ đề song ngữ.".to_string(),
            "Streaming from Rust API (3031) · Playback resume & bilingual tracks synced live.".to_string(),
        ),
    ];

    let mut vtt = String::from("WEBVTT\n\n");
    for (idx, (start, end, vi, en)) in cues.iter().enumerate() {
        let text = match mode {
            "vi" => vi.clone(),
            "en" => en.clone(),
            _ => format!("{vi}\n{en}"),
        };
        vtt.push_str(&format!("{}\n{} --> {}\n{}\n\n", idx + 1, start, end, text));
    }
    vtt
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let prefix: String = chars.into_iter().take(max_chars).collect();
        format!("{prefix}…")
    }
}

