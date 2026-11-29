use cinema_shared::{
    CatalogResponse, CustomSourceLink, HealthResponse, MediaKind, Movie, MovieDetailResponse,
    StatsResponse, WatchHistoryEntry,
};
use html_escape::encode_text as esc;

const ICON_FILM: &str = r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="4" width="20" height="16" rx="3"/><path d="M7 4v16M17 4v16M2 12h20"/></svg>"#;
const ICON_SEARCH: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>"#;
const ICON_PLAY: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M7 5.5v13l11-6.5-11-6.5Z"/></svg>"#;
const ICON_STAR: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2L12 17.3l-5.6 2.9 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>"#;
const ICON_CLOSE: &str = r#"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>"#;

const FOOTER_CREDITS: &str = r#"Photographs: <a href="https://commons.wikimedia.org/wiki/File:La_Fenice_Opera_House_from_the_stage.jpg">Pietro Tessarin</a>, <a href="https://commons.wikimedia.org/wiki/File:Tianjin_Grand_Theater_Concert_Hall.jpg">北京驱动文化传媒有限公司</a>, <a href="https://commons.wikimedia.org/wiki/File:Jinan_Grand_Theater-20150520-RM-170343.jpg">Ermell</a>, <a href="https://commons.wikimedia.org/wiki/File:Esztergom_by_night_01_-_Simor_J%C3%A1nos_utca.jpg">Pudelek</a>, <a href="https://commons.wikimedia.org/wiki/File:018_Human_looking_at_the_stars_during_Perseids_with_the_Milky_Way_in_the_background_Photo_by_Giles_Laurent.jpg">Giles Laurent</a>, <a href="https://commons.wikimedia.org/wiki/File:Jacobite_on_Glenfinnan_Viaduct_2_20211024.jpg">Daniel Kraft</a>, <a href="https://commons.wikimedia.org/wiki/File:13-11-02-olb-by-RalfR-03.jpg">Ralf Roletschek</a>, <a href="https://commons.wikimedia.org/wiki/File:Conwy_Estuary_at_dusk_-_geograph.org.uk_-_4556293.jpg">Matt Harrop</a>, <a href="https://commons.wikimedia.org/wiki/File:James_Alexander_3Rocks_at_Sunrise.jpg">Fox</a>, <a href="https://commons.wikimedia.org/wiki/File:Groomed_skirun_from_Seceda_Val_Gardena.jpg">Wolfgang Moroder</a> (Wikimedia Commons CC BY / CC BY-SA / CC0)."#;

const SLOTS_JS: &str = r#"window.hallmarkSlots = (m) => { for (const [k, v] of Object.entries(m)) { const s = document.querySelector(`[data-slot="${k}"]`); if (!s) continue; const im = new Image(); im.src = typeof v === 'string' ? v : v.src; im.alt = (typeof v === 'object' && v.alt) || s.dataset.alt || ''; s.querySelectorAll(':scope > img').forEach((o) => o.remove()); s.prepend(im); } };
document.querySelectorAll('[data-slot] img').forEach((i) => { if (i.complete && !i.naturalWidth) i.remove(); else i.addEventListener('error', () => i.remove(), { once: true }); });"#;

fn page_layout(
    title: &str,
    active_page: &str,
    watchlist_count: usize,
    search_q: &str,
    backend_port: u16,
    body: &str,
) -> String {
    let cur_home = if active_page == "home" {
        r#" aria-current="page""#
    } else {
        ""
    };
    let cur_wl = if active_page == "watchlist" {
        r#" aria-current="page""#
    } else {
        ""
    };
    let cur_studio = if active_page == "studio" {
        r#" aria-current="page""#
    } else {
        ""
    };

    format!(
        r#"<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{}</title>
  <meta name="description" content="Nocturne Cinema là ứng dụng xem phim điện ảnh và loạt tập song ngữ xây dựng bằng Rust Axum trên hai cổng 3030 và 3031." />
  <link rel="icon" type="image/svg+xml" href="/favicon.ico" />
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=Fraunces:opsz,wght@9..144,400&family=Instrument+Sans:wght@400;500;600&display=swap" rel="stylesheet" />
  <link rel="stylesheet" href="/static/css/page.css" />
</head>
<body data-page="{}">
  <header class="slab-header">
    <div class="shell slab-inner">
      <a class="brand" href="/">
        <span class="brand-mark">{ICON_FILM}</span>
        <span>Nocturne</span>
      </a>
      <nav class="slab-nav" aria-label="Điều hướng chính">
        <a class="nav-link" href="/"{cur_home}>Kho phim</a>
        <a class="nav-link" href="/watchlist"{cur_wl}>Xem sau <span class="nav-count" id="nav-watchlist-count">{watchlist_count}</span></a>
        <a class="nav-link" href="/studio"{cur_studio}>Quản lý rạp</a>
      </nav>
      <div class="slab-actions">
        <div class="search-box">
          {ICON_SEARCH}
          <label class="sr-only" for="header-search">Tìm kiếm phim</label>
          <input id="header-search" class="search-input" type="search" value="{}" placeholder="Tìm tên phim..." autocomplete="off" />
          <kbd class="search-kbd" aria-hidden="true">/</kbd>
        </div>
        <a class="btn btn--primary" href="/studio">Thêm phim</a>
      </div>
    </div>
  </header>

  <main>
    {body}
  </main>

  <footer class="mast-footer">
    <div class="shell">
      <div class="mast-top">
        <div>
          <strong style="color: var(--color-ink); font-family: var(--font-display); font-weight: 400; font-size: 18px;">Nocturne Cinema</strong>
          <span style="margin-left: 12px;">Phát hành trên Axum Rust SSR (3030) và API ({backend_port})</span>
        </div>
        <div class="mast-links">
          <a href="/">Kho phim</a>
          <a href="/watchlist">Xem sau</a>
          <a href="/studio">Quản lý rạp</a>
          <a href="/api/health" target="_blank" rel="noopener">API Health</a>
        </div>
      </div>
      <p class="footer-credits" data-credits>{FOOTER_CREDITS}</p>
    </div>
  </footer>

  <div class="toast-region" id="toast-region" aria-live="polite" aria-atomic="true"></div>
  <script>{SLOTS_JS}</script>
  <script src="/static/js/app.js" defer></script>
</body>
</html>"#,
        esc(title),
        esc(active_page),
        esc(search_q)
    )
}

fn format_clock(sec: f64) -> String {
    let total = sec.max(0.0).floor() as u64;
    let m = total / 60;
    let s = total % 60;
    format!("{m:02}:{s:02}")
}

fn render_movie_card(m: &Movie, in_watchlist: bool) -> String {
    let unit = if m.kind == MediaKind::Series {
        format!("{} tập", m.episodes.len())
    } else {
        format!("{} phút", m.runtime_min)
    };
    let saved_cls = if in_watchlist { " btn--saved" } else { "" };
    let saved_attr = if in_watchlist { "true" } else { "false" };
    let wl_label = if in_watchlist {
        "Đã lưu xem sau"
    } else {
        "+ Xem sau"
    };

    format!(
        r#"<article class="film-card">
  <a class="film-frame" href="/title/{id}" data-slot="poster-{id}">
    <img src="{poster}" alt="{title}" loading="lazy" referrerpolicy="no-referrer" />
  </a>
  <div class="film-meta-row">
    <span class="film-kind">{kind}</span>
    <span class="film-stats">
      <span>{year}</span>
      <span>{unit}</span>
      <span>{rating:.1} / 10</span>
    </span>
  </div>
  <h3 class="film-title"><a href="/title/{id}">{title}</a></h3>
  <p class="film-desc">{overview}</p>
  <div class="film-actions">
    <a class="btn btn--subtle" href="/title/{id}#player">Phát phim</a>
    <button type="button" class="btn btn--subtle{saved_cls}" data-watchlist-btn="{id}" data-saved="{saved_attr}" aria-pressed="{saved_attr}">
      <span data-wl-label>{wl_label}</span>
    </button>
  </div>
</article>"#,
        id = esc(&m.id),
        poster = esc(&m.poster_url),
        title = esc(&m.title),
        kind = esc(m.kind.label_vi()),
        year = m.year,
        unit = esc(&unit),
        rating = m.rating,
        overview = esc(&m.tagline),
    )
}

fn render_history_rail(history: &[WatchHistoryEntry]) -> String {
    if history.is_empty() {
        return String::new();
    }

    let items_html: String = history
        .iter()
        .take(4)
        .map(|h| {
            let pct = if h.duration_sec > 0.0 {
                ((h.position_sec / h.duration_sec) * 100.0).clamp(3.0, 100.0)
            } else {
                8.0
            };
            let ep_label = h
                .episode_number
                .map(|n| format!("Tập {n} "))
                .unwrap_or_default();
            format!(
                r#"<div class="history-item" data-history-item="{id}">
  <a class="history-thumb" href="/title/{id}#player">
    <img src="{poster}" alt="{title}" loading="lazy" />
  </a>
  <div class="history-body">
    <a class="history-title" href="/title/{id}#player">{title}</a>
    <div class="history-meta">{ep_label}{pos} / {dur}</div>
    <div class="progress-track"><div class="progress-fill" style="width: {pct:.0}%;"></div></div>
    <div style="display: flex; align-items: center; justify-content: space-between; margin-top: 2px;">
      <a class="back-link" style="margin: 0; font-size: 13px;" href="/title/{id}#player">Xem tiếp</a>
      <button type="button" class="btn btn--subtle" style="min-height: 26px; padding: 0 8px;" data-remove-history="{id}" aria-label="Xóa khỏi tiếp tục xem">{ICON_CLOSE}</button>
    </div>
  </div>
</div>"#,
                id = esc(&h.movie_id),
                poster = esc(&h.poster_url),
                title = esc(&h.title),
                ep_label = esc(&ep_label),
                pos = format_clock(h.position_sec),
                dur = format_clock(h.duration_sec),
            )
        })
        .collect();

    format!(
        r#"<section class="band">
  <div class="shell">
    <div class="band-head">
      <div>
        <h2 class="section-title">Tiếp tục từ mốc đã xem</h2>
        <p class="section-sub">Tự động khôi phục vị trí phát và chế độ phụ đề gần nhất.</p>
      </div>
      <a class="btn btn--subtle" href="/watchlist">Xem toàn bộ lịch sử</a>
    </div>
    <div class="history-rail">{items_html}</div>
  </div>
</section>"#
    )
}

pub fn render_home(
    catalog: &CatalogResponse,
    health: Option<&HealthResponse>,
    initial_q: &str,
    backend_port: u16,
) -> String {
    let featured = catalog
        .items
        .iter()
        .find(|m| m.featured)
        .or_else(|| catalog.items.first());

    let (feat_id, feat_title, feat_year, feat_dur, feat_rating, feat_img, feat_caption) =
        if let Some(m) = featured {
            (
                m.id.as_str(),
                m.title.as_str(),
                m.year.to_string(),
                format!("{} phút", m.runtime_min),
                format!("{:.1} / 10", m.rating),
                m.backdrop_url.as_str(),
                m.tagline.as_str(),
            )
        } else {
            (
                "",
                "Kho phim đang trống",
                "2026".to_string(),
                "0 phút".to_string(),
                "0.0".to_string(),
                "/static/images/la-fenice-opera-house-from-the-stage-1920.jpg",
                "Chào mừng đến với rạp chiếu Rust.",
            )
        };

    let watch_href = if feat_id.is_empty() {
        "/studio".to_string()
    } else {
        format!("/title/{}#player", esc(feat_id))
    };

    let genre_options: String = catalog
        .genres
        .iter()
        .map(|g| format!(r#"<option value="{}">{}</option>"#, esc(g), esc(g)))
        .collect();

    let display_limit = if initial_q.trim().is_empty() { 6 } else { catalog.items.len() };
    let cards_html: String = if catalog.items.is_empty() {
        r#"<div class="empty-state" style="grid-column: 1 / -1;">Không tìm thấy phim khớp điều kiện tìm kiếm.</div>"#.to_string()
    } else {
        catalog
            .items
            .iter()
            .take(display_limit)
            .map(|m| render_movie_card(m, catalog.watchlist_ids.contains(&m.id)))
            .collect()
    };

    let show_all_btn = if catalog.items.len() > display_limit {
        format!(
            r#"<div style="margin-top: var(--space-lg); text-align: center;" id="show-all-wrap"><button type="button" class="btn btn--ghost" id="show-all-btn">Hiện toàn bộ {} tác phẩm</button></div>"#,
            catalog.items.len()
        )
    } else {
        String::new()
    };

    let tmdb_status = match health {
        Some(h) if h.tmdb_configured => "TMDB API trực tiếp đã bật",
        _ => "Kho mở rộng nội bộ sẵn sàng (hoạt động không cần key)",
    };

    let history_section = render_history_rail(&catalog.history);

    let body = format!(
        r##"<section class="hero-section">
  <div class="shell hero-grid">
    <div class="hero-copy">
      <h1 class="hero-title">Rạp chiếu đêm tuyển chọn.</h1>
      <p class="hero-lead">Kho phim điện ảnh và loạt tập song ngữ dùng Rust.</p>
      <div class="hero-cta-row">
        <a class="btn btn--primary" href="{watch_href}">{ICON_PLAY} <span>Phát phim tâm điểm</span></a>
        <a class="btn btn--ghost" href="#catalog">Khám phá thư viện</a>
      </div>
      <div class="hero-ledger" aria-label="Suất chiếu tâm điểm">
        <div class="ledger-cell">
          <span class="ledger-label">Suất tâm điểm</span>
          <span class="ledger-val">{feat_title}</span>
        </div>
        <div class="ledger-cell">
          <span class="ledger-label">Năm</span>
          <span class="ledger-val">{feat_year}</span>
        </div>
        <div class="ledger-cell">
          <span class="ledger-label">Thời lượng</span>
          <span class="ledger-val">{feat_dur}</span>
        </div>
        <div class="ledger-cell">
          <span class="ledger-label">Đánh giá</span>
          <span class="ledger-val">{feat_rating}</span>
        </div>
      </div>
    </div>
    <div class="hero-stage">
      <div class="stage-frame" data-slot="hero-stage">
        <img src="{feat_img}" alt="{feat_title}" />
      </div>
      <div class="stage-caption">
        <strong>{feat_title}</strong>
        <span>{feat_caption}</span>
      </div>
    </div>
  </div>
</section>

{history_section}

<section class="band" id="catalog">
  <div class="shell">
    <div class="band-head">
      <div>
        <h2 class="section-title">Thư viện đang chiếu</h2>
        <p class="section-sub">Lọc thể loại hoặc mở phim xem phụ đề song ngữ.</p>
      </div>
      <span class="status-note" id="catalog-count">{total} tác phẩm</span>
    </div>

    <div class="filter-bar">
      <div class="seg-group" role="group" aria-label="Loại nội dung">
        <button type="button" class="seg-btn" data-filter-kind="all" aria-pressed="true">Tất cả</button>
        <button type="button" class="seg-btn" data-filter-kind="movie" aria-pressed="false">Phim lẻ</button>
        <button type="button" class="seg-btn" data-filter-kind="series" aria-pressed="false">Phim bộ</button>
      </div>
      <div class="filter-controls">
        <label class="sr-only" for="genre-select">Chọn thể loại</label>
        <select id="genre-select" class="filter-select">
          <option value="all">Tất cả thể loại</option>
          {genre_options}
        </select>
        <label class="sr-only" for="sort-select">Sắp xếp</label>
        <select id="sort-select" class="filter-select">
          <option value="featured">Ưu tiên tâm điểm</option>
          <option value="rating">Điểm đánh giá cao</option>
          <option value="year">Mới phát hành</option>
          <option value="title">Tên A đến Z</option>
        </select>
      </div>
    </div>

    <div class="catalog-grid" id="catalog-grid">
      {cards_html}
    </div>
    {show_all_btn}
  </div>
</section>

<section class="band">
  <div class="shell">
    <div class="band-head">
      <div>
        <h2 class="section-title">Kiến trúc hai cổng Rust</h2>
        <p class="section-sub">Giao diện SSR tách riêng máy chủ REST API.</p>
      </div>
    </div>
    <div class="rows-ledger">
      <div class="row-entry">
        <span class="row-key">Giao diện Proxy</span>
        <span class="row-desc">Axum SSR HTML và chuyển tiếp /api.</span>
        <span class="row-port">Cổng 3030</span>
      </div>
      <div class="row-entry">
        <span class="row-key">REST API và Phụ đề</span>
        <span class="row-desc">Kho phim, xem sau, lịch sử, WebVTT.</span>
        <span class="row-port">Cổng {backend_port}</span>
      </div>
      <div class="row-entry">
        <span class="row-key">TMDB và JSON</span>
        <span class="row-desc">{tmdb_status}.</span>
        <span class="row-port">Lưu đĩa</span>
      </div>
    </div>
  </div>
</section>"##,
        feat_title = esc(feat_title),
        feat_year = esc(&feat_year),
        feat_dur = esc(&feat_dur),
        feat_rating = esc(&feat_rating),
        feat_img = esc(feat_img),
        feat_caption = esc(feat_caption),
        total = catalog.total,
        tmdb_status = esc(tmdb_status),
    );

    page_layout(
        "Nocturne Cinema, rạp chiếu phim Rust",
        "home",
        catalog.watchlist_ids.len(),
        initial_q,
        backend_port,
        &body,
    )
}

pub fn render_detail(
    detail: &MovieDetailResponse,
    watchlist_count: usize,
    requested_ep: Option<u32>,
    backend_port: u16,
) -> String {
    let m = &detail.movie;
    let active_ep = requested_ep.or_else(|| {
        detail
            .history
            .as_ref()
            .and_then(|h| h.episode_number)
            .or_else(|| m.episodes.first().map(|e| e.number))
    });

    let active_stream = active_ep
        .and_then(|num| m.episodes.iter().find(|e| e.number == num))
        .map(|e| e.stream_url.as_str())
        .unwrap_or(m.stream_url.as_str());

    let active_ep_title = active_ep
        .and_then(|num| m.episodes.iter().find(|e| e.number == num))
        .map(|e| e.title.clone())
        .unwrap_or_else(|| "Bản chiếu trọn vẹn".to_string());

    let resume_sec = detail
        .history
        .as_ref()
        .map(|h| h.position_sec)
        .unwrap_or(0.0);

    let sub_mode = detail
        .history
        .as_ref()
        .map(|h| h.sub_mode.as_str())
        .unwrap_or("both");

    let saved_cls = if detail.in_watchlist {
        " btn--saved"
    } else {
        ""
    };
    let saved_attr = if detail.in_watchlist { "true" } else { "false" };
    let wl_label = if detail.in_watchlist {
        "Đã lưu xem sau"
    } else {
        "+ Xem sau"
    };

    let resume_btn = if resume_sec > 3.0 {
        format!(
            r#"<button type="button" class="btn btn--primary" id="resume-btn">Xem tiếp từ {}</button>"#,
            format_clock(resume_sec)
        )
    } else {
        String::new()
    };

    let ep_attr = active_ep.map(|n| n.to_string()).unwrap_or_default();

    let open_external_btn = if active_stream.starts_with("http://")
        || active_stream.starts_with("https://")
    {
        format!(
            r#"<a class="btn btn--subtle" id="external-stream-link" href="{}" target="_blank" rel="noopener noreferrer">Mở link gốc</a>"#,
            esc(active_stream)
        )
    } else {
        String::new()
    };

    let video_src_attr = if active_stream.is_empty() || active_stream.contains(".m3u8") {
        String::new()
    } else {
        format!(r#"src="{}""#, esc(active_stream))
    };

    let no_stream = active_stream.is_empty();
    let video_hidden_attr = if no_stream { " hidden" } else { "" };
    let empty_box_hidden_attr = if no_stream { "" } else { " hidden" };

    let stream_editor_bar = if m.custom_added || no_stream {
        format!(
            r#"<form id="update-stream-form" class="player-toolbar" style="border-top: var(--rule-hair) solid var(--color-rule);">
  <label class="sr-only" for="custom-stream-input">Cập nhật URL phát</label>
  <input id="custom-stream-input" class="input-control" style="flex: 1 1 280px;" value="{}" placeholder="Dán link .mp4, .m3u8 hoặc link trang nhúng (https://...)" required />
  <button type="submit" class="btn btn--subtle">Lưu và phát URL này</button>
</form>"#,
            esc(active_stream)
        )
    } else {
        String::new()
    };

    let stream_note = if m.custom_added && (no_stream || active_stream == "/static/media/sintel-trailer.mp4") {
        r#"<p style="font-size: 13px; color: var(--color-accent-2); margin: 12px 0 0;">Lưu ý nguồn phát: Bản ghi này chưa có URL phát riêng (dữ liệu lúc nhập mới có tên và ảnh bìa, hoặc là bản ghi cũ đang trỏ về trailer mẫu 52s). Bạn có thể dán link .mp4, .m3u8 hoặc link nhúng trực tiếp ở ô bên dưới trình phát.</p>"#.to_string()
    } else {
        String::new()
    };

    let episodes_panel = if m.episodes.is_empty() {
        String::new()
    } else {
        let ep_btns: String = m
            .episodes
            .iter()
            .map(|ep| {
                let is_active = active_ep == Some(ep.number);
                let active_cls = if is_active { " is-active" } else { "" };
                let pressed_attr = if is_active { "true" } else { "false" };
                format!(
                    r#"<button type="button" class="episode-btn{active_cls}" data-episode-btn="{num}" data-stream-url="{stream}" data-ep-title="{title}" aria-pressed="{pressed_attr}">
  <span class="episode-ep-meta">{title} ({dur} phút)</span>
  <span class="episode-ep-desc">{syn}</span>
</button>"#,
                    num = ep.number,
                    stream = esc(&ep.stream_url),
                    title = esc(&ep.title),
                    dur = ep.duration_min,
                    syn = esc(&ep.synopsis),
                )
            })
            .collect();

        format!(
            r#"<div class="panel-block">
  <h2 class="panel-heading">Danh sách tập phim</h2>
  <p class="section-sub" style="margin-bottom: 14px;">Đang chọn: <strong id="now-playing-ep" style="color: var(--color-ink);">{}</strong></p>
  <div class="episode-list">{ep_btns}</div>
</div>"#,
            esc(&active_ep_title)
        )
    };

    let reviews_html: String = if m.reviews.is_empty() {
        r#"<div class="empty-state">Chưa có nhận xét nào cho tác phẩm này. Hãy viết cảm nhận đầu tiên.</div>"#.to_string()
    } else {
        m.reviews
            .iter()
            .map(|r| {
                format!(
                    r#"<div class="review-card">
  <div class="review-head">
    <span class="review-author">{author}</span>
    <span class="review-score">{rating} / 5 sao</span>
  </div>
  <p class="review-body">{comment}</p>
</div>"#,
                    author = esc(&r.author),
                    rating = r.rating,
                    comment = esc(&r.comment),
                )
            })
            .collect()
    };

    let genres_joined = m.genres.join(", ");
    let stars_html: String = (1..=5)
        .map(|s| {
            format!(
                r#"<button type="button" class="star-btn is-on" data-star="{s}" aria-label="Chấm {s} sao">{ICON_STAR}</button>"#
            )
        })
        .collect();

    let body = format!(
        r#"<section class="shell">
  <div class="detail-head">
    <div>
      <a class="back-link" href="/">&larr; Quay lại kho phim</a>
      <h1 class="hero-title" style="font-size: clamp(32px, 4vw, 52px); max-width: 24ch;">{title}</h1>
      <p class="section-sub">{original} ({year})</p>
    </div>
    <div class="hero-cta-row">
      {resume_btn}
      <button type="button" class="btn btn--ghost{saved_cls}" data-watchlist-btn="{id}" data-saved="{saved_attr}" aria-pressed="{saved_attr}">
        <span data-wl-label>{wl_label}</span>
      </button>
    </div>
  </div>

  <div class="player-stage" id="player">
    <div class="video-wrap">
      <video id="cinema-video"
        {video_src_attr}
        data-stream-url="{active_stream}"
        poster="{backdrop}"
        controls
        playsinline
        preload="metadata"
        data-movie-id="{id}"
        data-ep="{ep_attr}"
        data-sub-mode="{sub_mode}"
        data-resume-sec="{resume_sec}"{video_hidden_attr}>
      </video>
      <iframe id="cinema-embed" class="cinema-embed" title="Trình phát nhúng" hidden allow="autoplay; fullscreen; picture-in-picture" referrerpolicy="no-referrer" allowfullscreen></iframe>
      <div id="stream-empty-box" class="empty-state stream-empty-box"{empty_box_hidden_attr}>
        <div style="max-width: 52ch;">
          <strong style="display: block; color: var(--color-ink); margin-bottom: 8px; font-size: 16px;">Phim này chưa có URL phát video</strong>
          <span>Dữ liệu JSON khi nhập chưa kèm link .mp4, .m3u8 hoặc embed. Hãy dán link video vào ô bên dưới rồi bấm Lưu và phát URL này.</span>
        </div>
      </div>
    </div>
    <div class="player-toolbar">
      <div class="toolbar-group">
        <div class="seg-group" role="group" aria-label="Chế độ phụ đề">
          <button type="button" class="seg-btn" data-sub-mode="both" aria-pressed="true">Song ngữ</button>
          <button type="button" class="seg-btn" data-sub-mode="vi" aria-pressed="false">Tiếng Việt</button>
          <button type="button" class="seg-btn" data-sub-mode="en" aria-pressed="false">English</button>
          <button type="button" class="seg-btn" data-sub-mode="off" aria-pressed="false">Tắt</button>
        </div>
        <label class="sr-only" for="speed-select">Tốc độ phát</label>
        <select id="speed-select" class="filter-select">
          <option value="0.75">0.75x</option>
          <option value="1" selected>1.0x Chuẩn</option>
          <option value="1.25">1.25x</option>
          <option value="1.5">1.5x</option>
        </select>
        <button type="button" class="btn btn--subtle" id="theater-dim-btn" aria-pressed="false">Đèn rạp</button>
        <button type="button" class="btn btn--subtle" id="embed-toggle-btn" aria-pressed="false">Chế độ nhúng</button>
        {open_external_btn}
        <button type="button" class="btn btn--subtle" id="fullscreen-btn">Toàn màn hình</button>
      </div>
      <span class="status-note" id="player-status">Phím tắt: Space phát/dừng, C đổi phụ đề, F toàn màn hình</span>
    </div>
    {stream_editor_bar}
  </div>

  <div class="detail-columns" style="padding-bottom: 52px;">
    <div>
      <div class="panel-block">
        <h2 class="panel-heading">Nội dung và thông tin</h2>
        <p style="font-size: 16px; line-height: 1.65; color: var(--color-ink); margin: 0 0 12px;">{tagline}</p>
        <p style="font-size: 15px; line-height: 1.65; color: var(--color-ink-2); margin: 0;">{overview}</p>
        {stream_note}
        <div class="spec-grid">
          <div class="ledger-cell">
            <span class="ledger-label">Đạo diễn</span>
            <span class="ledger-val">{director}</span>
          </div>
          <div class="ledger-cell">
            <span class="ledger-label">Quốc gia</span>
            <span class="ledger-val">{country}</span>
          </div>
          <div class="ledger-cell">
            <span class="ledger-label">Thể loại</span>
            <span class="ledger-val">{genres}</span>
          </div>
          <div class="ledger-cell">
            <span class="ledger-label">Điểm đánh giá</span>
            <span class="ledger-val" id="detail-rating">{rating:.1} / 10</span>
          </div>
        </div>
      </div>

      <div class="panel-block">
        <h2 class="panel-heading">Bình luận khán giả</h2>
        <form id="review-form" class="form-stack">
          <input type="hidden" id="review-rating" value="5" />
          <div class="field-grid">
            <div class="field">
              <label for="review-author">Tên của bạn</label>
              <input id="review-author" class="input-control" required placeholder="Ví dụ: Hoàng Anh" />
            </div>
            <div class="field">
              <span id="star-label" style="font-size: 14px; font-weight: 500; color: var(--color-ink-2);">Số sao đánh giá</span>
              <div class="star-row" role="group" aria-labelledby="star-label">{stars_html}</div>
            </div>
          </div>
          <div class="field">
            <label for="review-comment">Cảm nhận sau khi xem</label>
            <textarea id="review-comment" class="textarea-control" required placeholder="Chia sẻ góc nhìn về nhịp phim, âm thanh hoặc diễn xuất..."></textarea>
          </div>
          <div style="display: flex; align-items: center; gap: 14px; flex-wrap: wrap;">
            <button type="submit" class="btn btn--primary">Gửi đánh giá</button>
            <span class="form-msg" id="review-msg"></span>
          </div>
        </form>
        <div class="review-list" id="review-list">{reviews_html}</div>
      </div>
    </div>

    <div>
      {episodes_panel}
      <div class="panel-block">
        <h2 class="panel-heading">Khung hình phim</h2>
        <div class="stage-frame" style="aspect-ratio: 3 / 2;" data-slot="detail-still-{id}">
          <img src="{poster}" alt="{title}" />
        </div>
      </div>
    </div>
  </div>
</section>"#,
        title = esc(&m.title),
        original = esc(&m.original_title),
        year = m.year,
        id = esc(&m.id),
        active_stream = esc(active_stream),
        backdrop = esc(&m.backdrop_url),
        ep_attr = esc(&ep_attr),
        sub_mode = esc(sub_mode),
        tagline = esc(&m.tagline),
        overview = esc(&m.overview),
        director = esc(&m.director),
        country = esc(&m.country),
        genres = esc(&genres_joined),
        rating = m.rating,
        poster = esc(&m.poster_url),
    );

    page_layout(
        &format!("{}, Nocturne Cinema", m.title),
        "detail",
        watchlist_count,
        "",
        backend_port,
        &body,
    )
}

pub fn render_watchlist_page(
    watchlist: &[Movie],
    history: &[WatchHistoryEntry],
    backend_port: u16,
) -> String {
    let cards: String = if watchlist.is_empty() {
        r#"<div class="empty-state" style="grid-column: 1 / -1;">Danh sách xem sau đang trống. Hãy chọn "+ Xem sau" ở bất kỳ phim nào.</div>"#.to_string()
    } else {
        watchlist.iter().map(|m| render_movie_card(m, true)).collect()
    };

    let history_rows: String = if history.is_empty() {
        r#"<div class="empty-state">Chưa ghi nhận lượt phát nào.</div>"#.to_string()
    } else {
        let rows: String = history
            .iter()
            .map(|h| {
                let ep = h
                    .episode_number
                    .map(|n| format!("Tập {n}"))
                    .unwrap_or_else(|| "Bản đầy đủ".to_string());
                format!(
                    r#"<tr data-history-item="{id}">
  <td><a href="/title/{id}#player">{title}</a></td>
  <td>{ep}</td>
  <td style="font-variant-numeric: tabular-nums;">{pos} / {dur}</td>
  <td><a class="btn btn--subtle" href="/title/{id}#player">Xem tiếp</a></td>
  <td><button type="button" class="btn btn--danger" data-remove-history="{id}">Xóa</button></td>
</tr>"#,
                    id = esc(&h.movie_id),
                    title = esc(&h.title),
                    ep = esc(&ep),
                    pos = format_clock(h.position_sec),
                    dur = format_clock(h.duration_sec),
                )
            })
            .collect();

        format!(
            r#"<div class="table-wrap">
  <table class="data-table">
    <thead>
      <tr>
        <th>Tên phim</th>
        <th>Phân đoạn</th>
        <th>Mốc dừng</th>
        <th>Phát lại</th>
        <th>Thao tác</th>
      </tr>
    </thead>
    <tbody>{rows}</tbody>
  </table>
</div>"#
        )
    };

    let body = format!(
        r#"<section class="band">
  <div class="shell">
    <div class="band-head">
      <div>
        <h1 class="hero-title" style="font-size: clamp(32px, 4vw, 48px); max-width: 28ch;">Danh sách xem sau</h1>
        <p class="section-sub">Lưu trữ các tác phẩm bạn muốn mở lại vào cuối ngày.</p>
      </div>
      <a class="btn btn--ghost" href="/">Thêm từ kho phim</a>
    </div>
    <div class="catalog-grid">{cards}</div>
  </div>
</section>

<section class="band">
  <div class="shell">
    <div class="band-head">
      <div>
        <h2 class="section-title">Lịch sử phát gần đây</h2>
        <p class="section-sub">Mọi mốc thời gian được lưu đồng bộ sang máy chủ API {backend_port}.</p>
      </div>
    </div>
    {history_rows}
  </div>
</section>"#
    );

    page_layout(
        "Xem sau và lịch sử, Nocturne Cinema",
        "watchlist",
        watchlist.len(),
        "",
        backend_port,
        &body,
    )
}

pub fn render_studio_page(
    stats: &StatsResponse,
    catalog: &CatalogResponse,
    sources: &[CustomSourceLink],
    health: Option<&HealthResponse>,
    backend_port: u16,
) -> String {
    let tmdb_hint = match health {
        Some(h) if h.tmdb_configured => {
            "TMDB_API_KEY đã kích hoạt: tìm kiếm trực tiếp trên kho phim TMDB quốc tế."
        }
        _ => "Chế độ không cần API Key: tìm và nhập ngay từ kho mở rộng nội bộ (hoặc đặt biến TMDB_API_KEY để nối live TMDB).",
    };

    let table_rows: String = catalog
        .items
        .iter()
        .map(|m| {
            format!(
                r#"<tr>
  <td><a href="/title/{id}">{title}</a></td>
  <td>{kind}</td>
  <td>{year}</td>
  <td>{rating:.1}</td>
  <td><button type="button" class="btn btn--danger" data-delete-movie="{id}" data-movie-title="{title}">Xóa</button></td>
</tr>"#,
                id = esc(&m.id),
                title = esc(&m.title),
                kind = esc(m.kind.label_vi()),
                year = m.year,
                rating = m.rating,
            )
        })
        .collect();

    let source_rows: String = if sources.is_empty() {
        r#"<div class="empty-state">Chưa có liên kết tự lưu nào.</div>"#.to_string()
    } else {
        sources
            .iter()
            .map(|s| {
                let note_part = if s.note.trim().is_empty() {
                    "Liên kết lưu cục bộ".to_string()
                } else {
                    s.note.clone()
                };
                format!(
                    r#"<div class="review-card" data-source-card="{id}">
  <div class="review-head">
    <span class="review-author">{label}</span>
    <span class="review-score">{created}</span>
  </div>
  <p class="review-body" style="margin-bottom: 10px; word-break: break-all;">{note} / <a href="{url}" target="_blank" rel="noopener noreferrer">{url}</a></p>
  <div style="display: flex; gap: 8px; flex-wrap: wrap;">
    <a class="btn btn--subtle" href="{url}" target="_blank" rel="noopener noreferrer">Mở liên kết</a>
    <button type="button" class="btn btn--subtle" data-fill-feed="{url}">Nạp vào ô JSON</button>
    <button type="button" class="btn btn--danger" data-delete-source="{id}">Xóa</button>
  </div>
</div>"#,
                    id = esc(&s.id),
                    label = esc(&s.label),
                    created = esc(&s.created_at),
                    note = esc(&note_part),
                    url = esc(&s.url),
                )
            })
            .collect()
    };

    let body = format!(
        r#"<section class="band">
  <div class="shell">
    <div class="band-head">
      <div>
        <h1 class="hero-title" style="font-size: clamp(32px, 4vw, 48px); max-width: 28ch;">Quản lý kho phim</h1>
        <p class="section-sub">{tmdb_hint}</p>
      </div>
      <a class="btn btn--ghost" href="/">Xem trang chủ rạp</a>
    </div>

    <div class="metrics-grid">
      <div class="metric-box">
        <div class="ledger-label">Tổng tác phẩm</div>
        <div class="metric-num">{total_titles}</div>
      </div>
      <div class="metric-box">
        <div class="ledger-label">Phim lẻ / Phim bộ</div>
        <div class="metric-num">{movies_count} / {series_count}</div>
      </div>
      <div class="metric-box">
        <div class="ledger-label">Tổng số tập</div>
        <div class="metric-num">{total_episodes}</div>
      </div>
      <div class="metric-box">
        <div class="ledger-label">Đánh giá đã lưu</div>
        <div class="metric-num">{total_reviews}</div>
      </div>
    </div>

    <div class="studio-grid">
      <div class="panel-block">
        <h2 class="panel-heading">Thêm phim mới vào kho</h2>
        <form id="create-movie-form" class="form-stack">
          <div class="field-grid">
            <div class="field">
              <label for="m-title">Tên phim tiếng Việt</label>
              <input id="m-title" class="input-control" required placeholder="Ví dụ: Đêm Ở Hải Phòng" />
            </div>
            <div class="field">
              <label for="m-original">Tên gốc</label>
              <input id="m-original" class="input-control" placeholder="Port Nocturne" />
            </div>
          </div>
          <div class="field-grid">
            <div class="field">
              <label for="m-kind">Định dạng</label>
              <select id="m-kind" class="input-control">
                <option value="movie">Phim lẻ</option>
                <option value="series">Phim bộ</option>
              </select>
            </div>
            <div class="field">
              <label for="m-year">Năm phát hành</label>
              <input id="m-year" class="input-control" type="number" value="2026" min="1920" max="2099" required />
            </div>
          </div>
          <div class="field-grid">
            <div class="field">
              <label for="m-runtime">Thời lượng (phút)</label>
              <input id="m-runtime" class="input-control" type="number" value="110" min="1" required />
            </div>
            <div class="field">
              <label for="m-genres">Thể loại (phân cách dấu phẩy)</label>
              <input id="m-genres" class="input-control" value="Chính kịch, Âm nhạc" />
            </div>
          </div>
          <div class="field-grid">
            <div class="field">
              <label for="m-director">Đạo diễn</label>
              <input id="m-director" class="input-control" placeholder="Nguyễn Văn A" />
            </div>
            <div class="field">
              <label for="m-country">Quốc gia</label>
              <input id="m-country" class="input-control" value="Việt Nam" />
            </div>
          </div>
          <div class="field">
            <label for="m-tagline">Câu dẫn ngắn</label>
            <input id="m-tagline" class="input-control" placeholder="Một suất chiếu đặc biệt..." />
          </div>
          <div class="field">
            <label for="m-overview">Tóm tắt nội dung</label>
            <textarea id="m-overview" class="textarea-control" required placeholder="Mô tả cốt truyện chính..."></textarea>
          </div>
          <div class="field-grid">
            <div class="field">
              <label for="m-poster">URL ảnh khung hình (tùy chọn)</label>
              <input id="m-poster" class="input-control" placeholder="/static/images/..." />
            </div>
            <div class="field">
              <label for="m-stream">URL luồng MP4 (tùy chọn)</label>
              <input id="m-stream" class="input-control" placeholder="https://.../sample.mp4" />
            </div>
          </div>
          <div style="display: flex; align-items: center; gap: 14px; flex-wrap: wrap;">
            <button type="submit" class="btn btn--primary">Lưu vào máy chủ {backend_port}</button>
            <span class="form-msg" id="create-movie-msg"></span>
          </div>
        </form>
      </div>

      <div class="panel-block">
        <h2 class="panel-heading">Khám phá và nhập từ TMDB</h2>
        <form id="tmdb-search-form" style="display: flex; gap: 10px; margin-bottom: 16px;">
          <label class="sr-only" for="tmdb-query">Từ khóa tìm kiếm TMDB</label>
          <input id="tmdb-query" class="input-control" placeholder="Gõ tên phim hoặc bấm Tìm..." />
          <button type="submit" class="btn btn--ghost">Tìm</button>
        </form>
        <div id="tmdb-results">
          <div class="empty-state">Bấm Tìm để duyệt danh sách đề xuất từ kho mở rộng hoặc TMDB API.</div>
        </div>
      </div>
    </div>
  </div>
</section>

<section class="band">
  <div class="shell">
    <div class="band-head">
      <div>
        <h2 class="section-title">Danh mục hiện hành</h2>
        <p class="section-sub" id="studio-table-msg">Quản lý trực tiếp danh sách phim đang lưu trên data/cinema_db.json.</p>
      </div>
    </div>
    <div class="table-wrap">
      <table class="data-table">
        <thead>
          <tr>
            <th>Tác phẩm</th>
            <th>Loại</th>
            <th>Năm</th>
            <th>Điểm</th>
            <th>Hành động</th>
          </tr>
        </thead>
        <tbody id="studio-catalog-body">{table_rows}</tbody>
      </table>
    </div>
  </div>
</section>

<section class="band">
  <div class="shell">
    <div class="band-head">
      <div>
        <h2 class="section-title">Nguồn JSON và Liên kết tự lưu</h2>
        <p class="section-sub">Dữ liệu bạn tự thêm tại đây chỉ lưu cục bộ trong data/cinema_db.json, không đưa lên Git.</p>
      </div>
    </div>

    <div class="studio-grid">
      <div class="panel-block">
        <h2 class="panel-heading">Nhập hàng loạt từ JSON API hoặc văn bản</h2>
        <form id="import-json-form" class="form-stack">
          <div class="field">
            <label for="feed-url">URL JSON API (tùy chọn)</label>
            <input id="feed-url" class="input-control" placeholder="https://example.com/api/movies.json" />
          </div>
          <div class="field">
            <label for="feed-raw">Hoặc dán trực tiếp mảng JSON danh sách phim</label>
            <textarea id="feed-raw" class="textarea-control" placeholder="Dán chuỗi JSON chứa items, data, list hoặc mảng phim trực tiếp..."></textarea>
          </div>
          <div class="field">
            <label for="feed-kind">Định dạng mặc định</label>
            <select id="feed-kind" class="input-control">
              <option value="movie">Phim lẻ</option>
              <option value="series">Phim bộ</option>
            </select>
          </div>
          <div style="display: flex; align-items: center; gap: 14px; flex-wrap: wrap;">
            <button type="submit" class="btn btn--ghost">Quét và nhập vào kho</button>
            <span class="form-msg" id="import-json-msg"></span>
          </div>
        </form>
      </div>

      <div class="panel-block">
        <h2 class="panel-heading">Danh bạ liên kết tự lưu (chỉ chạy local)</h2>
        <form id="source-link-form" class="form-stack" style="margin-bottom: 18px;">
          <div class="field-grid">
            <div class="field">
              <label for="src-label">Tên nguồn</label>
              <input id="src-label" class="input-control" required placeholder="Ví dụ: Kho phim riêng" />
            </div>
            <div class="field">
              <label for="src-note">Ghi chú ngắn</label>
              <input id="src-note" class="input-control" placeholder="JSON / Web / Stream" />
            </div>
          </div>
          <div class="field">
            <label for="src-url">Đường dẫn (https://...)</label>
            <input id="src-url" class="input-control" required placeholder="https://..." />
          </div>
          <div style="display: flex; align-items: center; gap: 14px; flex-wrap: wrap;">
            <button type="submit" class="btn btn--ghost">Lưu liên kết</button>
            <span class="form-msg" id="source-link-msg"></span>
          </div>
        </form>

        <div class="episode-list" id="source-link-list">{source_rows}</div>
      </div>
    </div>
  </div>
</section>"#,
        tmdb_hint = esc(tmdb_hint),
        total_titles = stats.total_titles,
        movies_count = stats.movies_count,
        series_count = stats.series_count,
        total_episodes = stats.total_episodes,
        total_reviews = stats.total_reviews,
        source_rows = source_rows,
    );

    page_layout(
        "Quản lý rạp, Nocturne Cinema",
        "studio",
        catalog.watchlist_ids.len(),
        "",
        backend_port,
        &body,
    )
}

