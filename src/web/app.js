(() => {
  "use strict";

  const I18N = {
    tr: {
      nav_home: "Ana Sayfa", nav_movies: "Filmler", nav_series: "Diziler", nav_videos: "Videolar",
      search_ph: "Film, dizi, etiket ara...", add_profile: "Yeni profil ekle", rescan: "Klasörü yeniden tara",
      studio_btn: "Stüdyo", security_btn: "Güvenlik", host_connect_label: "TV / Telefon / Diğer cihazlardan bağlanın:",
      copy_url: "Adresi Kopyala", host_studio_btn: "Klasör, Kapak & Splash Ayarları", play_btn: "▶ Oynat",
      details_btn: "Detaylar", episodes_btn: "Bölümler", empty_title: "Henüz medya bulunamadı",
      empty_desc: "Medya klasörünüze MP4, WebM, MKV veya AVI dosyalarınızı bırakın ve yeniden tara düğmesine basın.",
      empty_hint: "Bu bilgisayarda çalışıyorsanız Stüdyo düğmesinden istediğiniz film klasörünü tek tıkla seçebilirsiniz.",
      choose_folder: "Klasör Seç", rescan_now: "Klasörü Şimdi Tara", splash_skip: "Geçmek için tıklayın",
      pin_title: "Ev İçi Giriş PIN'i", pin_desc: "Devam etmek için sunucuda ayarlanan PIN kodunu girin.",
      pin_submit: "Giriş Yap", studio_title: "Yönetim Stüdyosu",
      studio_subtitle: "Yalnızca bu bilgisayardan erişilebilir • Diğer ev cihazları salt-okunur izler",
      tab_setup: "Bağlantı & Klasör", tab_media: "Medya, Kapak & Etiket", tab_branding: "Splash & Görünüm",
      tab_shield: "Güvenlik & USB Kalkanı", back_btn: "← Geri", mode_direct: "Doğrudan",
      mode_copy: "Hızlı Dönüştür", mode_transcode: "Tam Dönüştür", sub_off: "Altyazı Kapalı",
      next_ep: "Sonraki Bölüm ▶",
      player_hints: "Boşluk/Enter: Oynat-Duraklat • Sol/Sağ Ok: ±10 sn • F: Tam ekran • M: Sessiz • C: Altyazı • Esc: Çıkış",
      all_tags: "Tümü", sec_continue: "İzlemeye Devam Et", sec_movies: "Filmler", sec_series: "Diziler",
      sec_videos: "Videolar", sec_recent: "Yeni Eklenenler", sec_search: "Arama Sonuçları",
      badge_continue: "İZLEMEYE DEVAM ET", badge_movie: "ÖNE ÇIKAN FİLM", badge_series: "ÖNE ÇIKAN DİZİ",
      badge_video: "VİDEO", edit_btn: "Düzenle", season_lbl: "Sezon", ep_lbl: "Bölüm", watched_lbl: "İzlendi",
      tag_prefix: "Etiket", alert_suspicious: "şüpheli dosya engellendi",
      shield_clean: "Seçili medya klasöründe tehlikeli çalıştırılabilir dosya, betik veya sahte medya imzası tespit edilmedi.",
      shield_fw_ok: "Windows Çıkış İzolasyonu Aktif", shield_fw_missing: "İzolasyon Kuralı Bulunamadı",
      shield_fw_os: "İşletim Sistemi Kuralı Gerekli",
    },
    en: {
      nav_home: "Home", nav_movies: "Movies", nav_series: "Series", nav_videos: "Videos",
      search_ph: "Search movies, series, tags...", add_profile: "Add profile", rescan: "Rescan folder",
      studio_btn: "Studio", security_btn: "Security", host_connect_label: "Connect from TV / Phone / Other PCs:",
      copy_url: "Copy URL", host_studio_btn: "Folder, Covers & Splash Settings", play_btn: "▶ Play",
      details_btn: "Details", episodes_btn: "Episodes", empty_title: "No media found yet",
      empty_desc: "Add MP4, WebM, MKV or AVI files into your media folder and click rescan.",
      empty_hint: "On this host PC, use the Studio button to pick any movie folder with one click.",
      choose_folder: "Choose Folder", rescan_now: "Rescan Folder Now", splash_skip: "Click to skip",
      pin_title: "Household Login PIN", pin_desc: "Enter the PIN configured on the server to continue.",
      pin_submit: "Sign In", studio_title: "Admin Studio",
      studio_subtitle: "Accessible only on this PC • Other devices are view-only",
      tab_setup: "Connection & Folder", tab_media: "Media, Covers & Tags", tab_branding: "Splash & Appearance",
      tab_shield: "Security & USB Shield", back_btn: "← Back", mode_direct: "Direct Play",
      mode_copy: "Fast Remux", mode_transcode: "Full Transcode", sub_off: "Subtitles Off",
      next_ep: "Next Episode ▶",
      player_hints: "Space/Enter: Play-Pause • Left/Right: ±10s • F: Fullscreen • M: Mute • C: Subtitles • Esc: Close",
      all_tags: "All", sec_continue: "Continue Watching", sec_movies: "Movies", sec_series: "Series",
      sec_videos: "Videos", sec_recent: "Recently Added", sec_search: "Search Results",
      badge_continue: "CONTINUE WATCHING", badge_movie: "FEATURED MOVIE", badge_series: "FEATURED SERIES",
      badge_video: "VIDEO", edit_btn: "Edit", season_lbl: "Season", ep_lbl: "Episode", watched_lbl: "Watched",
      tag_prefix: "Tag", alert_suspicious: "suspicious files blocked",
      shield_clean: "No dangerous executables, scripts, or fake media headers detected in the selected folder.",
      shield_fw_ok: "Windows Outbound Isolation Active", shield_fw_missing: "Isolation Rule Missing",
      shield_fw_os: "OS Firewall Rule Required",
    },
    de: {
      nav_home: "Start", nav_movies: "Filme", nav_series: "Serien", nav_videos: "Videos",
      search_ph: "Filme, Serien, Tags suchen...", add_profile: "Profil hinzufügen", rescan: "Neu scannen",
      studio_btn: "Studio", security_btn: "Sicherheit", host_connect_label: "Von TV / Handy / PC verbinden:",
      copy_url: "URL kopieren", host_studio_btn: "Ordner, Cover & Splash", play_btn: "▶ Abspielen",
      details_btn: "Details", episodes_btn: "Folgen", empty_title: "Noch keine Medien gefunden",
      empty_desc: "Lege MP4-, WebM-, MKV- oder AVI-Dateien in deinen Medienordner und scanne erneut.",
      empty_hint: "Auf diesem PC kannst du im Studio mit einem Klick einen Ordner wählen.",
      choose_folder: "Ordner wählen", rescan_now: "Jetzt scannen", splash_skip: "Zum Überspringen klicken",
      pin_title: "Heimnetz-PIN", pin_desc: "Gib die auf dem Server eingestellte PIN ein.",
      pin_submit: "Anmelden", studio_title: "Verwaltungs-Studio",
      studio_subtitle: "Nur auf diesem PC verfügbar • Andere Geräte nur ansehen",
      tab_setup: "Verbindung & Ordner", tab_media: "Medien, Cover & Tags", tab_branding: "Splash & Design",
      tab_shield: "Sicherheit & USB-Schutz", back_btn: "← Zurück", mode_direct: "Direkt",
      mode_copy: "Schnell-Remux", mode_transcode: "Transkodieren", sub_off: "Untertitel aus",
      next_ep: "Nächste Folge ▶",
      player_hints: "Leertaste: Pause • Links/Rechts: ±10s • F: Vollbild • M: Stumm • C: Untertitel • Esc: Schließen",
      all_tags: "Alle", sec_continue: "Weiterschauen", sec_movies: "Filme", sec_series: "Serien",
      sec_videos: "Videos", sec_recent: "Neu hinzugefügt", sec_search: "Suchergebnisse",
      badge_continue: "WEITERSCHAUEN", badge_movie: "TOP-FILM", badge_series: "TOP-SERIE",
      badge_video: "VIDEO", edit_btn: "Bearbeiten", season_lbl: "Staffel", ep_lbl: "Folge", watched_lbl: "Gesehen",
      tag_prefix: "Tag", alert_suspicious: "verdächtige Dateien blockiert",
      shield_clean: "Keine gefährlichen ausführbaren Dateien, Skripte oder gefälschten Medien erkannt.",
      shield_fw_ok: "Windows-Isolation aktiv", shield_fw_missing: "Isolationsregel fehlt",
      shield_fw_os: "OS-Firewall-Regel erforderlich",
    },
    fr: {
      nav_home: "Accueil", nav_movies: "Films", nav_series: "Séries", nav_videos: "Vidéos",
      search_ph: "Rechercher films, séries, tags...", add_profile: "Ajouter un profil", rescan: "Rescanner",
      studio_btn: "Studio", security_btn: "Sécurité", host_connect_label: "Connexion TV / Téléphone / PC :",
      copy_url: "Copier l'URL", host_studio_btn: "Dossier, Affiches & Splash", play_btn: "▶ Lire",
      details_btn: "Détails", episodes_btn: "Épisodes", empty_title: "Aucun média trouvé",
      empty_desc: "Ajoutez des fichiers MP4, WebM, MKV ou AVI dans votre dossier puis relancez l'analyse.",
      empty_hint: "Sur ce PC, utilisez le bouton Studio pour choisir un dossier en un clic.",
      choose_folder: "Choisir un dossier", rescan_now: "Scanner maintenant", splash_skip: "Cliquer pour passer",
      pin_title: "Code PIN du foyer", pin_desc: "Entrez le code PIN configuré sur le serveur.",
      pin_submit: "Connexion", studio_title: "Studio d'administration",
      studio_subtitle: "Accessible uniquement sur ce PC • Lecture seule sur le réseau",
      tab_setup: "Connexion & Dossier", tab_media: "Médias, Affiches & Tags", tab_branding: "Splash & Apparence",
      tab_shield: "Sécurité & Bouclier USB", back_btn: "← Retour", mode_direct: "Direct",
      mode_copy: "Remux rapide", mode_transcode: "Transcodage complet", sub_off: "Sous-titres off",
      next_ep: "Épisode suivant ▶",
      player_hints: "Espace : Pause • Flèches : ±10s • F : Plein écran • M : Muet • C : Sous-titres • Esc : Fermer",
      all_tags: "Tous", sec_continue: "Reprendre la lecture", sec_movies: "Films", sec_series: "Séries",
      sec_videos: "Vidéos", sec_recent: "Ajouts récents", sec_search: "Résultats",
      badge_continue: "REPRENDRE", badge_movie: "FILM À LA UNE", badge_series: "SÉRIE À LA UNE",
      badge_video: "VIDÉO", edit_btn: "Modifier", season_lbl: "Saison", ep_lbl: "Épisode", watched_lbl: "Vu",
      tag_prefix: "Tag", alert_suspicious: "fichiers suspects bloqués",
      shield_clean: "Aucun fichier exécutable, script ou faux média détecté.",
      shield_fw_ok: "Isolation Windows active", shield_fw_missing: "Règle d'isolation manquante",
      shield_fw_os: "Règle pare-feu OS requise",
    },
    es: {
      nav_home: "Inicio", nav_movies: "Películas", nav_series: "Series", nav_videos: "Videos",
      search_ph: "Buscar películas, series, etiquetas...", add_profile: "Añadir perfil", rescan: "Volver a escanear",
      studio_btn: "Estudio", security_btn: "Seguridad", host_connect_label: "Conectar desde TV / Móvil / PC:",
      copy_url: "Copiar URL", host_studio_btn: "Carpeta, Portadas y Splash", play_btn: "▶ Reproducir",
      details_btn: "Detalles", episodes_btn: "Episodios", empty_title: "No se encontraron medios",
      empty_desc: "Añade archivos MP4, WebM, MKV o AVI a tu carpeta y vuelve a escanear.",
      empty_hint: "En este PC usa el botón Estudio para elegir cualquier carpeta con un clic.",
      choose_folder: "Elegir carpeta", rescan_now: "Escanear ahora", splash_skip: "Clic para omitir",
      pin_title: "PIN del hogar", pin_desc: "Introduce el PIN configurado en el servidor.",
      pin_submit: "Entrar", studio_title: "Estudio de administración",
      studio_subtitle: "Solo accesible en este PC • Otros dispositivos solo ven",
      tab_setup: "Conexión y Carpeta", tab_media: "Medios, Portadas y Etiquetas", tab_branding: "Splash y Apariencia",
      tab_shield: "Seguridad y Escudo USB", back_btn: "← Volver", mode_direct: "Directo",
      mode_copy: "Remux rápido", mode_transcode: "Transcodificación", sub_off: "Subtítulos off",
      next_ep: "Siguiente episodio ▶",
      player_hints: "Espacio: Pausa • Flechas: ±10s • F: Pantalla completa • M: Silencio • C: Subtítulos • Esc: Cerrar",
      all_tags: "Todos", sec_continue: "Seguir viendo", sec_movies: "Películas", sec_series: "Series",
      sec_videos: "Videos", sec_recent: "Añadidos recientemente", sec_search: "Resultados",
      badge_continue: "SEGUIR VIENDO", badge_movie: "PELÍCULA DESTACADA", badge_series: "SERIE DESTACADA",
      badge_video: "VIDEO", edit_btn: "Editar", season_lbl: "Temporada", ep_lbl: "Episodio", watched_lbl: "Visto",
      tag_prefix: "Etiqueta", alert_suspicious: "archivos sospechosos bloqueados",
      shield_clean: "No se detectaron ejecutables peligrosos, scripts ni medios falsos.",
      shield_fw_ok: "Aislamiento Windows activo", shield_fw_missing: "Falta regla de aislamiento",
      shield_fw_os: "Se requiere regla de firewall",
    },
  };

  function detectBrowserLang() {
    const raw = (navigator.language || "tr").slice(0, 2).toLowerCase();
    return I18N[raw] ? raw : "tr";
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

  function t(key) {
    return (I18N[state.lang] && I18N[state.lang][key]) || I18N.tr[key] || key;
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
    if (state.info) {
      const alertBtn = $("host-shield-alert-btn");
      const susp = Number(state.info.suspicious_count || 0);
      if (state.info.is_local_admin && susp > 0) {
        alertBtn.textContent = `⚠ ${susp} ${t("alert_suspicious")}`;
      }
    }
    if (state.library) render();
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
      alertBtn.textContent = `⚠ ${susp} ${t("alert_suspicious")}`;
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
    } else if (state.library.movies.length > 0) {
      const it = state.library.movies[0];
      target = { type: "media", item: it };
      badge = t("badge_movie");
      title = it.title;
      meta = [it.year, it.extension.toUpperCase(), formatBytes(it.size_bytes)].filter(Boolean).join(" • ");
      desc = it.description || "";
      tags = it.tags || [];
    } else if (state.library.series.length > 0) {
      const s = state.library.series[0];
      target = { type: "series", item: s };
      badge = t("badge_series");
      title = s.name;
      meta = `${s.seasons.length} ${t("season_lbl")} • ${s.episode_count} ${t("ep_lbl")}`;
    } else if (state.library.videos.length > 0) {
      const it = state.library.videos[0];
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
      if (!state.searchQuery) return true;
      return (
        s.name.toLocaleLowerCase("tr").includes(state.searchQuery) ||
        s.seasons.some((se) => se.episodes.some(matchesFilter))
      );
    });

    if (state.searchQuery || state.activeTag) {
      const label = state.activeTag
        ? `${t("tag_prefix")}: ${state.activeTag}`
        : t("sec_search");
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
      const recent = (state.library.recent || []).slice(0, 15);
      if (recent.length) addSection(container, t("sec_recent"), recent.map(createMediaCard));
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
  document.querySelectorAll(".lang-pick-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      applyLanguage(btn.dataset.lang, true);
      $("lang-overlay").classList.add("hidden");
    });
  });
  $("lang-select").addEventListener("change", (e) => {
    applyLanguage(e.target.value, true);
  });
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
