(() => {
  "use strict";

  const esc = (str) =>
    String(str ?? "")
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;")
      .replaceAll("'", "&#39;");

  const fmtTime = (sec) => {
    const total = Math.max(0, Math.floor(Number(sec) || 0));
    const m = Math.floor(total / 60);
    const s = total % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  };

  async function apiJson(url, options = {}) {
    const res = await fetch(url, {
      headers: { "Content-Type": "application/json", ...(options.headers || {}) },
      ...options,
    });
    if (res.status === 204) return null;
    const text = await res.text();
    let data = null;
    try {
      data = text ? JSON.parse(text) : null;
    } catch {
      data = { error: text };
    }
    if (!res.ok) {
      throw new Error((data && data.error) || `HTTP ${res.status}`);
    }
    return data;
  }

  function updateWatchlistCountBadge(delta) {
    const badge = document.getElementById("nav-watchlist-count");
    if (!badge) return;
    const cur = parseInt(badge.textContent || "0", 10) || 0;
    badge.textContent = String(Math.max(0, cur + delta));
  }

  // Global delegated handler for watchlist toggles & history removal
  document.addEventListener("click", async (event) => {
    const wlBtn = event.target.closest("[data-watchlist-btn]");
    if (wlBtn) {
      const movieId = wlBtn.dataset.watchlistBtn;
      const wasSaved = wlBtn.dataset.saved === "true";
      const nextSaved = !wasSaved;

      const applyState = (saved) => {
        wlBtn.dataset.saved = saved ? "true" : "false";
        wlBtn.setAttribute("aria-pressed", saved ? "true" : "false");
        wlBtn.classList.toggle("btn--saved", saved);
        const label = wlBtn.querySelector("[data-wl-label]");
        if (label) {
          label.textContent = saved ? "Đã lưu xem sau" : "+ Xem sau";
        }
      };

      applyState(nextSaved);
      updateWatchlistCountBadge(nextSaved ? 1 : -1);

      try {
        const res = await apiJson(`/api/watchlist/${encodeURIComponent(movieId)}`, {
          method: "POST",
        });
        if (res && typeof res.in_watchlist === "boolean" && res.in_watchlist !== nextSaved) {
          applyState(res.in_watchlist);
        }
        if (document.body.dataset.page === "watchlist" && res && !res.in_watchlist) {
          const card = wlBtn.closest(".film-card");
          if (card) card.remove();
        }
      } catch (err) {
        applyState(wasSaved);
        updateWatchlistCountBadge(wasSaved ? 1 : -1);
        console.error("Watchlist update failed:", err);
      }
      return;
    }

    const delHistBtn = event.target.closest("[data-remove-history]");
    if (delHistBtn) {
      const movieId = delHistBtn.dataset.removeHistory;
      try {
        await apiJson(`/api/history/${encodeURIComponent(movieId)}`, { method: "DELETE" });
        const row = delHistBtn.closest("[data-history-item]");
        if (row) row.remove();
      } catch (err) {
        console.error("Remove history failed:", err);
      }
      return;
    }

    const delMovieBtn = event.target.closest("[data-delete-movie]");
    if (delMovieBtn) {
      const movieId = delMovieBtn.dataset.deleteMovie;
      const title = delMovieBtn.dataset.movieTitle || movieId;
      delMovieBtn.disabled = true;
      try {
        await apiJson(`/api/movies/${encodeURIComponent(movieId)}`, { method: "DELETE" });
        const row = delMovieBtn.closest("tr");
        if (row) row.remove();
        const status = document.getElementById("studio-table-msg");
        if (status) {
          status.textContent = `Đã gỡ "${title}" khỏi kho phim.`;
          status.classList.remove("is-error");
        }
      } catch (err) {
        delMovieBtn.disabled = false;
        const status = document.getElementById("studio-table-msg");
        if (status) {
          status.textContent = err.message;
          status.classList.add("is-error");
        }
      }
    }
  });

  // Home Catalog Filter + Debounced Search
  function initCatalogPage() {
    const grid = document.getElementById("catalog-grid");
    if (!grid) return;

    const searchInput = document.getElementById("header-search");
    const kindBtns = document.querySelectorAll("[data-filter-kind]");
    const genreSelect = document.getElementById("genre-select");
    const sortSelect = document.getElementById("sort-select");
    const countEl = document.getElementById("catalog-count");
    const showAllWrap = document.getElementById("show-all-wrap");
    const showAllBtn = document.getElementById("show-all-btn");

    let activeKind =
      document.querySelector('[data-filter-kind][aria-pressed="true"]')?.dataset.filterKind ||
      "all";
    let timer = null;

    const renderCards = (catalog) => {
      const savedSet = new Set(catalog.watchlist_ids || []);
      if (countEl) {
        countEl.textContent = `${catalog.total} tác phẩm`;
      }
      if (!catalog.items || catalog.items.length === 0) {
        grid.innerHTML =
          '<div class="empty-state" style="grid-column: 1 / -1;">Không tìm thấy phim phù hợp bộ lọc hiện tại.</div>';
        return;
      }

      grid.innerHTML = catalog.items
        .map((m) => {
          const saved = savedSet.has(m.id);
          const kindLabel = m.kind === "series" ? "Phim bộ" : "Phim lẻ";
          const unit = m.kind === "series" ? `${m.episodes.length} tập` : `${m.runtime_min} phút`;
          return `<article class="film-card">
            <a class="film-frame" href="/title/${esc(m.id)}" data-slot="poster-${esc(m.id)}">
              <img src="${esc(m.poster_url)}" alt="${esc(m.title)}" loading="lazy" />
            </a>
            <div class="film-meta-row">
              <span class="film-kind">${esc(kindLabel)}</span>
              <span class="film-stats">
                <span>${esc(m.year)}</span>
                <span>${esc(unit)}</span>
                <span>${Number(m.rating).toFixed(1)} / 10</span>
              </span>
            </div>
            <h3 class="film-title"><a href="/title/${esc(m.id)}">${esc(m.title)}</a></h3>
            <p class="film-desc">${esc(m.tagline || m.overview)}</p>
            <div class="film-actions">
              <a class="btn btn--subtle" href="/title/${esc(m.id)}#player">Phát phim</a>
              <button type="button" class="btn btn--subtle ${saved ? "btn--saved" : ""}" data-watchlist-btn="${esc(m.id)}" data-saved="${saved ? "true" : "false"}" aria-pressed="${saved ? "true" : "false"}">
                <span data-wl-label>${saved ? "Đã lưu xem sau" : "+ Xem sau"}</span>
              </button>
            </div>
          </article>`;
        })
        .join("");
    };

    const fetchAndRender = async () => {
      const params = new URLSearchParams();
      const q = searchInput ? searchInput.value.trim() : "";
      if (q) params.set("q", q);
      if (activeKind !== "all") params.set("kind", activeKind);
      if (genreSelect && genreSelect.value !== "all") params.set("genre", genreSelect.value);
      if (sortSelect && sortSelect.value) params.set("sort", sortSelect.value);

      try {
        const data = await apiJson(`/api/movies?${params.toString()}`);
        if (showAllWrap) showAllWrap.hidden = true;
        renderCards(data);
      } catch (err) {
        console.error("Catalog filter failed:", err);
      }
    };

    if (showAllBtn) {
      showAllBtn.addEventListener("click", fetchAndRender);
    }

    kindBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        activeKind = btn.dataset.filterKind || "all";
        kindBtns.forEach((b) =>
          b.setAttribute("aria-pressed", b === btn ? "true" : "false")
        );
        fetchAndRender();
      });
    });

    if (genreSelect) genreSelect.addEventListener("change", fetchAndRender);
    if (sortSelect) sortSelect.addEventListener("change", fetchAndRender);

    if (searchInput) {
      searchInput.addEventListener("input", () => {
        clearTimeout(timer);
        timer = setTimeout(fetchAndRender, 250);
      });
    }
  }

  // Global Header Search outside Home navigates cleanly
  function initHeaderSearchRedirect() {
    const searchInput = document.getElementById("header-search");
    if (!searchInput || document.getElementById("catalog-grid")) return;
    searchInput.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        const q = searchInput.value.trim();
        window.location.href = q ? `/?q=${encodeURIComponent(q)}#catalog` : "/#catalog";
      }
    });
  }

  // Screening Room Player, Bilingual Tracks, History Sync & Reviews
  function initPlayerPage() {
    const video = document.getElementById("cinema-video");
    if (!video) return;

    const movieId = video.dataset.movieId;
    let currentEp = video.dataset.ep ? parseInt(video.dataset.ep, 10) : null;
    let subMode = video.dataset.subMode || "both";
    const initialResume = parseFloat(video.dataset.resumeSec || "0") || 0;

    const statusEl = document.getElementById("player-status");
    const subBtns = document.querySelectorAll("[data-sub-mode]");
    const epBtns = document.querySelectorAll("[data-episode-btn]");
    const speedSel = document.getElementById("speed-select");
    const fullscreenBtn = document.getElementById("fullscreen-btn");
    const resumeBtn = document.getElementById("resume-btn");

    const buildSubUrl = () => {
      const params = new URLSearchParams({ mode: subMode === "off" ? "both" : subMode });
      if (currentEp) params.set("ep", String(currentEp));
      return `/api/subtitles/${encodeURIComponent(movieId)}?${params.toString()}`;
    };

    const syncSubtitleTrack = () => {
      video.querySelectorAll("track").forEach((t) => t.remove());
      subBtns.forEach((b) =>
        b.setAttribute("aria-pressed", b.dataset.subMode === subMode ? "true" : "false")
      );
      if (subMode === "off") {
        if (statusEl) statusEl.textContent = "Phụ đề đang tắt";
        return;
      }

      const track = document.createElement("track");
      track.kind = "subtitles";
      track.label =
        subMode === "vi" ? "Tiếng Việt" : subMode === "en" ? "English" : "Song ngữ VI + EN";
      track.srclang = subMode === "en" ? "en" : "vi";
      track.src = buildSubUrl();
      track.default = true;
      video.appendChild(track);
      track.addEventListener("load", () => {
        if (video.textTracks[0]) video.textTracks[0].mode = "showing";
      });
      if (video.textTracks[0]) video.textTracks[0].mode = "showing";
      if (statusEl) {
        statusEl.textContent = `Phụ đề: ${track.label}`;
      }
    };

    const saveProgress = async (silent = true) => {
      if (!video.duration || Number.isNaN(video.duration)) return;
      try {
        await apiJson("/api/history", {
          method: "POST",
          body: JSON.stringify({
            movie_id: movieId,
            episode_number: currentEp,
            position_sec: video.currentTime,
            duration_sec: video.duration,
            sub_mode: subMode,
          }),
        });
        if (!silent && statusEl) {
          statusEl.textContent = `Đã lưu mốc xem ${fmtTime(video.currentTime)}`;
        }
      } catch {
        // Ignore silent sync error during unload
      }
    };

    syncSubtitleTrack();

    if (resumeBtn && initialResume > 3) {
      resumeBtn.addEventListener("click", () => {
        video.currentTime = initialResume;
        video.play().catch(() => {});
        resumeBtn.hidden = true;
      });
    }

    let lastSavedAt = 0;
    video.addEventListener("timeupdate", () => {
      if (video.currentTime - lastSavedAt >= 5) {
        lastSavedAt = video.currentTime;
        saveProgress(true);
      }
    });
    video.addEventListener("pause", () => saveProgress(false));
    video.addEventListener("ended", () => saveProgress(true));
    window.addEventListener("beforeunload", () => {
      if (video.currentTime > 1 && video.duration) {
        navigator.sendBeacon(
          "/api/history",
          new Blob(
            [
              JSON.stringify({
                movie_id: movieId,
                episode_number: currentEp,
                position_sec: video.currentTime,
                duration_sec: video.duration,
                sub_mode: subMode,
              }),
            ],
            { type: "application/json" }
          )
        );
      }
    });

    subBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        subMode = btn.dataset.subMode || "both";
        syncSubtitleTrack();
        saveProgress(true);
      });
    });

    epBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        const nextEp = parseInt(btn.dataset.episodeBtn, 10);
        const nextStream = btn.dataset.streamUrl;
        const nextTitle = btn.dataset.epTitle || "";
        if (!nextStream) return;
        currentEp = nextEp;
        epBtns.forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", active ? "true" : "false");
        });
        video.src = nextStream;
        video.currentTime = 0;
        syncSubtitleTrack();
        video.play().catch(() => {});
        const nowPlaying = document.getElementById("now-playing-ep");
        if (nowPlaying && nextTitle) nowPlaying.textContent = nextTitle;
        const url = new URL(window.location.href);
        url.searchParams.set("ep", String(nextEp));
        window.history.replaceState({}, "", url.toString());
      });
    });

    if (speedSel) {
      speedSel.addEventListener("change", () => {
        video.playbackRate = parseFloat(speedSel.value) || 1;
      });
    }

    if (fullscreenBtn) {
      fullscreenBtn.addEventListener("click", () => {
        const wrap = video.closest(".video-wrap") || video;
        if (!document.fullscreenElement) {
          wrap.requestFullscreen?.().catch(() => {});
        } else {
          document.exitFullscreen?.().catch(() => {});
        }
      });
    }

    document.addEventListener("keydown", (e) => {
      const tag = e.target?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      if (e.code === "Space") {
        e.preventDefault();
        if (video.paused) video.play().catch(() => {});
        else video.pause();
      } else if (e.code === "ArrowRight") {
        video.currentTime = Math.min(video.duration || 0, video.currentTime + 10);
      } else if (e.code === "ArrowLeft") {
        video.currentTime = Math.max(0, video.currentTime - 10);
      } else if (e.key === "c" || e.key === "C") {
        const order = ["both", "vi", "en", "off"];
        subMode = order[(order.indexOf(subMode) + 1) % order.length];
        syncSubtitleTrack();
      } else if (e.key === "f" || e.key === "F") {
        fullscreenBtn?.click();
      }
    });

    // Review Submission
    const reviewForm = document.getElementById("review-form");
    const ratingInput = document.getElementById("review-rating");
    const starBtns = document.querySelectorAll("[data-star]");
    starBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        const val = parseInt(btn.dataset.star, 10);
        if (ratingInput) ratingInput.value = String(val);
        starBtns.forEach((s) =>
          s.classList.toggle("is-on", parseInt(s.dataset.star, 10) <= val)
        );
      });
    });

    if (reviewForm) {
      reviewForm.addEventListener("submit", async (e) => {
        e.preventDefault();
        const author = document.getElementById("review-author").value.trim();
        const comment = document.getElementById("review-comment").value.trim();
        const rating = parseInt(ratingInput?.value || "5", 10);
        const msg = document.getElementById("review-msg");

        try {
          const updated = await apiJson(`/api/movies/${encodeURIComponent(movieId)}/reviews`, {
            method: "POST",
            body: JSON.stringify({ author, rating, comment }),
          });
          const list = document.getElementById("review-list");
          if (list && updated && Array.isArray(updated.reviews)) {
            list.innerHTML = updated.reviews
              .map(
                (r) => `<div class="review-card">
                <div class="review-head">
                  <span class="review-author">${esc(r.author)}</span>
                  <span class="review-score">${esc(r.rating)} / 5 sao</span>
                </div>
                <p class="review-body">${esc(r.comment)}</p>
              </div>`
              )
              .join("");
          }
          const scoreEl = document.getElementById("detail-rating");
          if (scoreEl && updated) scoreEl.textContent = `${Number(updated.rating).toFixed(1)} / 10`;
          reviewForm.reset();
          if (msg) {
            msg.textContent = "Đã đăng đánh giá mới.";
            msg.classList.remove("is-error");
          }
        } catch (err) {
          if (msg) {
            msg.textContent = err.message;
            msg.classList.add("is-error");
          }
        }
      });
    }
  }

  // Studio Page: TMDB/Archive Import + Add Movie Form
  function initStudioPage() {
    const tmdbForm = document.getElementById("tmdb-search-form");
    const tmdbResults = document.getElementById("tmdb-results");
    if (tmdbForm && tmdbResults) {
      const runSearch = async (query) => {
        tmdbResults.innerHTML = '<div class="empty-state">Đang truy vấn kho dữ liệu...</div>';
        try {
          const data = await apiJson(`/api/tmdb/search?q=${encodeURIComponent(query)}`);
          if (!data.items || data.items.length === 0) {
            tmdbResults.innerHTML = '<div class="empty-state">Không có kết quả trùng khớp.</div>';
            return;
          }
          const badgeSource =
            data.source === "tmdb-live" ? "Nguồn TMDB trực tiếp" : "Kho mở rộng tích hợp";
          tmdbResults.innerHTML =
            `<p class="section-sub" style="margin-bottom: 12px;">${esc(badgeSource)} (${data.items.length} kết quả)</p>` +
            data.items
              .map(
                (item) => `<div class="review-card" style="margin-bottom: 10px;">
                <div class="review-head">
                  <span class="review-author">${esc(item.title)} (${esc(item.year)})</span>
                  <span class="review-score">${item.kind === "series" ? "Phim bộ" : "Phim lẻ"}</span>
                </div>
                <p class="review-body" style="margin-bottom: 10px;">${esc(item.overview)}</p>
                ${
                  item.already_in_catalog
                    ? '<span class="status-note">Đã có trong rạp</span>'
                    : `<button type="button" class="btn btn--subtle" data-tmdb-import="${esc(item.tmdb_id)}" data-tmdb-kind="${esc(item.kind)}">Nhập vào rạp</button>`
                }
              </div>`
              )
              .join("");
        } catch (err) {
          tmdbResults.innerHTML = `<div class="empty-state">${esc(err.message)}</div>`;
        }
      };

      tmdbForm.addEventListener("submit", (e) => {
        e.preventDefault();
        const q = document.getElementById("tmdb-query").value.trim();
        runSearch(q);
      });

      tmdbResults.addEventListener("click", async (e) => {
        const importBtn = e.target.closest("[data-tmdb-import]");
        if (!importBtn) return;
        const tmdbId = parseInt(importBtn.dataset.tmdbImport, 10);
        const kind = importBtn.dataset.tmdbKind || "movie";
        importBtn.disabled = true;
        importBtn.textContent = "Đang nhập...";
        try {
          await apiJson("/api/tmdb/import", {
            method: "POST",
            body: JSON.stringify({ tmdb_id: tmdbId, kind }),
          });
          importBtn.outerHTML = '<span class="status-note">Đã nhập thành công</span>';
        } catch (err) {
          importBtn.disabled = false;
          importBtn.textContent = "Thử lại";
          console.error(err);
        }
      });
    }

    const createForm = document.getElementById("create-movie-form");
    if (createForm) {
      createForm.addEventListener("submit", async (e) => {
        e.preventDefault();
        const msg = document.getElementById("create-movie-msg");
        const genresRaw = document.getElementById("m-genres").value;
        const payload = {
          title: document.getElementById("m-title").value.trim(),
          original_title: document.getElementById("m-original").value.trim(),
          year: parseInt(document.getElementById("m-year").value || "2026", 10),
          kind: document.getElementById("m-kind").value,
          genres: genresRaw
            .split(",")
            .map((s) => s.trim())
            .filter(Boolean),
          runtime_min: parseInt(document.getElementById("m-runtime").value || "105", 10),
          director: document.getElementById("m-director").value.trim(),
          country: document.getElementById("m-country").value.trim(),
          tagline: document.getElementById("m-tagline").value.trim(),
          overview: document.getElementById("m-overview").value.trim(),
          poster_url: document.getElementById("m-poster").value.trim(),
          backdrop_url: document.getElementById("m-poster").value.trim(),
          stream_url: document.getElementById("m-stream").value.trim(),
        };

        try {
          const movie = await apiJson("/api/movies", {
            method: "POST",
            body: JSON.stringify(payload),
          });
          if (msg) {
            msg.textContent = `Đã thêm "${movie.title}" thành công.`;
            msg.classList.remove("is-error");
          }
          createForm.reset();
          const tbody = document.getElementById("studio-catalog-body");
          if (tbody) {
            const tr = document.createElement("tr");
            tr.innerHTML = `<td><a href="/title/${esc(movie.id)}">${esc(movie.title)}</a></td>
              <td>${movie.kind === "series" ? "Phim bộ" : "Phim lẻ"}</td>
              <td>${esc(movie.year)}</td>
              <td>${Number(movie.rating).toFixed(1)}</td>
              <td><button type="button" class="btn btn--danger" data-delete-movie="${esc(movie.id)}" data-movie-title="${esc(movie.title)}">Xóa</button></td>`;
            tbody.prepend(tr);
          }
        } catch (err) {
          if (msg) {
            msg.textContent = err.message;
            msg.classList.add("is-error");
          }
        }
      });
    }
  }

  initCatalogPage();
  initHeaderSearchRedirect();
  initPlayerPage();
  initStudioPage();
})();

