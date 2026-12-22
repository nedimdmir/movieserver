(() => {
  "use strict";

  const state = {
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
    persistent: { profiles: ["Ev"], progress: {} },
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
    lastProgressSave: 0,
    subSizeIdx: 1,
    heroTarget: null,
    posterBust: Date.now(),
    brandingBust: Date.now(),
    editingMediaId: null,
    folderCurrentPath: "",
    folderParentPath: null,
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

  function allFlatItems() {
    if (!state.library) return [];
    const list = [...(state.library.movies || []), ...(state.library.videos || [])];
    for (const s of state.library.series || []) {
      for (const se of s.seasons || []) {
        for (const ep of se.episodes || []) list.push(ep);
      }
    }
    return list;
  }

  function itemById(mediaId) {
    return allFlatItems().find((it) => it.id === mediaId) || null;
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
      const link = $("theme-css");
      link.href = `/api/branding/theme.css?v=${Date.now()}`;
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
    try {
      const b = await fetch("/api/branding").then((r) => (r.ok ? r.json() : null));
      if (b) {
        applyBranding(b, false);
        showSplash(false);
      }
    } catch (_) {}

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

    const isAdmin = Boolean(info.is_local_admin);
    $("studio-btn").classList.toggle("hidden", !isAdmin);
    $("host-bar").classList.toggle("hidden", !isAdmin);
    $("empty-studio-btn").classList.toggle("hidden", !isAdmin);
    $("host-lan-url").textContent = info.lan_url;

    const alertBtn = $("host-shield-alert-btn");
    const susp = Number(info.suspicious_count || 0);
    if (isAdmin && susp > 0) {
      alertBtn.textContent = `⚠ ${susp} şüpheli dosya engellendi`;
      alertBtn.classList.remove("hidden");
    } else {
      alertBtn.classList.add("hidden");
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
    const t = document.createElement("div");
    t.className = "card-title";
    t.textContent = displayTitle;
    const sub = document.createElement("div");
    sub.className = "card-sub";
    const parts = [];
    if (item.year) parts.push(String(item.year));
    if (item.tags && item.tags.length) parts.push(item.tags[0]);
    else if (item.category === "series" && item.title) parts.push(item.title);
    if (item.size_bytes) parts.push(formatBytes(item.size_bytes));
    sub.textContent = parts.join(" • ") || item.extension.toUpperCase();

    body.append(t, sub);
    btn.append(posterWrap, body);
    btn.addEventListener("click", () => openPlayer(item));
    shell.appendChild(btn);

    if (state.info?.is_local_admin) {
      const editBtn = document.createElement("button");
      editBtn.type = "button";
      editBtn.className = "card-edit-btn";
      editBtn.textContent = "Düzenle";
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
    if (state.activeTag && !(item.tags || []).includes(state.activeTag)) return false;
    if (!state.searchQuery) return true;
    const hay = [item.title, item.series_name, item.description, ...(item.tags || [])]
      .filter(Boolean)
      .join(" ")
      .toLocaleLowerCase("tr");
    return hay.includes(state.searchQuery);
  }

  function renderTagBar() {
    const bar = $("tag-bar");
    const tags = state.library?.tags || [];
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
    bar.appendChild(mk("Tümü", ""));
    for (const tag of tags) bar.appendChild(mk(tag, tag));
    bar.classList.remove("hidden");
  }

  function renderHero(continueItems) {
    const hero = $("hero");
    if (state.searchQuery || state.activeTag || state.activeTab !== "home") {
      hero.classList.add("hidden");
      return;
    }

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
      badge = "İZLEMEYE DEVAM ET";
      title = it.category === "series" && it.series_name ? it.series_name : it.title;
      meta = prog ? `${formatTime(prog.position)} konumundan devam et • ${it.extension.toUpperCase()}` : it.extension.toUpperCase();
      desc = it.description || "";
      tags = it.tags || [];
    } else if (state.library.movies.length > 0) {
      const it = state.library.movies[0];
      target = { type: "media", item: it };
      badge = "ÖNE ÇIKAN FİLM";
      title = it.title;
      meta = [it.year, it.extension.toUpperCase(), formatBytes(it.size_bytes)].filter(Boolean).join(" • ");
      desc = it.description || "";
      tags = it.tags || [];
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
      if (!state.searchQuery) return true;
      return (
        s.name.toLocaleLowerCase("tr").includes(state.searchQuery) ||
        s.seasons.some((se) => se.episodes.some(matchesFilter))
      );
    });

    if (state.searchQuery || state.activeTag) {
      const label = state.activeTag
        ? `Etiket: ${state.activeTag}`
        : `Arama Sonuçları`;
      const allCards = [
        ...movies.map(createMediaCard),
        ...series.map(createSeriesCard),
        ...videos.map(createMediaCard),
      ];
      addSection(container, `${label} (${allCards.length})`, allCards, true);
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

  /* Host-Only Admin Studio */
  async function openStudio(tab = "setup", editMediaId = null) {
    if (!state.info?.is_local_admin) return;
    $("studio-modal").classList.remove("hidden");
    switchStudioTab(tab);

    try {
      const res = await apiJson("/api/admin/settings");
      $("studio-media-dir-input").value = res.media_dir || "";
      $("studio-lan-url").textContent = state.info.lan_url;
      fillBrandingForm(res.settings.branding);
      renderStudioMediaList();
      if (editMediaId) selectStudioMedia(editMediaId);
      if (tab === "shield") await loadShieldStatus();
    } catch (e) {
      showToast(`Ayarlar yüklenemedi: ${e.message}`);
    }
  }

  function switchStudioTab(tab) {
    document.querySelectorAll(".studio-tab").forEach((b) => {
      const active = b.dataset.stab === tab;
      b.classList.toggle("btn-primary", active);
      b.classList.toggle("btn-ghost", !active);
    });
    ["setup", "media", "branding", "shield"].forEach((t) => {
      $(`stab-${t}`).classList.toggle("hidden", t !== tab);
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
        $("shield-scan-summary").textContent =
          "Seçili medya klasöründe tehlikeli çalıştırılabilir dosya, betik veya sahte medya imzası tespit edilmedi.";
        list.classList.add("hidden");
        warn.classList.add("hidden");
      } else {
        box.classList.remove("shield-ok");
        box.classList.add("shield-warn");
        $("shield-scan-summary").textContent =
          `${count} adet şüpheli/tehlikeli dosya tespit edildi ve MovieServer tarafından tamamen engellendi.`;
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
        fwBadge.textContent = "Windows Çıkış İzolasyonu Aktif";
        fwBadge.classList.add("pill-ok");
      } else if (s.firewall_isolated === false) {
        fwBadge.textContent = "İzolasyon Kuralı Bulunamadı";
        fwBadge.classList.add("pill-warn");
      } else {
        fwBadge.textContent = "İşletim Sistemi Kuralı Gerekli";
      }

      $("shield-fw-rules").textContent = s.firewall_rules || "";
    } catch (e) {
      showToast(`Güvenlik durumu alınamadı: ${e.message}`);
    }
  }

  function renderStudioMediaList() {
    const q = ($("studio-media-search").value || "").trim().toLocaleLowerCase("tr");
    const listEl = $("studio-media-list");
    listEl.replaceChildren();
    const items = allFlatItems().filter((it) => {
      if (!q) return true;
      return `${it.title} ${it.series_name || ""} ${(it.tags || []).join(" ")}`
        .toLocaleLowerCase("tr")
        .includes(q);
    });
    for (const it of items) {
      const row = document.createElement("button");
      row.type = "button";
      row.className = `studio-media-item ${state.editingMediaId === it.id ? "active" : ""}`;
      const t = document.createElement("div");
      t.className = "studio-media-item-title";
      t.textContent = it.title;
      const m = document.createElement("div");
      m.className = "studio-media-item-meta";
      m.textContent = [it.category, it.extension.toUpperCase(), it.year].filter(Boolean).join(" • ");
      row.append(t, m);
      row.addEventListener("click", () => selectStudioMedia(it.id));
      listEl.appendChild(row);
    }
  }

  function selectStudioMedia(mediaId) {
    const it = itemById(mediaId);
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
    $("brand-splash-duration-label").textContent = `${(ms / 1000).toFixed(1)} sn`;
    $("brand-splash-anim").value = b.splash_animation || "cinema";
    applyBranding(b, false);
  }

  /* Visual Folder Picker */
  async function loadFolderBrowser(path) {
    try {
      const res = await apiJson(`/api/admin/browse?path=${encodeURIComponent(path || "")}`);
      state.folderCurrentPath = res.current || "";
      state.folderParentPath = res.parent;
      $("folder-current-path").textContent = res.current || "Sürücüler / Hızlı Klasörler";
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
        p.textContent = "Bu klasörde alt klasör yok.";
        list.appendChild(p);
      }
    } catch (e) {
      showToast(`Klasör açılamadı: ${e.message}`);
    }
  }

  async function copyLanUrl() {
    const url = state.info?.lan_url || "";
    if (!url) return;
    try {
      await navigator.clipboard.writeText(url);
      showToast(`Adres kopyalandı: ${url}`);
    } catch (_) {
      showToast(`Adres: ${url}`);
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

    const ffmpegOk = Boolean(state.info?.ffmpeg_available);
    state.playMode = item.browser_native ? "direct" : ffmpegOk ? "copy" : "direct";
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
          `${item.extension.toUpperCase()} tarayıcıda desteklenmeyebilir. FFmpeg kuruluysa otomatik dönüştürülür.`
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
          ? "FFmpeg Hızlı Dönüştürme aktif."
          : "FFmpeg Tam Dönüştürme (H.264/AAC) aktif."
      );
      setTimeout(() => showPlayerNotice(""), 4500);
    }
    video.play().catch(() => {});
  }

  function applySubtitleSelection(val) {
    const tracks = $("video-el").textTracks;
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
    const dur = Number.isFinite(video.duration) && video.duration > 0 ? state.streamOffset + video.duration : 0;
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
    $("player-overlay").classList.add("hidden");
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    render();
  }

  /* Wire Events */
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
      state.posterBust = Date.now();
      render();
      showToast(`Tarama tamamlandı: ${res.media_count} içerik (${res.rejected_count} reddedildi)`);
    } catch (_) {
      showToast("Tarama sırasında hata oluştu");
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
      showToast("Güvenlik duvarı ve USB kuralları kopyalandı!");
    } catch (_) {
      showToast("Kurallar kopyalanamadı, elle seçip kopyalayın.");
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
    if (state.folderCurrentPath) {
      $("studio-media-dir-input").value = state.folderCurrentPath;
    }
    $("folder-modal").classList.add("hidden");
  });

  $("studio-save-dir-btn").addEventListener("click", async () => {
    const path = $("studio-media-dir-input").value.trim();
    if (!path) return;
    try {
      const res = await apiJson("/api/admin/media-dir", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ path }),
      });
      state.library = await apiJson("/api/library");
      state.info = await apiJson("/api/info");
      state.posterBust = Date.now();
      render();
      renderStudioMediaList();
      showToast(`Klasör kaydedildi (${res.media_count} içerik bulundu)`);
    } catch (e) {
      showToast(`Hata: ${e.message}`);
    }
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
      showToast("Kapak görseli güncellendi!");
    } catch (err) {
      showToast(`Kapak yüklenemedi: ${err.message}`);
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
      showToast("Özel kapak kaldırıldı");
    } catch (err) {
      showToast(`Hata: ${err.message}`);
    }
  });

  $("studio-media-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    if (!state.editingMediaId) return;
    const yearRaw = $("edit-year").value.trim();
    const seasonRaw = $("edit-season").value.trim();
    const episodeRaw = $("edit-episode").value.trim();
    const tags = $("edit-tags").value
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);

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
      showToast("Bilgiler kaydedildi!");
    } catch (err) {
      showToast(`Kaydedilemedi: ${err.message}`);
    }
  });

  document.querySelectorAll("[data-accent]").forEach((b) => {
    b.addEventListener("click", () => {
      $("brand-accent-color").value = b.dataset.accent;
    });
  });
  document.querySelectorAll("[data-bg]").forEach((b) => {
    b.addEventListener("click", () => {
      $("brand-bg-color").value = b.dataset.bg;
    });
  });
  $("brand-splash-duration").addEventListener("input", (e) => {
    $("brand-splash-duration-label").textContent = `${(Number(e.target.value) / 1000).toFixed(1)} sn`;
  });

  async function uploadBrandingImage(kind, inputEl) {
    const file = inputEl.files?.[0];
    if (!file) return;
    try {
      const buf = await file.arrayBuffer();
      const resp = await fetch(`/api/admin/branding/image/${kind}`, {
        method: "POST",
        body: buf,
      });
      if (!resp.ok) {
        const j = await resp.json().catch(() => ({}));
        throw new Error(j.error || `HTTP ${resp.status}`);
      }
      const data = await resp.json();
      state.brandingBust = Date.now();
      applyBranding(data.branding, false);
      showToast(kind === "splash" ? "Splash görseli yüklendi!" : "Logo yüklendi!");
    } catch (err) {
      showToast(`Yüklenemedi: ${err.message}`);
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
      showToast("Splash görseli kaldırıldı");
    } catch (err) {
      showToast(`Hata: ${err.message}`);
    }
  });
  $("brand-logo-remove-btn").addEventListener("click", async () => {
    try {
      const res = await apiJson("/api/admin/branding/image/logo", { method: "DELETE" });
      state.brandingBust = Date.now();
      applyBranding(res.branding, false);
      showToast("Logo kaldırıldı");
    } catch (err) {
      showToast(`Hata: ${err.message}`);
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
      showToast("Görünüm ve Splash ayarları kaydedildi!");
    } catch (err) {
      showToast(`Kaydedilemedi: ${err.message}`);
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
  // Prevent right-click "Save video / image as" in view-only mode.
  videoEl.addEventListener("contextmenu", (e) => e.preventDefault());
  $("player-overlay").addEventListener("contextmenu", (e) => e.preventDefault());
  document.addEventListener("contextmenu", (e) => {
    if (e.target.closest?.(".poster-wrap")) e.preventDefault();
  });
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
