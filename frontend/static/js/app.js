(() => {
  "use strict";

  const ICON_CHEVRON =
    '<svg class="cselect-chevron" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>';
  const ICON_CHECK =
    '<svg class="cselect-check" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>';
  const ICON_TOAST_OK =
    '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="m9 12 2 2 4-4"/></svg>';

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

  function showToast(message, isError = false) {
    const region = document.getElementById("toast-region");
    if (!region || !message) return;
    const item = document.createElement("div");
    item.className = isError ? "toast is-error" : "toast";
    item.innerHTML = `${ICON_TOAST_OK}<span>${esc(message)}</span>`;
    region.appendChild(item);
    window.setTimeout(() => {
      item.remove();
    }, 2800);
  }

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

  // Upgrade every native <select> into an accessible custom dark-cellar dropdown
  function enhanceSelects() {
    const selects = document.querySelectorAll("select");
    const instances = [];

    const closeAll = (except = null) => {
      instances.forEach((inst) => {
        if (inst !== except) inst.close();
      });
    };

    selects.forEach((sel) => {
      if (sel.dataset.enhanced === "true") return;
      sel.dataset.enhanced = "true";

      const isBlock = sel.classList.contains("input-control");
      const wrap = document.createElement("div");
      wrap.className = isBlock ? "cselect cselect--block" : "cselect";

      const trigger = document.createElement("button");
      trigger.type = "button";
      trigger.className = "cselect-trigger";
      trigger.setAttribute("aria-haspopup", "listbox");
      trigger.setAttribute("aria-expanded", "false");

      const ariaLabel = sel.getAttribute("aria-label");
      if (ariaLabel) trigger.setAttribute("aria-label", ariaLabel);
      if (sel.id) {
        const label = document.querySelector(`label[for="${sel.id}"]`);
        if (label) {
          if (!label.id) label.id = `${sel.id}-lbl`;
          trigger.setAttribute("aria-labelledby", `${label.id} ${sel.id}-val`);
        }
      }

      const labelSpan = document.createElement("span");
      labelSpan.id = sel.id ? `${sel.id}-val` : "";
      trigger.appendChild(labelSpan);
      trigger.insertAdjacentHTML("beforeend", ICON_CHEVRON);

      const menu = document.createElement("div");
      menu.className = "cselect-menu";
      menu.setAttribute("role", "listbox");
      menu.hidden = true;

      const syncFromNative = () => {
        const opt = sel.options[sel.selectedIndex] || sel.options[0];
        labelSpan.textContent = opt ? opt.textContent : "";
        menu.querySelectorAll(".cselect-option").forEach((btn, idx) => {
          const isSel = idx === sel.selectedIndex;
          btn.setAttribute("aria-selected", isSel ? "true" : "false");
        });
      };

      const buildOptions = () => {
        menu.innerHTML = "";
        Array.from(sel.options).forEach((opt, idx) => {
          const item = document.createElement("button");
          item.type = "button";
          item.className = "cselect-option";
          item.setAttribute("role", "option");
          item.setAttribute("aria-selected", idx === sel.selectedIndex ? "true" : "false");
          item.dataset.value = opt.value;
          item.innerHTML = `<span>${esc(opt.textContent)}</span>${ICON_CHECK}`;
          item.addEventListener("click", () => {
            sel.value = opt.value;
            sel.dispatchEvent(new Event("change", { bubbles: true }));
            syncFromNative();
            inst.close();
            trigger.focus();
          });
          menu.appendChild(item);
        });
        syncFromNative();
      };

      const inst = {
        open() {
          closeAll(inst);
          menu.hidden = false;
          trigger.setAttribute("aria-expanded", "true");
          const active = menu.querySelector('[aria-selected="true"]') || menu.firstElementChild;
          active?.focus();
        },
        close() {
          menu.hidden = true;
          trigger.setAttribute("aria-expanded", "false");
        },
        isOpen() {
          return !menu.hidden;
        },
      };
      instances.push(inst);

      trigger.addEventListener("click", (e) => {
        e.stopPropagation();
        if (inst.isOpen()) inst.close();
        else inst.open();
      });

      trigger.addEventListener("keydown", (e) => {
        if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          inst.open();
        }
      });

      menu.addEventListener("keydown", (e) => {
        const options = Array.from(menu.querySelectorAll(".cselect-option"));
        const idx = options.indexOf(document.activeElement);
        if (e.key === "Escape") {
          e.preventDefault();
          inst.close();
          trigger.focus();
        } else if (e.key === "ArrowDown") {
          e.preventDefault();
          options[(idx + 1) % options.length]?.focus();
        } else if (e.key === "ArrowUp") {
          e.preventDefault();
          options[(idx - 1 + options.length) % options.length]?.focus();
        } else if (e.key === "Home") {
          e.preventDefault();
          options[0]?.focus();
        } else if (e.key === "End") {
          e.preventDefault();
          options[options.length - 1]?.focus();
        }
      });

      sel.parentNode.insertBefore(wrap, sel);
      sel.className = "sr-only";
      sel.tabIndex = -1;
      sel.setAttribute("aria-hidden", "true");
      wrap.appendChild(sel);
      wrap.appendChild(trigger);
      wrap.appendChild(menu);

      sel.addEventListener("change", syncFromNative);
      if (sel.form) {
        sel.form.addEventListener("reset", () => {
          window.setTimeout(syncFromNative, 0);
        });
      }
      buildOptions();
    });

    document.addEventListener("click", (e) => {
      if (!e.target.closest(".cselect")) closeAll();
    });
  }

  function updateWatchlistCountBadge(delta) {
    const badge = document.getElementById("nav-watchlist-count");
    if (!badge) return;
    const cur = parseInt(badge.textContent || "0", 10) || 0;
    badge.textContent = String(Math.max(0, cur + delta));
  }

  function initGlobalShortcuts() {
    const searchInput = document.getElementById("header-search");
    document.addEventListener("keydown", (e) => {
      const tag = e.target?.tagName;
      const typing = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
      if (e.key === "/" && !typing && searchInput) {
        e.preventDefault();
        searchInput.focus();
        searchInput.select();
      } else if (e.key === "Escape" && document.activeElement === searchInput) {
        searchInput.blur();
      }
    });
  }

  // Global delegated handler for watchlist toggles, history removal, and two-step delete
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
        const actualSaved = res && typeof res.in_watchlist === "boolean" ? res.in_watchlist : nextSaved;
        if (actualSaved !== nextSaved) applyState(actualSaved);
        showToast(actualSaved ? "Đã lưu vào danh sách xem sau." : "Đã gỡ khỏi danh sách xem sau.");
        if (document.body.dataset.page === "watchlist" && !actualSaved) {
          const card = wlBtn.closest(".film-card");
          if (card) card.remove();
        }
      } catch (err) {
        applyState(wasSaved);
        updateWatchlistCountBadge(wasSaved ? 1 : -1);
        showToast(err.message || "Không thể cập nhật xem sau.", true);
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
        showToast("Đã xóa mục khỏi lịch sử xem.");
      } catch (err) {
        showToast(err.message || "Lỗi khi xóa lịch sử.", true);
      }
      return;
    }

    const delMovieBtn = event.target.closest("[data-delete-movie]");
    if (delMovieBtn) {
      const movieId = delMovieBtn.dataset.deleteMovie;
      const title = delMovieBtn.dataset.movieTitle || movieId;

      if (delMovieBtn.dataset.confirming !== "true") {
        delMovieBtn.dataset.confirming = "true";
        delMovieBtn.textContent = "Xác nhận xóa?";
        window.setTimeout(() => {
          if (delMovieBtn.isConnected && delMovieBtn.dataset.confirming === "true") {
            delMovieBtn.dataset.confirming = "false";
            delMovieBtn.textContent = "Xóa";
          }
        }, 3500);
        return;
      }

      delMovieBtn.disabled = true;
      delMovieBtn.textContent = "Đang gỡ...";
      try {
        await apiJson(`/api/movies/${encodeURIComponent(movieId)}`, { method: "DELETE" });
        const row = delMovieBtn.closest("tr");
        if (row) row.remove();
        const status = document.getElementById("studio-table-msg");
        const msgText = `Đã gỡ "${title}" khỏi kho phim.`;
        if (status) {
          status.textContent = msgText;
          status.classList.remove("is-error");
        }
        showToast(msgText);
      } catch (err) {
        delMovieBtn.disabled = false;
        delMovieBtn.dataset.confirming = "false";
        delMovieBtn.textContent = "Xóa";
        const status = document.getElementById("studio-table-msg");
        if (status) {
          status.textContent = err.message;
          status.classList.add("is-error");
        }
        showToast(err.message, true);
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
              <img src="${esc(m.poster_url)}" alt="${esc(m.title)}" loading="lazy" referrerpolicy="no-referrer" />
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
        showToast(err.message || "Không thể lọc thư viện phim.", true);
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

  // Screening Room Player, Bilingual Tracks, Theater Dim, History Sync & Reviews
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
    const theaterDimBtn = document.getElementById("theater-dim-btn");
    const embedToggleBtn = document.getElementById("embed-toggle-btn");
    const fullscreenBtn = document.getElementById("fullscreen-btn");
    const resumeBtn = document.getElementById("resume-btn");
    const extLink = document.getElementById("external-stream-link");
    const embedFrame = document.getElementById("cinema-embed");

    let currentStreamUrl = video.dataset.streamUrl || video.getAttribute("src") || "";
    let embedMode = false;
    let activeHls = null;

    const isDirectVideoUrl = (url) =>
      /\.(mp4|m3u8|webm|ogg|mov)(\?|$)/i.test(url) || url.startsWith("/static/media/");

    const applyEmbedMode = (useEmbed) => {
      embedMode = useEmbed;
      if (embedToggleBtn) {
        embedToggleBtn.setAttribute("aria-pressed", useEmbed ? "true" : "false");
        embedToggleBtn.classList.toggle("btn--saved", useEmbed);
      }
      if (!embedFrame) return;
      if (useEmbed) {
        video.pause();
        video.hidden = true;
        embedFrame.hidden = false;
        if (currentStreamUrl && embedFrame.src !== currentStreamUrl) {
          embedFrame.src = currentStreamUrl;
        }
        if (statusEl) {
          statusEl.textContent = "Đang dùng trình phát nhúng (hoặc bấm Mở link gốc nếu nguồn chặn iframe).";
        }
      } else {
        embedFrame.hidden = true;
        embedFrame.removeAttribute("src");
        video.hidden = false;
      }
    };

    const setVideoStream = (streamUrl) => {
      if (!streamUrl) return;
      const emptyBox = document.getElementById("stream-empty-box");
      if (emptyBox) emptyBox.hidden = true;
      currentStreamUrl = streamUrl;
      if (activeHls) {
        activeHls.destroy();
        activeHls = null;
      }
      if (extLink) {
        extLink.href = streamUrl;
      }

      if (!isDirectVideoUrl(streamUrl) && embedFrame) {
        applyEmbedMode(true);
        return;
      }

      applyEmbedMode(false);
      const isHls = /\.m3u8(\?|$)/i.test(streamUrl);
      if (isHls && !video.canPlayType("application/vnd.apple.mpegurl")) {
        video.removeAttribute("src");
        video.load();
        const mountHls = () => {
          if (window.Hls && window.Hls.isSupported()) {
            activeHls = new window.Hls();
            activeHls.on(window.Hls.Events.ERROR, (_ev, data) => {
              if (data?.fatal && statusEl) {
                statusEl.textContent =
                  "Nguồn .m3u8 bị chặn CORS hoặc lỗi tải: hãy thử Chế độ nhúng hoặc Mở link gốc.";
              }
            });
            activeHls.loadSource(streamUrl);
            activeHls.attachMedia(video);
          } else {
            video.src = streamUrl;
          }
        };
        if (window.Hls) {
          mountHls();
        } else {
          const s = document.createElement("script");
          s.src = "https://cdn.jsdelivr.net/npm/hls.js@1/dist/hls.min.js";
          s.onload = mountHls;
          s.onerror = () => {
            if (statusEl) statusEl.textContent = "Không tải được thư viện hls.js.";
          };
          document.head.appendChild(s);
        }
      } else {
        video.src = streamUrl;
      }
    };

    video.addEventListener("error", () => {
      if (statusEl && !embedMode) {
        statusEl.textContent =
          "Trình phát không mở trực tiếp được luồng này: thử bấm Chế độ nhúng hoặc Mở link gốc.";
      }
    });

    if (embedToggleBtn) {
      embedToggleBtn.addEventListener("click", () => {
        applyEmbedMode(!embedMode);
      });
    }

    const updateStreamForm = document.getElementById("update-stream-form");
    if (updateStreamForm) {
      updateStreamForm.addEventListener("submit", async (e) => {
        e.preventDefault();
        const input = document.getElementById("custom-stream-input");
        const nextUrl = input ? input.value.trim() : "";
        if (!nextUrl) return;
        try {
          await apiJson(`/api/movies/${encodeURIComponent(movieId)}/stream`, {
            method: "POST",
            body: JSON.stringify({
              stream_url: nextUrl,
              episode_number: currentEp,
            }),
          });
          setVideoStream(nextUrl);
          if (isDirectVideoUrl(nextUrl)) {
            video.play().catch(() => {});
          }
          showToast("Đã cập nhật URL phát và lưu vào máy.");
        } catch (err) {
          showToast(err.message || "Không thể cập nhật URL phát.", true);
        }
      });
    }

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
    if (
      currentStreamUrl &&
      (/\.m3u8(\?|$)/i.test(currentStreamUrl) || !isDirectVideoUrl(currentStreamUrl))
    ) {
      setVideoStream(currentStreamUrl);
    }

    if (resumeBtn && initialResume > 3) {
      resumeBtn.addEventListener("click", () => {
        video.currentTime = initialResume;
        video.play().catch(() => {});
        resumeBtn.hidden = true;
        showToast(`Đã tua tới mốc ${fmtTime(initialResume)}.`);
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
        setVideoStream(nextStream);
        video.currentTime = 0;
        syncSubtitleTrack();
        video.play().catch(() => {});
        const nowPlaying = document.getElementById("now-playing-ep");
        if (nowPlaying && nextTitle) nowPlaying.textContent = nextTitle;
        const url = new URL(window.location.href);
        url.searchParams.set("ep", String(nextEp));
        window.history.replaceState({}, "", url.toString());
        if (nextTitle) showToast(`Đang phát ${nextTitle}`);
      });
    });

    if (speedSel) {
      speedSel.addEventListener("change", () => {
        video.playbackRate = parseFloat(speedSel.value) || 1;
      });
    }

    if (theaterDimBtn) {
      theaterDimBtn.addEventListener("click", () => {
        const dimmed = document.body.classList.toggle("is-theater-dim");
        theaterDimBtn.setAttribute("aria-pressed", dimmed ? "true" : "false");
        theaterDimBtn.classList.toggle("btn--saved", dimmed);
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

    // Review Star Picker with Hover Preview + Submission
    const reviewForm = document.getElementById("review-form");
    const ratingInput = document.getElementById("review-rating");
    const starBtns = document.querySelectorAll("[data-star]");
    const starRow = document.querySelector(".star-row");

    const paintStars = (chosen, hover = 0) => {
      starBtns.forEach((s) => {
        const n = parseInt(s.dataset.star, 10);
        s.classList.toggle("is-on", n <= chosen);
        s.classList.toggle("is-hover", hover > 0 && n <= hover);
      });
    };

    starBtns.forEach((btn) => {
      btn.addEventListener("mouseenter", () => {
        paintStars(parseInt(ratingInput?.value || "5", 10), parseInt(btn.dataset.star, 10));
      });
      btn.addEventListener("click", () => {
        const val = parseInt(btn.dataset.star, 10);
        if (ratingInput) ratingInput.value = String(val);
        paintStars(val, 0);
      });
    });

    if (starRow) {
      starRow.addEventListener("mouseleave", () => {
        paintStars(parseInt(ratingInput?.value || "5", 10), 0);
      });
    }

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
          if (ratingInput) ratingInput.value = "5";
          paintStars(5, 0);
          if (msg) {
            msg.textContent = "Đã đăng đánh giá mới.";
            msg.classList.remove("is-error");
          }
          showToast("Đã lưu đánh giá của bạn.");
        } catch (err) {
          if (msg) {
            msg.textContent = err.message;
            msg.classList.add("is-error");
          }
          showToast(err.message, true);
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
          const movie = await apiJson("/api/tmdb/import", {
            method: "POST",
            body: JSON.stringify({ tmdb_id: tmdbId, kind }),
          });
          importBtn.outerHTML = '<span class="status-note">Đã nhập thành công</span>';
          showToast(`Đã nhập "${movie.title}" vào kho.`);
        } catch (err) {
          importBtn.disabled = false;
          importBtn.textContent = "Thử lại";
          showToast(err.message || "Không thể nhập phim.", true);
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
          showToast(`Đã thêm "${movie.title}" vào kho.`);
        } catch (err) {
          if (msg) {
            msg.textContent = err.message;
            msg.classList.add("is-error");
          }
          showToast(err.message, true);
        }
      });
    }

    // Batch JSON feed / pasted list importer
    const importJsonForm = document.getElementById("import-json-form");
    if (importJsonForm) {
      importJsonForm.addEventListener("submit", async (e) => {
        e.preventDefault();
        const url = document.getElementById("feed-url")?.value.trim() || "";
        const rawJson = document.getElementById("feed-raw")?.value.trim() || "";
        const defaultKind = document.getElementById("feed-kind")?.value || "movie";
        const msg = document.getElementById("import-json-msg");
        try {
          const res = await apiJson("/api/import/json", {
            method: "POST",
            body: JSON.stringify({ url, raw_json: rawJson, default_kind: defaultKind }),
          });
          const tbody = document.getElementById("studio-catalog-body");
          if (tbody && Array.isArray(res.items)) {
            res.items.forEach((movie) => {
              const tr = document.createElement("tr");
              tr.innerHTML = `<td><a href="/title/${esc(movie.id)}">${esc(movie.title)}</a></td>
                <td>${movie.kind === "series" ? "Phim bộ" : "Phim lẻ"}</td>
                <td>${esc(movie.year)}</td>
                <td>${Number(movie.rating).toFixed(1)}</td>
                <td><button type="button" class="btn btn--danger" data-delete-movie="${esc(movie.id)}" data-movie-title="${esc(movie.title)}">Xóa</button></td>`;
              tbody.prepend(tr);
            });
          }
          const summary = `Đã nhập ${res.imported_count} phim (bỏ qua ${res.skipped_count} trùng/thiếu).`;
          if (msg) {
            msg.textContent = summary;
            msg.classList.remove("is-error");
          }
          showToast(summary);
          importJsonForm.reset();
        } catch (err) {
          if (msg) {
            msg.textContent = err.message;
            msg.classList.add("is-error");
          }
          showToast(err.message, true);
        }
      });
    }

    // Local source bookmark manager
    const sourceForm = document.getElementById("source-link-form");
    const sourceList = document.getElementById("source-link-list");
    if (sourceForm && sourceList) {
      sourceForm.addEventListener("submit", async (e) => {
        e.preventDefault();
        const label = document.getElementById("src-label")?.value.trim() || "";
        const note = document.getElementById("src-note")?.value.trim() || "";
        const url = document.getElementById("src-url")?.value.trim() || "";
        const msg = document.getElementById("source-link-msg");

        try {
          const saved = await apiJson("/api/sources", {
            method: "POST",
            body: JSON.stringify({ label, url, note }),
          });
          const empty = sourceList.querySelector(".empty-state");
          if (empty) empty.remove();

          const noteText = saved.note || "Liên kết lưu cục bộ";
          const card = document.createElement("div");
          card.className = "review-card";
          card.dataset.sourceCard = saved.id;
          card.innerHTML = `<div class="review-head">
              <span class="review-author">${esc(saved.label)}</span>
              <span class="review-score">${esc(saved.created_at)}</span>
            </div>
            <p class="review-body" style="margin-bottom: 10px; word-break: break-all;">${esc(noteText)} / <a href="${esc(saved.url)}" target="_blank" rel="noopener noreferrer">${esc(saved.url)}</a></p>
            <div style="display: flex; gap: 8px; flex-wrap: wrap;">
              <a class="btn btn--subtle" href="${esc(saved.url)}" target="_blank" rel="noopener noreferrer">Mở liên kết</a>
              <button type="button" class="btn btn--subtle" data-fill-feed="${esc(saved.url)}">Nạp vào ô JSON</button>
              <button type="button" class="btn btn--danger" data-delete-source="${esc(saved.id)}">Xóa</button>
            </div>`;
          sourceList.prepend(card);
          sourceForm.reset();
          if (msg) {
            msg.textContent = `Đã lưu liên kết "${saved.label}".`;
            msg.classList.remove("is-error");
          }
          showToast(`Đã lưu "${saved.label}" vào máy.`);
        } catch (err) {
          if (msg) {
            msg.textContent = err.message;
            msg.classList.add("is-error");
          }
          showToast(err.message, true);
        }
      });

      sourceList.addEventListener("click", async (e) => {
        const fillBtn = e.target.closest("[data-fill-feed]");
        if (fillBtn) {
          const feedInput = document.getElementById("feed-url");
          if (feedInput) {
            feedInput.value = fillBtn.dataset.fillFeed || "";
            feedInput.focus();
            showToast("Đã điền URL vào ô nhập JSON.");
          }
          return;
        }
        const delBtn = e.target.closest("[data-delete-source]");
        if (delBtn) {
          const id = delBtn.dataset.deleteSource;
          delBtn.disabled = true;
          try {
            await apiJson(`/api/sources/${encodeURIComponent(id)}`, { method: "DELETE" });
            const card = delBtn.closest("[data-source-card]");
            if (card) card.remove();
            showToast("Đã gỡ liên kết khỏi danh bạ.");
          } catch (err) {
            delBtn.disabled = false;
            showToast(err.message || "Không thể xóa liên kết.", true);
          }
        }
      });
    }
  }

  enhanceSelects();
  initGlobalShortcuts();
  initCatalogPage();
  initHeaderSearchRedirect();
  initPlayerPage();
  initStudioPage();
})();
