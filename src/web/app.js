(() => {
  "use strict";

  const state = {
    info: null,
    library: null,
    persistent: { profiles: ["Ev"], progress: {} },
    activeProfile: localStorage.getItem("ms_profile") || "Ev",
    activeTab: "home",
    searchQuery: "",
    activeSeries: null,
    activeSeason: null,
    playingItem: null,
    nextEpisode: null,
    playMode: "direct",
    streamOffset: 0,
    lastProgressSave: 0,
    subSizeIdx: 1,
    heroTarget: null,
  };

  const SUB_SIZES = ["sub-size-sm", "sub-size-md", "sub-size-lg"];
  const $ = (id) => document.getElementById(id);

  function showToast(msg, ms = 3200) {
    const el = $("toast");
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(showToast._timer);
    showToast._timer = setTimeout(() => el.classList.add("hidden"), ms);
  }

  function gradClass(id) {
    let sum = 0;
    for (let i = 0; i < id.length; i++) sum += id.charCodeAt(i);
    return `grad-${sum % 8}`;
  }

  function formatBytes(bytes) {
    if (!bytes) return "";
    const gb = bytes / (1024 ** 3);
    if (gb >= 1) return `${gb.toFixed(1)} GB`;
    const mb = bytes / (1024 ** 2);
    return `${Math.round(mb)} MB`;
  }

  function formatTime(sec) {
    const s = Math.max(0, Math.floor(sec || 0));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const r = s % 60;
    if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
    return `${m}:${String(r).padStart(2, "0")}`;
  }

  function progressFor(mediaId) {
    const key = `${state.activeProfile}::${mediaId}`;
    return state.persistent.progress[key] || null;
  }

  function itemById(mediaId) {
    if (!state.library) return null;
    for (const m of state.library.movies || []) {
      if (m.id === mediaId) return m;
    }
    for (const v of state.library.videos || []) {
      if (v.id === mediaId) return v;
    }
    for (const s of state.library.series || []) {
      for (const se of s.seasons || []) {
        for (const ep of se.episodes || []) {
          if (ep.id === mediaId) return ep;
        }
      }
    }
    return null;
  }

  function findNextEpisode(item) {
    if (!item || item.category !== "series" || !state.library) return null;
    for (const s of state.library.series || []) {
      if (s.name !== item.series_name) continue;
      const flat = [];
      for (const se of s.seasons || []) {
        for (const ep of se.episodes || []) flat.push(ep);
      }
      const idx = flat.findIndex((e) => e.id === item.id);
      if (idx >= 0 && idx + 1 < flat.length) return flat[idx + 1];
    }
    return null;
  }

  async function apiJson(url, opts = {}) {
    const resp = await fetch(url, opts);
    if (resp.status === 401) {
      $("pin-overlay").classList.remove("hidden");
      $("pin-input").focus();
      throw new Error("unauthorized");
    }
    if (!resp.ok) {
      let msg = `HTTP ${resp.status}`;
      try {
        const j = await resp.json();
        if (j.error) msg = j.error;
      } catch (_) {}
      throw new Error(msg);
    }
    return resp.json();
  }

  async function bootstrap() {
    try {
      const auth = await fetch("/api/auth/status").then((r) => r.json());
      if (auth.pin_required && !auth.authenticated) {
        $("pin-overlay").classList.remove("hidden");
        $("pin-input").focus();
        return;
      }
      await loadAll();
    } catch (e) {
      if (e.message !== "unauthorized") showToast("Sunucuya bağlanılamadı");
    }
  }

  async function loadAll() {
    const [info, library, persistent] = await Promise.all([
      apiJson("/api/info"),
      apiJson("/api/library"),
      apiJson("/api/state"),
    ]);
    state.info = info;
    state.library = library;
    state.persistent = persistent;
    if (!state.persistent.profiles.includes(state.activeProfile)) {
      state.activeProfile = state.persistent.profiles[0] || "Ev";
      localStorage.setItem("ms_profile", state.activeProfile);
    }
    renderProfiles();
    render();
  }

  function renderProfiles() {
    const sel = $("profile-select");
    sel.replaceChildren();
    for (const name of state.persistent.profiles) {
      const opt = document.createElement("option");
      opt.value = name;
      opt.textContent = name;
      if (name === state.activeProfile) opt.selected = true;
      sel.appendChild(opt);
    }
  }

  function createPosterNode(posterId, title, badgeText) {
    const wrap = document.createElement("div");
    wrap.className = "poster-wrap";

    const fallback = document.createElement("div");
    fallback.className = `poster-fallback ${gradClass(posterId || title)}`;
    const fTitle = document.createElement("span");
    fTitle.textContent = title;
    fallback.appendChild(fTitle);

    const img = document.createElement("img");
    img.className = "poster-img";
    img.loading = "lazy";
    img.alt = title;
    img.src = `/api/poster/${encodeURIComponent(posterId)}`;
    img.addEventListener("error", () => {
      img.remove();
      wrap.prepend(fallback);
    });
    wrap.appendChild(img);

    if (badgeText) {
      const pill = document.createElement("span");
      pill.className = "format-pill";
      pill.textContent = badgeText;
      wrap.appendChild(pill);
    }
    return wrap;
  }

  function createMediaCard(item) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "media-card";
    btn.dataset.kind = "media";

    const displayTitle =
      item.category === "series" && item.series_name
        ? `${item.series_name} S${String(item.season || 1).padStart(2, "0")}E${String(item.episode || 1).padStart(2, "0")}`
        : item.title;

    const posterWrap = createPosterNode(item.id, displayTitle, item.extension);
    const prog = progressFor(item.id);
    if (prog && prog.duration > 0 && prog.position > 3) {
      const bar = document.createElement("progress");
      bar.className = "card-progress";
      bar.max = 100;
      bar.value = Math.min(100, Math.round((prog.position / prog.duration) * 100));
      posterWrap.appendChild(bar);
    }

    const body = document.createElement("div");
    body.className = "card-body";
    const t = document.createElement("div");
    t.className = "card-title";
    t.textContent = displayTitle;
    const sub = document.createElement("div");
    sub.className = "card-sub";
    const parts = [];
    if (item.year) parts.push(String(item.year));
    if (item.category === "series" && item.title) parts.push(item.title);
    if (item.size_bytes) parts.push(formatBytes(item.size_bytes));
    sub.textContent = parts.join(" • ") || item.extension.toUpperCase();

    body.append(t, sub);
    btn.append(posterWrap, body);
    btn.addEventListener("click", () => openPlayer(item));
    return btn;
  }

  function createSeriesCard(series) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "media-card";
    btn.dataset.kind = "series";

    const posterWrap = createPosterNode(
      series.poster_item_id,
      series.name,
      `${series.episode_count} BL`
    );

    const body = document.createElement("div");
    body.className = "card-body";
    const t = document.createElement("div");
    t.className = "card-title";
    t.textContent = series.name;
    const sub = document.createElement("div");
    sub.className = "card-sub";
    sub.textContent = `${series.seasons.length} Sezon • ${series.episode_count} Bölüm`;

    body.append(t, sub);
    btn.append(posterWrap, body);
    btn.addEventListener("click", () => openSeriesModal(series));
    return btn;
  }

  function getContinueWatching() {
    const prefix = `${state.activeProfile}::`;
    const entries = [];
    for (const [key, prog] of Object.entries(state.persistent.progress || {})) {
      if (!key.startsWith(prefix)) continue;
      if (prog.watched || prog.position < 5) continue;
      const mediaId = key.slice(prefix.length);
      const item = itemById(mediaId);
      if (item) entries.push({ item, updated: prog.updated_at || 0 });
    }
    entries.sort((a, b) => b.updated - a.updated);
    return entries.slice(0, 15).map((e) => e.item);
  }

  function matchesSearch(text) {
    if (!state.searchQuery) return true;
    return (text || "").toLocaleLowerCase("tr").includes(state.searchQuery);
  }

  function renderHero(continueItems) {
    const hero = $("hero");
    if (state.searchQuery || state.activeTab !== "home") {
      hero.classList.add("hidden");
      return;
    }

    let target = null;
    let badge = "";
    let title = "";
    let meta = "";

    if (continueItems.length > 0) {
      const it = continueItems[0];
      const prog = progressFor(it.id);
      target = { type: "media", item: it };
      badge = "İZLEMEYE DEVAM ET";
      title = it.category === "series" && it.series_name ? it.series_name : it.title;
      meta = prog ? `${formatTime(prog.position)} konumundan devam et • ${it.extension.toUpperCase()}` : it.extension.toUpperCase();
    } else if (state.library.movies.length > 0) {
      const it = state.library.movies[0];
      target = { type: "media", item: it };
      badge = "ÖNE ÇIKAN FİLM";
      title = it.title;
      meta = [it.year, it.extension.toUpperCase(), formatBytes(it.size_bytes)].filter(Boolean).join(" • ");
    } else if (state.library.series.length > 0) {
      const s = state.library.series[0];
      target = { type: "series", item: s };
      badge = "ÖNE ÇIKAN DİZİ";
      title = s.name;
      meta = `${s.seasons.length} Sezon • ${s.episode_count} Bölüm`;
    } else if (state.library.videos.length > 0) {
      const it = state.library.videos[0];
      target = { type: "media", item: it };
      badge = "VİDEO";
      title = it.title;
      meta = [it.extension.toUpperCase(), formatBytes(it.size_bytes)].filter(Boolean).join(" • ");
    }

    if (!target) {
      hero.classList.add("hidden");
      return;
    }
    state.heroTarget = target;
    $("hero-badge").textContent = badge;
    $("hero-title").textContent = title;
    $("hero-meta").textContent = meta;
    $("hero-info-btn").textContent = target.type === "series" ? "Bölümler" : "Detaylar";
    hero.classList.remove("hidden");
  }

  function addSection(container, title, cards, asGrid = false) {
    if (!cards.length) return;
    const sec = document.createElement("section");
    sec.className = "section-block";
    const h = document.createElement("h2");
    h.textContent = title;
    const list = document.createElement("div");
    list.className = asGrid ? "card-grid" : "card-row";
    for (const c of cards) list.appendChild(c);
    sec.append(h, list);
    container.appendChild(sec);
  }

  function render() {
    if (!state.library) return;
    const container = $("sections-container");
    container.replaceChildren();

    const total =
      (state.library.movies?.length || 0) +
      (state.library.series?.length || 0) +
      (state.library.videos?.length || 0);

    if (total === 0) {
      $("hero").classList.add("hidden");
      $("empty-state").classList.remove("hidden");
      return;
    }
    $("empty-state").classList.add("hidden");

    const cont = getContinueWatching();
    renderHero(cont);

    const q = state.searchQuery;
    const movies = (state.library.movies || []).filter((m) => matchesSearch(m.title));
    const series = (state.library.series || []).filter((s) => matchesSearch(s.name));
    const videos = (state.library.videos || []).filter((v) => matchesSearch(v.title));

    if (q) {
      const allCards = [
        ...movies.map(createMediaCard),
        ...series.map(createSeriesCard),
        ...videos.map(createMediaCard),
      ];
      addSection(container, `Arama Sonuçları (${allCards.length})`, allCards, true);
      return;
    }

    if (state.activeTab === "movies") {
      addSection(container, `Filmler (${movies.length})`, movies.map(createMediaCard), true);
    } else if (state.activeTab === "series") {
      addSection(container, `Diziler (${series.length})`, series.map(createSeriesCard), true);
    } else if (state.activeTab === "videos") {
      addSection(container, `Videolar (${videos.length})`, videos.map(createMediaCard), true);
    } else {
      if (cont.length) addSection(container, "İzlemeye Devam Et", cont.map(createMediaCard));
      if (movies.length) addSection(container, "Filmler", movies.map(createMediaCard));
      if (series.length) addSection(container, "Diziler", series.map(createSeriesCard));
      if (videos.length) addSection(container, "Videolar", videos.map(createMediaCard));
      const recent = (state.library.recent || []).slice(0, 15);
      if (recent.length) addSection(container, "Yeni Eklenenler", recent.map(createMediaCard));
    }
  }

  /* Series Modal */
  function openSeriesModal(series) {
    state.activeSeries = series;
    state.activeSeason = series.seasons[0]?.season ?? 1;
    $("series-modal-title").textContent = series.name;
    $("series-modal-meta").textContent = `${series.seasons.length} Sezon • ${series.episode_count} Bölüm`;
    renderSeriesSeasons();
    $("series-modal").classList.remove("hidden");
  }

  function renderSeriesSeasons() {
    const series = state.activeSeries;
    if (!series) return;
    const tabs = $("season-tabs");
    tabs.replaceChildren();
    for (const se of series.seasons) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = `btn ${se.season === state.activeSeason ? "btn-primary" : "btn-ghost"}`;
      b.textContent = `${se.season}. Sezon`;
      b.addEventListener("click", () => {
        state.activeSeason = se.season;
        renderSeriesSeasons();
      });
      tabs.appendChild(b);
    }

    const epList = $("episode-list");
    epList.replaceChildren();
    const active = series.seasons.find((s) => s.season === state.activeSeason);
    for (const ep of active?.episodes || []) {
      const row = document.createElement("button");
      row.type = "button";
      row.className = "episode-row";
      const info = document.createElement("div");
      info.className = "episode-info";
      const title = document.createElement("span");
      title.className = "episode-title";
      title.textContent = `Bölüm ${ep.episode || "?"} — ${ep.title}`;
      const meta = document.createElement("span");
      meta.className = "muted";
      const prog = progressFor(ep.id);
      const parts = [ep.extension.toUpperCase(), formatBytes(ep.size_bytes)];
      if (prog && prog.watched) parts.push("İzlendi");
      else if (prog && prog.position > 5) parts.push(`${formatTime(prog.position)} kaldı`);
      meta.textContent = parts.filter(Boolean).join(" • ");
      info.append(title, meta);
      const playGlyph = document.createElement("span");
      playGlyph.textContent = "▶";
      row.append(info, playGlyph);
      row.addEventListener("click", () => {
        $("series-modal").classList.add("hidden");
        openPlayer(ep);
      });
      epList.appendChild(row);
    }
  }

  /* Video Player */
  function openPlayer(item) {
    state.playingItem = item;
    state.nextEpisode = findNextEpisode(item);
    state.streamOffset = 0;

    $("player-title").textContent =
      item.category === "series" && item.series_name
        ? `${item.series_name} — S${String(item.season || 1).padStart(2, "0")}E${String(item.episode || 1).padStart(2, "0")} ${item.title}`
        : item.title;
    $("player-subtitle-meta").textContent = [item.year, item.extension.toUpperCase(), formatBytes(item.size_bytes)]
      .filter(Boolean)
      .join(" • ");

    $("player-next-btn").classList.toggle("hidden", !state.nextEpisode);

    // Choose safest default playback mode.
    const ffmpegOk = Boolean(state.info?.ffmpeg_available);
    if (item.browser_native) {
      state.playMode = "direct";
    } else if (ffmpegOk) {
      state.playMode = "copy";
    } else {
      state.playMode = "direct";
    }
    $("player-mode-select").value = state.playMode;
    $("player-mode-select").querySelector('option[value="copy"]').disabled = !ffmpegOk;
    $("player-mode-select").querySelector('option[value="transcode"]').disabled = !ffmpegOk;

    const prog = progressFor(item.id);
    const startAt = prog && !prog.watched && prog.position > 5 ? prog.position : 0;

    $("player-overlay").classList.remove("hidden");
    loadVideoSource(startAt);
  }

  function showPlayerNotice(text) {
    const el = $("player-notice");
    if (!text) {
      el.classList.add("hidden");
      return;
    }
    el.textContent = text;
    el.classList.remove("hidden");
  }

  function loadVideoSource(startAt = 0) {
    const item = state.playingItem;
    if (!item) return;
    const video = $("video-el");

    // Clear previous tracks.
    for (const tr of Array.from(video.querySelectorAll("track"))) tr.remove();
    const subSel = $("player-sub-select");
    subSel.replaceChildren();
    const offOpt = document.createElement("option");
    offOpt.value = "-1";
    offOpt.textContent = "Altyazı Kapalı";
    subSel.appendChild(offOpt);

    for (const sub of item.subtitles || []) {
      const track = document.createElement("track");
      track.kind = "subtitles";
      track.label = sub.label;
      track.srclang = sub.lang;
      track.src = `/api/subtitle/${encodeURIComponent(item.id)}/${sub.index}`;
      video.appendChild(track);

      const opt = document.createElement("option");
      opt.value = String(sub.index);
      opt.textContent = sub.label;
      subSel.appendChild(opt);
    }

    if (state.playMode === "direct") {
      state.streamOffset = 0;
      video.src = `/api/stream/${encodeURIComponent(item.id)}`;
      if (!item.browser_native && !state.info?.ffmpeg_available) {
        showPlayerNotice(
          `${item.extension.toUpperCase()} tarayıcıda desteklenmeyebilir. Sunucuya FFmpeg kurarak otomatik dönüştürmeyi açabilirsiniz.`
        );
      } else {
        showPlayerNotice("");
      }
      if (startAt > 0) {
        const onMeta = () => {
          video.removeEventListener("loadedmetadata", onMeta);
          if (startAt < video.duration - 2) video.currentTime = startAt;
        };
        video.addEventListener("loadedmetadata", onMeta);
      }
    } else {
      state.streamOffset = startAt;
      video.src = `/api/transcode/${encodeURIComponent(item.id)}?t=${encodeURIComponent(String(startAt))}&mode=${encodeURIComponent(state.playMode)}`;
      showPlayerNotice(
        state.playMode === "copy"
          ? "FFmpeg Hızlı Dönüştürme aktif (görüntü oynatılmazsa Tam Dönüştür seçin)."
          : "FFmpeg Tam Dönüştürme (H.264/AAC) aktif."
      );
      setTimeout(() => showPlayerNotice(""), 4500);
    }

    video.play().catch(() => {});
  }

  function applySubtitleSelection(val) {
    const video = $("video-el");
    const tracks = video.textTracks;
    for (let i = 0; i < tracks.length; i++) {
      tracks[i].mode = String(i) === String(val) ? "showing" : "disabled";
    }
  }

  async function saveProgress(force = false) {
    const item = state.playingItem;
    if (!item) return;
    const now = Date.now();
    if (!force && now - state.lastProgressSave < 10_000) return;
    state.lastProgressSave = now;

    const video = $("video-el");
    const pos = state.streamOffset + (video.currentTime || 0);
    const dur = Number.isFinite(video.duration) && video.duration > 0
      ? state.streamOffset + video.duration
      : 0;
    if (!Number.isFinite(pos) || pos < 1) return;

    const key = `${state.activeProfile}::${item.id}`;
    state.persistent.progress[key] = {
      position: pos,
      duration: dur,
      updated_at: Math.floor(now / 1000),
      watched: dur > 0 && pos / dur >= 0.92,
    };

    try {
      await fetch("/api/progress", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          profile: state.activeProfile,
          media_id: item.id,
          position: pos,
          duration: dur,
        }),
      });
    } catch (_) {}
  }

  function closePlayer() {
    saveProgress(true);
    const video = $("video-el");
    video.pause();
    video.removeAttribute("src");
    video.load();
    state.playingItem = null;
    $("player-overlay").classList.add("hidden");
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    render();
  }

  /* Event Wiring */
  $("logo-btn").addEventListener("click", () => {
    state.activeTab = "home";
    state.searchQuery = "";
    $("search-input").value = "";
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.toggle("active", b.dataset.tab === "home"));
    render();
  });

  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.activeTab = btn.dataset.tab;
      document.querySelectorAll(".nav-btn").forEach((b) => b.classList.toggle("active", b === btn));
      render();
    });
  });

  $("search-input").addEventListener("input", (e) => {
    state.searchQuery = e.target.value.trim().toLocaleLowerCase("tr");
    render();
  });

  $("profile-select").addEventListener("change", (e) => {
    state.activeProfile = e.target.value;
    localStorage.setItem("ms_profile", state.activeProfile);
    render();
  });

  $("add-profile-btn").addEventListener("click", () => {
    $("profile-error").classList.add("hidden");
    $("profile-name-input").value = "";
    $("profile-modal").classList.remove("hidden");
    $("profile-name-input").focus();
  });
  $("profile-close-btn").addEventListener("click", () => $("profile-modal").classList.add("hidden"));
  $("profile-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    try {
      const res = await apiJson("/api/profiles", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ name: $("profile-name-input").value }),
      });
      state.persistent.profiles = res.profiles;
      state.activeProfile = res.name;
      localStorage.setItem("ms_profile", state.activeProfile);
      renderProfiles();
      $("profile-modal").classList.add("hidden");
      showToast(`Profil oluşturuldu: ${res.name}`);
      render();
    } catch (err) {
      $("profile-error").textContent = err.message;
      $("profile-error").classList.remove("hidden");
    }
  });

  async function triggerRescan() {
    showToast("Medya klasörü taranıyor...");
    try {
      const res = await apiJson("/api/rescan", { method: "POST" });
      state.library = await apiJson("/api/library");
      state.info = await apiJson("/api/info");
      render();
      showToast(`Tarama tamamlandı: ${res.media_count} içerik (${res.rejected_count} reddedildi)`);
    } catch (_) {
      showToast("Tarama sırasında hata oluştu");
    }
  }
  $("rescan-btn").addEventListener("click", triggerRescan);
  $("empty-rescan-btn").addEventListener("click", triggerRescan);

  $("info-btn").addEventListener("click", async () => {
    try {
      state.info = await apiJson("/api/info");
    } catch (_) {}
    const i = state.info;
    if (i) {
      $("info-lan-url").textContent = i.lan_url;
      $("info-media-count").textContent = `${i.media_count} dosya`;
      $("info-lan-only").textContent = i.lan_only ? "Aktif (Yalnızca yerel ağ)" : "Devre dışı";
      $("info-ffmpeg").textContent = i.ffmpeg_available ? "Aktif" : "Kurulu değil";
      $("info-pin").textContent = i.pin_enabled ? "Açık" : "Kapalı";
      $("info-rejected").textContent = String(i.rejected_count || 0);
      $("info-sha256").textContent = i.binary_sha256;
    }
    $("info-modal").classList.remove("hidden");
  });
  $("info-close-btn").addEventListener("click", () => $("info-modal").classList.add("hidden"));
  $("series-close-btn").addEventListener("click", () => $("series-modal").classList.add("hidden"));

  $("hero-play-btn").addEventListener("click", () => {
    const t = state.heroTarget;
    if (!t) return;
    if (t.type === "series") openSeriesModal(t.item);
    else openPlayer(t.item);
  });
  $("hero-info-btn").addEventListener("click", () => {
    const t = state.heroTarget;
    if (!t) return;
    if (t.type === "series") openSeriesModal(t.item);
    else $("info-btn").click();
  });

  $("pin-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    try {
      const resp = await fetch("/api/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ pin: $("pin-input").value }),
      });
      if (!resp.ok) {
        $("pin-error").textContent = "Hatalı PIN kodu.";
        $("pin-error").classList.remove("hidden");
        return;
      }
      $("pin-error").classList.add("hidden");
      $("pin-overlay").classList.add("hidden");
      $("pin-input").value = "";
      await loadAll();
    } catch (_) {
      $("pin-error").textContent = "Bağlantı hatası.";
      $("pin-error").classList.remove("hidden");
    }
  });

  $("player-back-btn").addEventListener("click", closePlayer);
  $("player-mode-select").addEventListener("change", (e) => {
    const cur = state.streamOffset + ($("video-el").currentTime || 0);
    state.playMode = e.target.value;
    loadVideoSource(cur);
  });
  $("player-sub-select").addEventListener("change", (e) => applySubtitleSelection(e.target.value));
  $("player-sub-size-btn").addEventListener("click", () => {
    const video = $("video-el");
    video.classList.remove(SUB_SIZES[state.subSizeIdx]);
    state.subSizeIdx = (state.subSizeIdx + 1) % SUB_SIZES.length;
    video.classList.add(SUB_SIZES[state.subSizeIdx]);
  });
  $("player-next-btn").addEventListener("click", () => {
    if (state.nextEpisode) {
      saveProgress(true);
      openPlayer(state.nextEpisode);
    }
  });
  $("player-fs-btn").addEventListener("click", () => {
    const stage = $("player-overlay");
    if (!document.fullscreenElement) stage.requestFullscreen?.().catch(() => {});
    else document.exitFullscreen?.().catch(() => {});
  });

  const videoEl = $("video-el");
  videoEl.addEventListener("timeupdate", () => saveProgress(false));
  videoEl.addEventListener("pause", () => saveProgress(true));
  videoEl.addEventListener("ended", () => {
    saveProgress(true);
    if (state.nextEpisode) {
      showToast("Sonraki bölüm başlatılıyor...");
      setTimeout(() => openPlayer(state.nextEpisode), 1500);
    }
  });
  videoEl.addEventListener("error", () => {
    if (state.playingItem && state.playMode === "direct" && state.info?.ffmpeg_available) {
      showToast("Doğrudan oynatma başarısız, FFmpeg ile deneniyor...");
      state.playMode = "copy";
      $("player-mode-select").value = "copy";
      loadVideoSource(0);
    } else if (state.playingItem && state.playMode === "copy" && state.info?.ffmpeg_available) {
      showToast("Hızlı dönüştürme başarısız, Tam Dönüştür deneniyor...");
      state.playMode = "transcode";
      $("player-mode-select").value = "transcode";
      loadVideoSource(state.streamOffset);
    } else {
      showPlayerNotice("Video oynatılamadı. Farklı bir oynatma modu deneyin veya FFmpeg kurulumunu kontrol edin.");
    }
  });

  // Global keyboard & Smart TV remote navigation
  document.addEventListener("keydown", (e) => {
    const playerOpen = !$("player-overlay").classList.contains("hidden");
    const tag = (e.target.tagName || "").toLowerCase();
    const typing = tag === "input" || tag === "textarea" || tag === "select";

    if (e.key === "Escape" || (e.key === "Backspace" && !typing)) {
      if (playerOpen) {
        e.preventDefault();
        closePlayer();
      } else if (!$("series-modal").classList.contains("hidden")) {
        e.preventDefault();
        $("series-modal").classList.add("hidden");
      } else if (!$("info-modal").classList.contains("hidden")) {
        e.preventDefault();
        $("info-modal").classList.add("hidden");
      } else if (!$("profile-modal").classList.contains("hidden")) {
        e.preventDefault();
        $("profile-modal").classList.add("hidden");
      }
      return;
    }

    if (playerOpen && !typing) {
      if (e.key === " " || e.key === "k") {
        e.preventDefault();
        if (videoEl.paused) videoEl.play().catch(() => {});
        else videoEl.pause();
      } else if (e.key === "ArrowRight") {
        e.preventDefault();
        videoEl.currentTime = Math.min(videoEl.duration || Infinity, videoEl.currentTime + 10);
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        videoEl.currentTime = Math.max(0, videoEl.currentTime - 10);
      } else if (e.key === "f" || e.key === "F") {
        $("player-fs-btn").click();
      } else if (e.key === "m" || e.key === "M") {
        videoEl.muted = !videoEl.muted;
      } else if (e.key === "c" || e.key === "C") {
        const sel = $("player-sub-select");
        if (sel.options.length > 1) {
          sel.selectedIndex = sel.selectedIndex === 0 ? 1 : 0;
          applySubtitleSelection(sel.value);
        }
      }
      return;
    }

    // Smart TV D-Pad / Arrow key spatial navigation when not typing in an input.
    if (!typing && ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(e.key)) {
      moveFocusSpatially(e);
    }
  });

  function moveFocusSpatially(e) {
    const scope =
      [...document.querySelectorAll(".overlay")].find((el) => !el.classList.contains("hidden")) ||
      document;
    const candidates = Array.from(
      scope.querySelectorAll("button:not([disabled]), input:not([disabled]), select:not([disabled])")
    ).filter((el) => {
      const r = el.getBoundingClientRect();
      return r.width > 0 && r.height > 0;
    });
    if (!candidates.length) return;

    const current = document.activeElement;
    if (!current || !candidates.includes(current)) {
      e.preventDefault();
      candidates[0].focus();
      return;
    }
    const cur = current.getBoundingClientRect();
    const cx = cur.left + cur.width / 2;
    const cy = cur.top + cur.height / 2;

    let best = null;
    let bestScore = Infinity;
    for (const el of candidates) {
      if (el === current) continue;
      const r = el.getBoundingClientRect();
      const ex = r.left + r.width / 2;
      const ey = r.top + r.height / 2;
      const dx = ex - cx;
      const dy = ey - cy;

      if (e.key === "ArrowRight" && dx <= 4) continue;
      if (e.key === "ArrowLeft" && dx >= -4) continue;
      if (e.key === "ArrowDown" && dy <= 4) continue;
      if (e.key === "ArrowUp" && dy >= -4) continue;

      const primary = e.key === "ArrowLeft" || e.key === "ArrowRight" ? Math.abs(dx) : Math.abs(dy);
      const secondary = e.key === "ArrowLeft" || e.key === "ArrowRight" ? Math.abs(dy) : Math.abs(dx);
      const score = primary + secondary * 2.5;
      if (score < bestScore) {
        bestScore = score;
        best = el;
      }
    }
    if (best) {
      e.preventDefault();
      best.focus({ preventScroll: false });
      best.scrollIntoView({ block: "nearest", inline: "nearest" });
    }
  }

  bootstrap();
})();
