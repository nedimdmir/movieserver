(() => {
  "use strict";

  const I18N = window.MS_I18N || { tr: {} };

  function detectBrowserLang() {
    const raw = (navigator.language || "tr").slice(0, 2).toLowerCase();
    return I18N[raw] ? raw : "tr";
  }

  // Case/diacritic-aware search normalization fixing Turkish "I" vs English "i" mismatch.
  function normSearch(text) {
    return (text || "")
      .replace(/\u0130/g, "i") // İ -> i
      .replace(/\u0131/g, "i") // ı -> i
      .toLowerCase();
  }

  const state = {
    lang: localStorage.getItem("ms_lang") || detectBrowserLang(),
    branding: {
      app_name: "MOVIESERVER",
      tagline: "Ev Sinema Sunucusu",
      accent_color: "#e50914",
      bg_color: "#0b0c10",
      splash_enabled: true,
      splash_duration_ms: 2000,
      splash_animation: "cinema",
      has_splash_image: false,
      has_logo_image: false,
    },
    info: null,
    library: null,
    persistent: { profiles: ["Ev"], progress: {}, blocked_tags: {} },
    activeProfile: localStorage.getItem("ms_profile") || "Ev",
    activeTab: "home",
    activeTag: "",
    searchQuery: "",
    activeSeries: null,
    activeSeason: null,
    playingItem: null,
    nextEpisode: null,
    playMode: "direct",
    streamOffset: 0,
    probedDuration: 0,
    probeAudioTracks: [],
    probeSubTracks: [],
    selectedAudioIdx: "",
    selectedSubKey: "-1",
    lastProgressSave: 0,
    subSizeIdx: 1,
    heroTarget: null,
    posterBust: Date.now(),
    brandingBust: Date.now(),
    editingMediaId: null,
    folderCurrentPath: "",
    folderParentPath: null,
    mediaDirs: [],
  };

  const SUB_SIZES = ["sub-size-sm", "sub-size-md", "sub-size-lg"];
  const $ = (id) => document.getElementById(id);

  function t(key) {
    return (I18N[state.lang] && I18N[state.lang][key]) || I18N.tr[key] || key;
  }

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
    return `${Math.round(bytes / (1024 ** 2))} MB`;
  }

  function formatTime(sec) {
    const s = Math.max(0, Math.floor(sec || 0));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const r = s % 60;
    if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
    return `${m}:${String(r).padStart(2, "0")}`;
  }

  function isBlockedForProfile(item) {
    const blocked = (state.persistent.blocked_tags?.[state.activeProfile] || []).map(normSearch);
    if (!blocked.length) return false;
    return (item.tags || []).some((tg) => blocked.includes(normSearch(tg)));
  }

  function allFlatItems(includeBlocked = false) {
    if (!state.library) return [];
    const list = [...(state.library.movies || []), ...(state.library.videos || [])];
    for (const s of state.library.series || []) {
      for (const se of s.seasons || []) {
        for (const ep of se.episodes || []) list.push(ep);
      }
    }
    return includeBlocked ? list : list.filter((it) => !isBlockedForProfile(it));
  }

  function itemById(mediaId, includeBlocked = false) {
    return allFlatItems(includeBlocked).find((it) => it.id === mediaId) || null;
  }

  function progressFor(mediaId) {
    return state.persistent.progress[`${state.activeProfile}::${mediaId}`] || null;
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

  function applyLanguage(lang, persist = false) {
    const valid = I18N[lang] ? lang : "tr";
    state.lang = valid;
    if (persist) localStorage.setItem("ms_lang", valid);
    document.documentElement.lang = valid;
    const sel = $("lang-select");
    if (sel) sel.value = valid;

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      el.setAttribute("placeholder", t(el.dataset.i18nPlaceholder));
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      el.setAttribute("title", t(el.dataset.i18nTitle));
    });
    updateHostBar();
    if (state.library) render();
  }

  function updateHostBar() {
    if (!state.info) return;
    const isAdmin = Boolean(state.info.is_local_admin);
    $("studio-btn").classList.toggle("hidden", !isAdmin);
    $("host-bar").classList.toggle("hidden", !isAdmin);
    $("empty-studio-btn").classList.toggle("hidden", !isAdmin);
    $("rescan-btn").classList.toggle("hidden", !isAdmin);
    $("empty-rescan-btn").classList.toggle("hidden", !isAdmin);
    $("host-lan-url").textContent = state.info.lan_url;

    const alertBtn = $("host-shield-alert-btn");
    const susp = Number(state.info.suspicious_count || 0);
    if (isAdmin && susp > 0) {
      alertBtn.textContent = `⚠ ${susp} ${t("alert_suspicious")}`;
      alertBtn.classList.remove("hidden");
    } else {
      alertBtn.classList.add("hidden");
    }
  }

  /* Branding & Splash Screen */
  function applyBranding(b, reloadCss = false) {
    state.branding = { ...state.branding, ...b };
    const name = state.branding.app_name || "MOVIESERVER";
    document.title = state.branding.tagline ? `${name} — ${state.branding.tagline}` : name;
    $("brand-text").textContent = name;
    $("pin-brand").textContent = name;
    $("splash-title").textContent = name;
    $("splash-tagline").textContent = state.branding.tagline || "";

    const logoEl = $("brand-logo-img");
    const splashLogoEl = $("splash-logo-img");
    const studioLogoEl = $("studio-logo-preview");
    const logoUrl = state.branding.has_logo_image
      ? `/api/branding/image/logo?v=${state.brandingBust}`
      : "/assets/logo.png";
    logoEl.src = logoUrl;
    logoEl.classList.remove("hidden");
    splashLogoEl.src = logoUrl;
    splashLogoEl.classList.remove("hidden");
    studioLogoEl.src = logoUrl;
    studioLogoEl.classList.remove("hidden");

    const fav = $("favicon-link");
    if (fav) fav.href = `/favicon.ico?v=${state.brandingBust}`;
    const favPng = $("favicon-png-link");
    if (favPng) favPng.href = state.branding.has_logo_image ? logoUrl : "/assets/logo.png";

    const sc = $("splash-content");
    if (sc) {
      const anim = ["cinema", "zoom", "pulse", "slide", "none"].includes(state.branding.splash_animation)
        ? state.branding.splash_animation
        : "cinema";
      sc.className = `splash-content anim-${anim}`;
    }

    const splashBgEl = $("splash-bg-img");
    const studioSplashEl = $("studio-splash-preview");
    if (state.branding.has_splash_image) {
      const url = `/api/branding/image/splash?v=${state.brandingBust}`;
      splashBgEl.src = url;
      splashBgEl.classList.remove("hidden");
      studioSplashEl.src = url;
      studioSplashEl.classList.remove("hidden");
    } else {
      splashBgEl.classList.add("hidden");
      studioSplashEl.classList.add("hidden");
    }

    if (reloadCss) {
      $("theme-css").href = `/api/branding/theme.css?v=${Date.now()}`;
    }
  }

  function showSplash(force = false) {
    if (!force && !state.branding.splash_enabled) return;
    const screen = $("splash-screen");
    const sc = $("splash-content");
    if (sc) {
      const anim = ["cinema", "zoom", "pulse", "slide", "none"].includes(state.branding.splash_animation)
        ? state.branding.splash_animation
        : "cinema";
      sc.className = "splash-content";
      void sc.offsetWidth;
      sc.className = `splash-content anim-${anim}`;
    }
    screen.classList.remove("hidden", "closing");
    clearTimeout(showSplash._timer);

    const dismiss = () => {
      clearTimeout(showSplash._timer);
      screen.classList.add("closing");
      setTimeout(() => screen.classList.add("hidden"), 450);
    };
    screen.onclick = dismiss;
    screen.onkeydown = (e) => {
      if (e.key === "Enter" || e.key === " " || e.key === "Escape") dismiss();
    };
    const ms = Math.max(500, Math.min(8000, Number(state.branding.splash_duration_ms) || 2000));
    showSplash._timer = setTimeout(dismiss, ms);
  }

  async function bootstrap() {
    const savedLang = localStorage.getItem("ms_lang");
    applyLanguage(savedLang || detectBrowserLang(), false);

    try {
      const b = await fetch("/api/branding").then((r) => (r.ok ? r.json() : null));
      if (b) {
        applyBranding(b, false);
        showSplash(false);
      }
    } catch (_) {}

    if (!savedLang) {
      $("lang-overlay").classList.remove("hidden");
      const firstBtn = document.querySelector(".lang-pick-btn");
      if (firstBtn) firstBtn.focus();
    }

    try {
      const auth = await fetch("/api/auth/status").then((r) => r.json());
      if (auth.pin_required && !auth.authenticated) {
        $("pin-overlay").classList.remove("hidden");
        $("pin-input").focus();
        return;
      }
      await loadAll();
    } catch (e) {
      if (e.message !== "unauthorized") showToast(t("pin_err"));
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
    updateHostBar();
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
    img.src = `/api/poster/${encodeURIComponent(posterId)}?v=${state.posterBust}`;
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
    const shell = document.createElement("div");
    shell.className = "card-shell";

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "media-card";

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
    const titleEl = document.createElement("div");
    titleEl.className = "card-title";
    titleEl.textContent = displayTitle;
    const sub = document.createElement("div");
    sub.className = "card-sub";
    const parts = [];
    if (item.year) parts.push(String(item.year));
    if (item.tags && item.tags.length) parts.push(item.tags[0]);
    else if (item.category === "series" && item.title) parts.push(item.title);
    if (item.size_bytes) parts.push(formatBytes(item.size_bytes));
    sub.textContent = parts.join(" • ") || item.extension.toUpperCase();

    body.append(titleEl, sub);
    btn.append(posterWrap, body);
    btn.addEventListener("click", () => openPlayer(item));
    shell.appendChild(btn);

    if (state.info?.is_local_admin) {
      const editBtn = document.createElement("button");
      editBtn.type = "button";
      editBtn.className = "card-edit-btn";
      editBtn.textContent = t("edit_btn");
      editBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        openStudio("media", item.id);
      });
      shell.appendChild(editBtn);
    }

    return shell;
  }

  function createSeriesCard(series) {
    const shell = document.createElement("div");
    shell.className = "card-shell";

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "media-card";

    const posterWrap = createPosterNode(
      series.poster_item_id,
      series.name,
      `${series.episode_count} ${t("ep_short")}`
    );

    const body = document.createElement("div");
    body.className = "card-body";
    const titleEl = document.createElement("div");
    titleEl.className = "card-title";
    titleEl.textContent = series.name;
    const sub = document.createElement("div");
    sub.className = "card-sub";
    sub.textContent = `${series.seasons.length} ${t("season_lbl")} • ${series.episode_count} ${t("ep_lbl")}`;

    body.append(titleEl, sub);
    btn.append(posterWrap, body);
    btn.addEventListener("click", () => openSeriesModal(series));
    shell.appendChild(btn);
    return shell;
  }

  function getContinueWatching() {
    const prefix = `${state.activeProfile}::`;
    const entries = [];
    for (const [key, prog] of Object.entries(state.persistent.progress || {})) {
      if (!key.startsWith(prefix)) continue;
      if (prog.watched || prog.position < 5) continue;
      const item = itemById(key.slice(prefix.length));
      if (item) entries.push({ item, updated: prog.updated_at || 0 });
    }
    entries.sort((a, b) => b.updated - a.updated);
    return entries.slice(0, 15).map((e) => e.item);
  }

  function matchesFilter(item) {
    if (isBlockedForProfile(item)) return false;
    if (state.activeTag && !(item.tags || []).includes(state.activeTag)) return false;
    if (!state.searchQuery) return true;
    const hay = normSearch([item.title, item.series_name, item.description, ...(item.tags || [])].filter(Boolean).join(" "));
    return hay.includes(state.searchQuery);
  }

  function renderTagBar() {
    const bar = $("tag-bar");
    const blocked = (state.persistent.blocked_tags?.[state.activeProfile] || []).map(normSearch);
    const tags = (state.library?.tags || []).filter((tg) => !blocked.includes(normSearch(tg)));
    if (!tags.length) {
      bar.classList.add("hidden");
      return;
    }
    bar.replaceChildren();
    const mk = (label, value) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = `tag-filter-btn ${state.activeTag === value ? "active" : ""}`;
      b.textContent = label;
      b.addEventListener("click", () => {
        state.activeTag = value;
        render();
      });
      return b;
    };
    bar.appendChild(mk(t("all_tags"), ""));
    for (const tag of tags) bar.appendChild(mk(tag, tag));
    bar.classList.remove("hidden");
  }

  function renderHero(continueItems) {
    const hero = $("hero");
    if (state.searchQuery || state.activeTag || state.activeTab !== "home") {
      hero.classList.add("hidden");
      return;
    }

    const movies = (state.library.movies || []).filter((m) => !isBlockedForProfile(m));
    const videos = (state.library.videos || []).filter((v) => !isBlockedForProfile(v));
    const series = (state.library.series || []).filter((s) =>
      s.seasons.some((se) => se.episodes.some((ep) => !isBlockedForProfile(ep)))
    );

    let target = null;
    let badge = "";
    let title = "";
    let meta = "";
    let desc = "";
    let tags = [];

    if (continueItems.length > 0) {
      const it = continueItems[0];
      const prog = progressFor(it.id);
      target = { type: "media", item: it };
      badge = t("badge_continue");
      title = it.category === "series" && it.series_name ? it.series_name : it.title;
      meta = prog ? `${formatTime(prog.position)} • ${it.extension.toUpperCase()}` : it.extension.toUpperCase();
      desc = it.description || "";
      tags = it.tags || [];
    } else if (movies.length > 0) {
      const it = movies[0];
      target = { type: "media", item: it };
      badge = t("badge_movie");
      title = it.title;
      meta = [it.year, it.extension.toUpperCase(), formatBytes(it.size_bytes)].filter(Boolean).join(" • ");
      desc = it.description || "";
      tags = it.tags || [];
    } else if (series.length > 0) {
      const s = series[0];
      target = { type: "series", item: s };
      badge = t("badge_series");
      title = s.name;
      meta = `${s.seasons.length} ${t("season_lbl")} • ${s.episode_count} ${t("ep_lbl")}`;
    } else if (videos.length > 0) {
      const it = videos[0];
      target = { type: "media", item: it };
      badge = t("badge_video");
      title = it.title;
      meta = [it.extension.toUpperCase(), formatBytes(it.size_bytes)].filter(Boolean).join(" • ");
      desc = it.description || "";
      tags = it.tags || [];
    }

    if (!target) {
      hero.classList.add("hidden");
      return;
    }
    state.heroTarget = target;
    $("hero-badge").textContent = badge;
    $("hero-title").textContent = title;
    $("hero-meta").textContent = meta;

    const descEl = $("hero-desc");
    if (desc) {
      descEl.textContent = desc;
      descEl.classList.remove("hidden");
    } else {
      descEl.classList.add("hidden");
    }

    const tagsEl = $("hero-tags");
    tagsEl.replaceChildren();
    if (tags.length) {
      for (const tg of tags) {
        const span = document.createElement("span");
        span.className = "tag-pill";
        span.textContent = tg;
        tagsEl.appendChild(span);
      }
      tagsEl.classList.remove("hidden");
    } else {
      tagsEl.classList.add("hidden");
    }

    $("hero-info-btn").textContent = target.type === "series" ? t("episodes_btn") : t("details_btn");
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
      $("tag-bar").classList.add("hidden");
      $("empty-state").classList.remove("hidden");
      return;
    }
    $("empty-state").classList.add("hidden");

    renderTagBar();
    const cont = getContinueWatching();
    renderHero(cont);

    const movies = (state.library.movies || []).filter(matchesFilter);
    const videos = (state.library.videos || []).filter(matchesFilter);
    const series = (state.library.series || []).filter((s) => {
      if (state.activeTag) {
        return s.seasons.some((se) => se.episodes.some(matchesFilter));
      }
      if (!state.searchQuery) return s.seasons.some((se) => se.episodes.some((ep) => !isBlockedForProfile(ep)));
      return (
        normSearch(s.name).includes(state.searchQuery) ||
        s.seasons.some((se) => se.episodes.some(matchesFilter))
      );
    });

    if (state.searchQuery || state.activeTag) {
      const label = state.activeTag ? `${t("tag_prefix")}: ${state.activeTag}` : t("sec_search");
      const allCards = [
        ...movies.map(createMediaCard),
        ...series.map(createSeriesCard),
        ...videos.map(createMediaCard),
      ];
      addSection(container, `${label} (${allCards.length})`, allCards, true);
      return;
    }

    if (state.activeTab === "movies") {
      addSection(container, `${t("sec_movies")} (${movies.length})`, movies.map(createMediaCard), true);
    } else if (state.activeTab === "series") {
      addSection(container, `${t("sec_series")} (${series.length})`, series.map(createSeriesCard), true);
    } else if (state.activeTab === "videos") {
      addSection(container, `${t("sec_videos")} (${videos.length})`, videos.map(createMediaCard), true);
    } else {
      if (cont.length) addSection(container, t("sec_continue"), cont.map(createMediaCard));
      if (movies.length) addSection(container, t("sec_movies"), movies.map(createMediaCard));
      if (series.length) addSection(container, t("sec_series"), series.map(createSeriesCard));
      if (videos.length) addSection(container, t("sec_videos"), videos.map(createMediaCard));
      const recent = (state.library.recent || []).filter((r) => !isBlockedForProfile(r)).slice(0, 15);
      if (recent.length) addSection(container, t("sec_recent"), recent.map(createMediaCard));
    }
  }

  /* Host-Only Admin Studio */
  function renderMediaDirsList(dirs) {
    state.mediaDirs = dirs || [];
    const el = $("studio-media-dirs-list");
    el.replaceChildren();
    for (const dir of state.mediaDirs) {
      const row = document.createElement("div");
      row.className = "folder-chip";
      const span = document.createElement("span");
      span.textContent = `📁 ${dir}`;
      row.appendChild(span);
      if (state.mediaDirs.length > 1) {
        const rm = document.createElement("button");
        rm.type = "button";
        rm.className = "btn btn-ghost btn-sm";
        rm.textContent = t("remove_btn");
        rm.addEventListener("click", () => modifyMediaDirs("remove", dir));
        row.appendChild(rm);
      }
      el.appendChild(row);
    }
  }

  async function modifyMediaDirs(action, path) {
    try {
      const res = await apiJson("/api/admin/media-dirs", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ action, path }),
      });
      renderMediaDirsList(res.media_dirs || []);
      state.library = await apiJson("/api/library");
      state.info = await apiJson("/api/info");
      state.posterBust = Date.now();
      updateHostBar();
      render();
      renderStudioMediaList();
      if (action !== "remove") $("studio-media-dir-input").value = "";
      showToast(`${t("toast_saved")} (${res.media_count})`);
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  }

  function renderStudioRuleProfiles() {
    const sel = $("studio-rule-profile");
    const prev = sel.value || state.activeProfile;
    sel.replaceChildren();
    for (const name of state.persistent.profiles) {
      const opt = document.createElement("option");
      opt.value = name;
      opt.textContent = name;
      if (name === prev) opt.selected = true;
      sel.appendChild(opt);
    }
    const chosen = sel.value || state.persistent.profiles[0] || "Ev";
    $("studio-rule-tags").value = (state.persistent.blocked_tags?.[chosen] || []).join(", ");
  }

  async function openStudio(tab = "setup", editMediaId = null) {
    if (!state.info?.is_local_admin) return;
    $("studio-modal").classList.remove("hidden");
    switchStudioTab(tab);

    try {
      const res = await apiJson("/api/admin/settings");
      renderMediaDirsList(res.media_dirs || (res.media_dir ? [res.media_dir] : []));
      $("studio-lan-url").textContent = state.info.lan_url;
      $("studio-qr-img").src = `/api/qr.svg?v=${Date.now()}`;
      const pinBadge = $("studio-pin-badge");
      pinBadge.textContent = res.pin_enabled ? t("pin_mgmt_on") : t("pin_mgmt_off");
      pinBadge.classList.toggle("pill-ok", Boolean(res.pin_enabled));
      pinBadge.classList.toggle("pill-warn", !res.pin_enabled);
      state.persistent.profiles = res.profiles || state.persistent.profiles;
      state.persistent.blocked_tags = res.blocked_tags || {};
      renderStudioRuleProfiles();
      fillBrandingForm(res.settings.branding);
      renderStudioMediaList();
      if (editMediaId) selectStudioMedia(editMediaId);
      if (tab === "shield") await loadShieldStatus();
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  }

  function switchStudioTab(tab) {
    document.querySelectorAll(".studio-tab").forEach((b) => {
      const active = b.dataset.stab === tab;
      b.classList.toggle("btn-primary", active);
      b.classList.toggle("btn-ghost", !active);
    });
    ["setup", "media", "branding", "shield"].forEach((name) => {
      $(`stab-${name}`).classList.toggle("hidden", name !== tab);
    });
    if (tab === "shield") loadShieldStatus();
  }

  async function loadShieldStatus() {
    try {
      const s = await apiJson("/api/admin/security-status");
      const box = $("shield-scan-box");
      const list = $("shield-suspicious-list");
      const warn = $("shield-suspicious-warn");
      list.replaceChildren();

      const count = Number(s.suspicious_count || 0);
      if (count === 0) {
        box.classList.remove("shield-warn");
        box.classList.add("shield-ok");
        $("shield-scan-summary").textContent = t("shield_clean");
        list.classList.add("hidden");
        warn.classList.add("hidden");
      } else {
        box.classList.remove("shield-ok");
        box.classList.add("shield-warn");
        $("shield-scan-summary").textContent = `${count} ${t("alert_suspicious")}`;
        for (const f of s.suspicious_files || []) {
          const li = document.createElement("li");
          li.textContent = `${f.name} — ${f.reason}`;
          list.appendChild(li);
        }
        list.classList.remove("hidden");
        warn.classList.remove("hidden");
      }

      const fwBadge = $("shield-fw-badge");
      fwBadge.classList.remove("pill-ok", "pill-warn");
      if (s.firewall_isolated === true) {
        fwBadge.textContent = t("shield_fw_ok");
        fwBadge.classList.add("pill-ok");
      } else if (s.firewall_isolated === false) {
        fwBadge.textContent = t("shield_fw_missing");
        fwBadge.classList.add("pill-warn");
      } else {
        fwBadge.textContent = t("shield_fw_os");
      }
      $("shield-fw-rules").textContent = s.firewall_rules || "";
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  }

  function renderStudioMediaList() {
    const q = normSearch(($("studio-media-search").value || "").trim());
    const listEl = $("studio-media-list");
    listEl.replaceChildren();
    const items = allFlatItems(true).filter((it) => {
      if (!q) return true;
      return normSearch(`${it.title} ${it.series_name || ""} ${(it.tags || []).join(" ")}`).includes(q);
    });
    for (const it of items) {
      const row = document.createElement("button");
      row.type = "button";
      row.className = `studio-media-item ${state.editingMediaId === it.id ? "active" : ""}`;
      const titleEl = document.createElement("div");
      titleEl.className = "studio-media-item-title";
      titleEl.textContent = it.title;
      const metaEl = document.createElement("div");
      metaEl.className = "studio-media-item-meta";
      metaEl.textContent = [it.category, it.extension.toUpperCase(), it.year].filter(Boolean).join(" • ");
      row.append(titleEl, metaEl);
      row.addEventListener("click", () => selectStudioMedia(it.id));
      listEl.appendChild(row);
    }
  }

  function selectStudioMedia(mediaId) {
    const it = itemById(mediaId, true);
    if (!it) return;
    state.editingMediaId = mediaId;
    renderStudioMediaList();

    $("studio-edit-placeholder").classList.add("hidden");
    $("studio-media-form").classList.remove("hidden");

    $("edit-title").value = it.title || "";
    $("edit-year").value = it.year || "";
    $("edit-category").value = it.category || "movie";
    $("edit-series-name").value = it.series_name || "";
    $("edit-season").value = it.season || "";
    $("edit-episode").value = it.episode || "";
    $("edit-tags").value = (it.tags || []).join(", ");
    $("edit-desc").value = it.description || "";

    refreshEditPosterPreview(mediaId);
  }

  function refreshEditPosterPreview(mediaId) {
    const img = $("edit-poster-preview");
    const empty = $("edit-poster-empty");
    img.onload = () => {
      img.classList.remove("hidden");
      empty.classList.add("hidden");
    };
    img.onerror = () => {
      img.classList.add("hidden");
      empty.classList.remove("hidden");
    };
    img.src = `/api/poster/${encodeURIComponent(mediaId)}?v=${Date.now()}`;
  }

  function fillBrandingForm(b) {
    $("brand-app-name").value = b.app_name || "MOVIESERVER";
    $("brand-tagline").value = b.tagline || "";
    $("brand-accent-color").value = b.accent_color || "#e50914";
    $("brand-bg-color").value = b.bg_color || "#0b0c10";
    $("brand-splash-enabled").checked = Boolean(b.splash_enabled);
    const ms = Number(b.splash_duration_ms) || 2000;
    $("brand-splash-duration").value = String(ms);
    $("brand-splash-duration-label").textContent = `${(ms / 1000).toFixed(1)} s`;
    $("brand-splash-anim").value = b.splash_animation || "cinema";
    applyBranding(b, false);
  }

  /* Visual Folder Picker */
  async function loadFolderBrowser(path) {
    try {
      const res = await apiJson(`/api/admin/browse?path=${encodeURIComponent(path || "")}`);
      state.folderCurrentPath = res.current || "";
      state.folderParentPath = res.parent;
      $("folder-current-path").textContent = res.current || t("folder_drives");
      $("folder-select-btn").disabled = !res.current;

      const list = $("folder-list");
      list.replaceChildren();
      for (const entry of res.entries || []) {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "folder-row";
        b.textContent = `📁 ${entry.name}`;
        b.addEventListener("click", () => loadFolderBrowser(entry.path));
        list.appendChild(b);
      }
      if (!res.entries || !res.entries.length) {
        const p = document.createElement("p");
        p.className = "muted small-text";
        p.textContent = t("folder_empty");
        list.appendChild(p);
      }
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  }

  async function copyLanUrl() {
    const url = state.info?.lan_url || "";
    if (!url) return;
    try {
      await navigator.clipboard.writeText(url);
      showToast(`${t("toast_copied")}: ${url}`);
    } catch (_) {
      showToast(url);
    }
  }

  /* Series Modal */
  function openSeriesModal(series) {
    state.activeSeries = series;
    state.activeSeason = series.seasons[0]?.season ?? 1;
    $("series-modal-title").textContent = series.name;
    $("series-modal-meta").textContent = `${series.seasons.length} ${t("season_lbl")} • ${series.episode_count} ${t("ep_lbl")}`;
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
      b.textContent = `${se.season}. ${t("season_lbl")}`;
      b.addEventListener("click", () => {
        state.activeSeason = se.season;
        renderSeriesSeasons();
      });
      tabs.appendChild(b);
    }

    const epList = $("episode-list");
    epList.replaceChildren();
    const active = series.seasons.find((s) => s.season === state.activeSeason);
    for (const ep of (active?.episodes || []).filter((e) => !isBlockedForProfile(e))) {
      const row = document.createElement("button");
      row.type = "button";
      row.className = "episode-row";
      const info = document.createElement("div");
      info.className = "episode-info";
      const titleEl = document.createElement("span");
      titleEl.className = "episode-title";
      titleEl.textContent = `${t("ep_lbl")} ${ep.episode || "?"} — ${ep.title}`;
      const metaEl = document.createElement("span");
      metaEl.className = "muted";
      const prog = progressFor(ep.id);
      const parts = [ep.extension.toUpperCase(), formatBytes(ep.size_bytes)];
      if (prog && prog.watched) parts.push(t("watched_lbl"));
      else if (prog && prog.position > 5) parts.push(`${formatTime(prog.position)} ${t("left_lbl")}`);
      metaEl.textContent = parts.filter(Boolean).join(" • ");
      info.append(titleEl, metaEl);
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

  /* Video Player with Embedded Tracks & Transcode Seek */
  async function openPlayer(item) {
    state.playingItem = item;
    state.nextEpisode = findNextEpisode(item);
    state.streamOffset = 0;
    state.probedDuration = 0;
    state.probeAudioTracks = [];
    state.probeSubTracks = [];
    state.selectedAudioIdx = "";
    state.selectedSubKey = "-1";

    $("player-title").textContent =
      item.category === "series" && item.series_name
        ? `${item.series_name} — S${String(item.season || 1).padStart(2, "0")}E${String(item.episode || 1).padStart(2, "0")} ${item.title}`
        : item.title;
    $("player-subtitle-meta").textContent = [item.year, item.extension.toUpperCase(), formatBytes(item.size_bytes)]
      .filter(Boolean)
      .join(" • ");
    $("player-next-btn").classList.toggle("hidden", !state.nextEpisode);

    const ffmpegOk = Boolean(state.info?.ffmpeg_available);
    state.playMode = item.browser_native ? "direct" : ffmpegOk ? "copy" : "direct";
    $("player-mode-select").value = state.playMode;
    $("player-mode-select").querySelector('option[value="copy"]').disabled = !ffmpegOk;
    $("player-mode-select").querySelector('option[value="transcode"]').disabled = !ffmpegOk;
    $("player-audio-select").classList.add("hidden");
    $("transcode-seek-bar").classList.add("hidden");

    const prog = progressFor(item.id);
    const startAt = prog && !prog.watched && prog.position > 5 ? prog.position : 0;

    $("player-overlay").classList.remove("hidden");
    loadVideoSource(startAt);

    if (state.info?.ffprobe_available) {
      try {
        const probe = await apiJson(`/api/probe/${encodeURIComponent(item.id)}`);
        if (!state.playingItem || state.playingItem.id !== item.id) return;
        state.probedDuration = Number(probe.duration) || 0;
        state.probeAudioTracks = probe.audio_tracks || [];
        state.probeSubTracks = probe.subtitle_tracks || [];
        rebuildTrackSelectors(item);
        updateTranscodeSeekBar();
      } catch (_) {}
    }
  }

  function rebuildTrackSelectors(item) {
    const video = $("video-el");
    for (const tr of Array.from(video.querySelectorAll("track"))) tr.remove();

    const subSel = $("player-sub-select");
    subSel.replaceChildren();
    const offOpt = document.createElement("option");
    offOpt.value = "-1";
    offOpt.textContent = t("sub_off");
    subSel.appendChild(offOpt);

    for (const sub of item.subtitles || []) {
      const track = document.createElement("track");
      track.kind = "subtitles";
      track.label = sub.label;
      track.srclang = sub.lang;
      track.src = `/api/subtitle/${encodeURIComponent(item.id)}/${sub.index}`;
      video.appendChild(track);
      const opt = document.createElement("option");
      opt.value = `sidecar:${sub.index}`;
      opt.textContent = sub.label;
      subSel.appendChild(opt);
    }

    for (const sub of state.probeSubTracks) {
      const label = `${t("embedded_sub")}: ${sub.title || sub.lang.toUpperCase()} (${sub.codec})`;
      const track = document.createElement("track");
      track.kind = "subtitles";
      track.label = label;
      track.srclang = sub.lang || "und";
      track.src = `/api/embedded-sub/${encodeURIComponent(item.id)}/${sub.index}`;
      video.appendChild(track);
      const opt = document.createElement("option");
      opt.value = `emb:${sub.index}`;
      opt.textContent = label;
      subSel.appendChild(opt);
    }

    if (state.selectedSubKey !== "-1" && Array.from(subSel.options).some((o) => o.value === state.selectedSubKey)) {
      subSel.value = state.selectedSubKey;
      applySubtitleSelection(state.selectedSubKey);
    }

    const audioSel = $("player-audio-select");
    audioSel.replaceChildren();
    if (state.probeAudioTracks.length > 1) {
      for (const a of state.probeAudioTracks) {
        const opt = document.createElement("option");
        opt.value = String(a.index);
        opt.textContent = `${t("audio_lbl")}: ${a.title || a.lang.toUpperCase()} (${a.codec})`;
        audioSel.appendChild(opt);
      }
      if (state.selectedAudioIdx) audioSel.value = state.selectedAudioIdx;
      audioSel.classList.remove("hidden");
    } else {
      audioSel.classList.add("hidden");
    }
  }

  function updateTranscodeSeekBar() {
    const bar = $("transcode-seek-bar");
    const show = state.playMode !== "direct" && state.probedDuration > 0;
    bar.classList.toggle("hidden", !show);
    if (!show) return;
    const range = $("seek-range");
    range.max = String(Math.floor(state.probedDuration));
    const cur = state.streamOffset + ($("video-el").currentTime || 0);
    if (!range.matches(":active")) range.value = String(Math.floor(cur));
    $("seek-cur-lbl").textContent = formatTime(cur);
    $("seek-dur-lbl").textContent = formatTime(state.probedDuration);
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
    rebuildTrackSelectors(item);

    if (state.playMode === "direct") {
      state.streamOffset = 0;
      video.src = `/api/stream/${encodeURIComponent(item.id)}`;
      if (!item.browser_native && !state.info?.ffmpeg_available) {
        showPlayerNotice(t("notice_no_ffmpeg"));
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
      state.streamOffset = Math.max(0, startAt);
      const audioParam = state.selectedAudioIdx ? `&audio=${encodeURIComponent(state.selectedAudioIdx)}` : "";
      video.src = `/api/transcode/${encodeURIComponent(item.id)}?t=${encodeURIComponent(String(state.streamOffset))}&mode=${encodeURIComponent(state.playMode)}${audioParam}`;
      showPlayerNotice(state.playMode === "copy" ? t("notice_remux") : t("notice_transcode"));
      setTimeout(() => showPlayerNotice(""), 4500);
    }
    updateTranscodeSeekBar();
    video.play().catch(() => {});
  }

  function applySubtitleSelection(val) {
    state.selectedSubKey = String(val);
    const tracks = $("video-el").textTracks;
    const opts = Array.from($("player-sub-select").options);
    const idx = opts.findIndex((o) => o.value === state.selectedSubKey) - 1;
    for (let i = 0; i < tracks.length; i++) {
      tracks[i].mode = i === idx ? "showing" : "disabled";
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
    const dur = state.probedDuration > 0
      ? state.probedDuration
      : (Number.isFinite(video.duration) && video.duration > 0 ? state.streamOffset + video.duration : 0);
    if (!Number.isFinite(pos) || pos < 1) return;

    state.persistent.progress[`${state.activeProfile}::${item.id}`] = {
      position: pos,
      duration: dur,
      updated_at: Math.floor(now / 1000),
      watched: dur > 0 && pos / dur >= 0.92,
    };
    try {
      await fetch("/api/progress", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ profile: state.activeProfile, media_id: item.id, position: pos, duration: dur }),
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
    $("transcode-seek-bar").classList.add("hidden");
    $("player-overlay").classList.add("hidden");
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    render();
  }

  /* Wire Events */
  document.querySelectorAll(".lang-pick-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      applyLanguage(btn.dataset.lang, true);
      $("lang-overlay").classList.add("hidden");
    });
  });
  $("lang-select").addEventListener("change", (e) => applyLanguage(e.target.value, true));
  $("logo-btn").addEventListener("click", () => {
    state.activeTab = "home";
    state.activeTag = "";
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
    state.searchQuery = normSearch(e.target.value.trim());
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
      showToast(`${t("toast_saved")} (${res.name})`);
      render();
    } catch (err) {
      $("profile-error").textContent = err.message;
      $("profile-error").classList.remove("hidden");
    }
  });

  async function triggerRescan() {
    showToast(t("toast_scanning"));
    try {
      const res = await apiJson("/api/rescan", { method: "POST" });
      state.library = await apiJson("/api/library");
      state.info = await apiJson("/api/info");
      state.posterBust = Date.now();
      updateHostBar();
      render();
      showToast(`${t("toast_saved")} (${res.media_count})`);
    } catch (_) {
      showToast(t("toast_err"));
    }
  }
  $("rescan-btn").addEventListener("click", triggerRescan);
  $("empty-rescan-btn").addEventListener("click", triggerRescan);

  $("host-copy-btn").addEventListener("click", copyLanUrl);
  $("studio-copy-url-btn").addEventListener("click", copyLanUrl);
  $("studio-btn").addEventListener("click", () => openStudio("setup"));
  $("host-studio-btn").addEventListener("click", () => openStudio("setup"));
  $("host-shield-alert-btn").addEventListener("click", () => openStudio("shield"));
  $("empty-studio-btn").addEventListener("click", () => openStudio("setup"));
  $("shield-rescan-btn").addEventListener("click", async () => {
    await triggerRescan();
    await loadShieldStatus();
  });
  $("shield-copy-rules-btn").addEventListener("click", async () => {
    const rules = $("shield-fw-rules").textContent || "";
    if (!rules) return;
    try {
      await navigator.clipboard.writeText(rules);
      showToast(t("toast_copied"));
    } catch (_) {
      showToast(t("toast_err"));
    }
  });

  $("studio-pin-save-btn").addEventListener("click", async () => {
    const pin = $("studio-pin-input").value.trim();
    try {
      const res = await apiJson("/api/admin/pin", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ pin }),
      });
      $("studio-pin-input").value = "";
      const b = $("studio-pin-badge");
      b.textContent = res.pin_enabled ? t("pin_mgmt_on") : t("pin_mgmt_off");
      b.classList.toggle("pill-ok", Boolean(res.pin_enabled));
      b.classList.toggle("pill-warn", !res.pin_enabled);
      showToast(t("toast_saved"));
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  });
  $("studio-pin-disable-btn").addEventListener("click", async () => {
    try {
      await apiJson("/api/admin/pin", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ pin: "" }),
      });
      const b = $("studio-pin-badge");
      b.textContent = t("pin_mgmt_off");
      b.classList.remove("pill-ok");
      b.classList.add("pill-warn");
      showToast(t("toast_saved"));
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  });

  $("studio-rule-profile").addEventListener("change", (e) => {
    $("studio-rule-tags").value = (state.persistent.blocked_tags?.[e.target.value] || []).join(", ");
  });
  $("studio-rule-save-btn").addEventListener("click", async () => {
    const profile = $("studio-rule-profile").value;
    const blocked_tags = $("studio-rule-tags").value.split(",").map((s) => s.trim()).filter(Boolean);
    try {
      const res = await apiJson("/api/admin/profile-rules", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ profile, blocked_tags }),
      });
      state.persistent.blocked_tags = res.all_blocked_tags || {};
      render();
      showToast(t("toast_saved"));
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  });
  $("studio-rule-delete-btn").addEventListener("click", async () => {
    const profile = $("studio-rule-profile").value;
    if (!profile) return;
    try {
      const res = await apiJson(`/api/admin/profiles/${encodeURIComponent(profile)}`, { method: "DELETE" });
      state.persistent.profiles = res.profiles;
      state.persistent.blocked_tags = res.blocked_tags || {};
      if (!state.persistent.profiles.includes(state.activeProfile)) {
        state.activeProfile = state.persistent.profiles[0] || "Ev";
      }
      renderProfiles();
      renderStudioRuleProfiles();
      render();
      showToast(t("toast_saved"));
    } catch (e) {
      showToast(`${t("toast_err")}: ${e.message}`);
    }
  });

  $("studio-close-btn").addEventListener("click", () => $("studio-modal").classList.add("hidden"));
  document.querySelectorAll(".studio-tab").forEach((b) => {
    b.addEventListener("click", () => switchStudioTab(b.dataset.stab));
  });

  $("studio-browse-btn").addEventListener("click", () => {
    $("folder-modal").classList.remove("hidden");
    loadFolderBrowser($("studio-media-dir-input").value || "");
  });
  $("folder-close-btn").addEventListener("click", () => $("folder-modal").classList.add("hidden"));
  $("folder-home-btn").addEventListener("click", () => loadFolderBrowser(""));
  $("folder-up-btn").addEventListener("click", () => {
    if (state.folderParentPath !== null) loadFolderBrowser(state.folderParentPath);
  });
  $("folder-select-btn").addEventListener("click", () => {
    if (state.folderCurrentPath) $("studio-media-dir-input").value = state.folderCurrentPath;
    $("folder-modal").classList.add("hidden");
  });
  $("studio-add-dir-btn").addEventListener("click", () => {
    const path = $("studio-media-dir-input").value.trim();
    if (path) modifyMediaDirs("add", path);
  });

  $("studio-media-search").addEventListener("input", renderStudioMediaList);

  $("edit-poster-file").addEventListener("change", async (e) => {
    const file = e.target.files?.[0];
    if (!file || !state.editingMediaId) return;
    try {
      const buf = await file.arrayBuffer();
      const resp = await fetch(`/api/admin/media/${encodeURIComponent(state.editingMediaId)}/poster`, {
        method: "POST",
        body: buf,
      });
      if (!resp.ok) {
        const j = await resp.json().catch(() => ({}));
        throw new Error(j.error || `HTTP ${resp.status}`);
      }
      state.posterBust = Date.now();
      refreshEditPosterPreview(state.editingMediaId);
      state.library = await apiJson("/api/library");
      render();
      showToast(t("toast_saved"));
    } catch (err) {
      showToast(`${t("toast_err")}: ${err.message}`);
    } finally {
      e.target.value = "";
    }
  });

  $("edit-poster-remove-btn").addEventListener("click", async () => {
    if (!state.editingMediaId) return;
    try {
      await apiJson(`/api/admin/media/${encodeURIComponent(state.editingMediaId)}/poster`, { method: "DELETE" });
      state.posterBust = Date.now();
      refreshEditPosterPreview(state.editingMediaId);
      state.library = await apiJson("/api/library");
      render();
      showToast(t("toast_saved"));
    } catch (err) {
      showToast(`${t("toast_err")}: ${err.message}`);
    }
  });

  $("studio-media-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    if (!state.editingMediaId) return;
    const yearRaw = $("edit-year").value.trim();
    const seasonRaw = $("edit-season").value.trim();
    const episodeRaw = $("edit-episode").value.trim();
    const tags = $("edit-tags").value.split(",").map((s) => s.trim()).filter(Boolean);

    try {
      await apiJson(`/api/admin/media/${encodeURIComponent(state.editingMediaId)}`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          title: $("edit-title").value.trim(),
          year: yearRaw ? Number(yearRaw) : null,
          category: $("edit-category").value,
          series_name: $("edit-series-name").value.trim() || null,
          season: seasonRaw ? Number(seasonRaw) : null,
          episode: episodeRaw ? Number(episodeRaw) : null,
          tags,
          description: $("edit-desc").value.trim() || null,
        }),
      });
      state.library = await apiJson("/api/library");
      render();
      renderStudioMediaList();
      showToast(t("toast_saved"));
    } catch (err) {
      showToast(`${t("toast_err")}: ${err.message}`);
    }
  });

  document.querySelectorAll("[data-accent]").forEach((b) => {
    b.addEventListener("click", () => { $("brand-accent-color").value = b.dataset.accent; });
  });
  document.querySelectorAll("[data-bg]").forEach((b) => {
    b.addEventListener("click", () => { $("brand-bg-color").value = b.dataset.bg; });
  });
  $("brand-splash-duration").addEventListener("input", (e) => {
    $("brand-splash-duration-label").textContent = `${(Number(e.target.value) / 1000).toFixed(1)} s`;
  });

  async function uploadBrandingImage(kind, inputEl) {
    const file = inputEl.files?.[0];
    if (!file) return;
    try {
      const buf = await file.arrayBuffer();
      const resp = await fetch(`/api/admin/branding/image/${kind}`, { method: "POST", body: buf });
      if (!resp.ok) {
        const j = await resp.json().catch(() => ({}));
        throw new Error(j.error || `HTTP ${resp.status}`);
      }
      const data = await resp.json();
      state.brandingBust = Date.now();
      applyBranding(data.branding, false);
      showToast(t("toast_saved"));
    } catch (err) {
      showToast(`${t("toast_err")}: ${err.message}`);
    } finally {
      inputEl.value = "";
    }
  }
  $("brand-splash-file").addEventListener("change", (e) => uploadBrandingImage("splash", e.target));
  $("brand-logo-file").addEventListener("change", (e) => uploadBrandingImage("logo", e.target));

  $("brand-splash-remove-btn").addEventListener("click", async () => {
    try {
      const res = await apiJson("/api/admin/branding/image/splash", { method: "DELETE" });
      state.brandingBust = Date.now();
      applyBranding(res.branding, false);
      showToast(t("toast_saved"));
    } catch (err) {
      showToast(`${t("toast_err")}: ${err.message}`);
    }
  });
  $("brand-logo-remove-btn").addEventListener("click", async () => {
    try {
      const res = await apiJson("/api/admin/branding/image/logo", { method: "DELETE" });
      state.brandingBust = Date.now();
      applyBranding(res.branding, false);
      showToast(t("toast_saved"));
    } catch (err) {
      showToast(`${t("toast_err")}: ${err.message}`);
    }
  });

  $("studio-branding-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    try {
      const res = await apiJson("/api/admin/branding", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          app_name: $("brand-app-name").value.trim(),
          tagline: $("brand-tagline").value.trim(),
          accent_color: $("brand-accent-color").value,
          bg_color: $("brand-bg-color").value,
          splash_enabled: $("brand-splash-enabled").checked,
          splash_duration_ms: Number($("brand-splash-duration").value),
          splash_animation: $("brand-splash-anim").value,
        }),
      });
      state.brandingBust = Date.now();
      applyBranding(res.branding, true);
      showToast(t("toast_saved"));
    } catch (err) {
      showToast(`${t("toast_err")}: ${err.message}`);
    }
  });
  $("studio-preview-splash-btn").addEventListener("click", () => {
    applyBranding(
      {
        app_name: $("brand-app-name").value.trim() || "MOVIESERVER",
        tagline: $("brand-tagline").value.trim(),
        splash_duration_ms: Number($("brand-splash-duration").value),
        splash_animation: $("brand-splash-anim").value,
      },
      false
    );
    showSplash(true);
  });

  $("info-btn").addEventListener("click", async () => {
    try { state.info = await apiJson("/api/info"); } catch (_) {}
    const i = state.info;
    if (i) {
      $("info-lan-url").textContent = i.lan_url;
      $("info-qr-img").src = `/api/qr.svg?v=${Date.now()}`;
      $("info-media-count").textContent = String(i.media_count);
      $("info-lan-only").textContent = i.lan_only ? "LAN Only" : "Open";
      $("info-ffmpeg").textContent = i.ffmpeg_available ? "OK" : "-";
      $("info-pin").textContent = i.pin_enabled ? "ON" : "OFF";
      $("info-rejected").textContent = String(i.rejected_count || 0);
      $("info-sha256").textContent = i.binary_sha256;
    }
    $("info-modal").classList.remove("hidden");
  });
  $("info-close-btn").addEventListener("click", () => $("info-modal").classList.add("hidden"));
  $("series-close-btn").addEventListener("click", () => $("series-modal").classList.add("hidden"));

  $("hero-play-btn").addEventListener("click", () => {
    const ht = state.heroTarget;
    if (!ht) return;
    if (ht.type === "series") openSeriesModal(ht.item);
    else openPlayer(ht.item);
  });
  $("hero-info-btn").addEventListener("click", () => {
    const ht = state.heroTarget;
    if (!ht) return;
    if (ht.type === "series") openSeriesModal(ht.item);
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
        $("pin-error").textContent = t("pin_wrong");
        $("pin-error").classList.remove("hidden");
        return;
      }
      $("pin-error").classList.add("hidden");
      $("pin-overlay").classList.add("hidden");
      $("pin-input").value = "";
      await loadAll();
    } catch (_) {
      $("pin-error").textContent = t("pin_err");
      $("pin-error").classList.remove("hidden");
    }
  });

  $("player-back-btn").addEventListener("click", closePlayer);
  $("player-mode-select").addEventListener("change", (e) => {
    const cur = state.streamOffset + ($("video-el").currentTime || 0);
    state.playMode = e.target.value;
    loadVideoSource(cur);
  });
  $("player-audio-select").addEventListener("change", (e) => {
    state.selectedAudioIdx = e.target.value;
    const cur = state.streamOffset + ($("video-el").currentTime || 0);
    if (state.playMode === "direct" && state.info?.ffmpeg_available) {
      state.playMode = "copy";
      $("player-mode-select").value = "copy";
    }
    loadVideoSource(cur);
  });
  $("player-sub-select").addEventListener("change", (e) => applySubtitleSelection(e.target.value));
  $("player-sub-size-btn").addEventListener("click", () => {
    const video = $("video-el");
    video.classList.remove(SUB_SIZES[state.subSizeIdx]);
    state.subSizeIdx = (state.subSizeIdx + 1) % SUB_SIZES.length;
    video.classList.add(SUB_SIZES[state.subSizeIdx]);
  });
  $("seek-range").addEventListener("change", (e) => {
    loadVideoSource(Number(e.target.value) || 0);
  });
  $("seek-back-btn").addEventListener("click", () => {
    const cur = state.streamOffset + ($("video-el").currentTime || 0);
    loadVideoSource(Math.max(0, cur - 30));
  });
  $("seek-fwd-btn").addEventListener("click", () => {
    const cur = state.streamOffset + ($("video-el").currentTime || 0);
    loadVideoSource(Math.min(state.probedDuration || cur + 30, cur + 30));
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
  videoEl.addEventListener("contextmenu", (e) => e.preventDefault());
  $("player-overlay").addEventListener("contextmenu", (e) => e.preventDefault());
  document.addEventListener("contextmenu", (e) => {
    if (e.target.closest?.(".poster-wrap")) e.preventDefault();
  });
  videoEl.addEventListener("timeupdate", () => {
    updateTranscodeSeekBar();
    saveProgress(false);
  });
  videoEl.addEventListener("pause", () => saveProgress(true));
  videoEl.addEventListener("ended", () => {
    saveProgress(true);
    if (state.nextEpisode) {
      showToast(t("toast_next_ep"));
      setTimeout(() => openPlayer(state.nextEpisode), 1500);
    }
  });
  videoEl.addEventListener("error", () => {
    if (state.playingItem && state.playMode === "direct" && state.info?.ffmpeg_available) {
      state.playMode = "copy";
      $("player-mode-select").value = "copy";
      loadVideoSource(0);
    } else if (state.playingItem && state.playMode === "copy" && state.info?.ffmpeg_available) {
      state.playMode = "transcode";
      $("player-mode-select").value = "transcode";
      loadVideoSource(state.streamOffset);
    } else {
      showPlayerNotice(t("notice_play_err"));
    }
  });

  document.addEventListener("keydown", (e) => {
    const playerOpen = !$("player-overlay").classList.contains("hidden");
    const tag = (e.target.tagName || "").toLowerCase();
    const typing = tag === "input" || tag === "textarea" || tag === "select";

    if (e.key === "Escape" || (e.key === "Backspace" && !typing)) {
      if (playerOpen) {
        e.preventDefault();
        closePlayer();
      } else if (!$("folder-modal").classList.contains("hidden")) {
        e.preventDefault();
        $("folder-modal").classList.add("hidden");
      } else if (!$("studio-modal").classList.contains("hidden")) {
        e.preventDefault();
        $("studio-modal").classList.add("hidden");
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
        if (state.playMode !== "direct" && state.probedDuration > 0) {
          loadVideoSource(Math.min(state.probedDuration, state.streamOffset + (videoEl.currentTime || 0) + 10));
        } else {
          videoEl.currentTime = Math.min(videoEl.duration || Infinity, videoEl.currentTime + 10);
        }
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        if (state.playMode !== "direct" && state.probedDuration > 0) {
          loadVideoSource(Math.max(0, state.streamOffset + (videoEl.currentTime || 0) - 10));
        } else {
          videoEl.currentTime = Math.max(0, videoEl.currentTime - 10);
        }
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

    if (!typing && ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(e.key)) {
      moveFocusSpatially(e);
    }
  });

  function moveFocusSpatially(e) {
    const scope =
      [...document.querySelectorAll(".overlay")].find((el) => !el.classList.contains("hidden")) ||
      document;
    const candidates = Array.from(
      scope.querySelectorAll("button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled])")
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
      const dx = r.left + r.width / 2 - cx;
      const dy = r.top + r.height / 2 - cy;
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
