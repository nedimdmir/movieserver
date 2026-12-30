pub mod admin;
pub mod config;
pub mod library;
pub mod qr;
pub mod security;
pub mod settings;
pub mod state;
pub mod streaming;
pub mod subtitles;
pub mod transcode;

use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::sync::{RwLock, Semaphore};

use crate::admin::{
    browse_dirs_handler, delete_branding_image_handler, delete_media_poster_handler,
    delete_profile_handler, get_admin_settings_handler, media_dirs_handler,
    security_status_handler, set_media_dir_handler, update_branding_handler,
    update_media_metadata_handler, update_pin_handler, update_profile_rules_handler,
    upload_branding_image_handler, upload_media_poster_handler,
};
use crate::config::Config;
use crate::library::{scan_library, Library};
use crate::qr::render_qr_svg;
use crate::security::{
    canonical_within_any, compute_self_sha256, find_verified_image, is_loopback_ip,
    security_middleware, RateLimiter, SessionAuth, SESSION_COOKIE_NAME,
};
use crate::settings::{branding_theme_css, AppSettings, BrandingConfig};
use crate::state::AppPersistentState;
use crate::streaming::{poster_handler, stream_media_handler};
use crate::subtitles::load_sanitized_vtt;
use crate::transcode::{
    detect_ffmpeg, detect_ffprobe, embedded_sub_handler, probe_media_handler, transcode_handler,
    MediaProbe,
};

const INDEX_HTML: &str = include_str!("web/index.html");
const STYLE_CSS: &str = include_str!("web/style.css");
const I18N_JS: &str = include_str!("web/i18n.js");
const APP_JS: &str = include_str!("web/app.js");
const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
const FAVICON_ICO: &[u8] = include_bytes!("../assets/icon.ico");
const MAX_IMAGE_UPLOAD_BYTES: usize = 10 * 1024 * 1024;

pub type TitleCallback = Arc<dyn Fn(String) + Send + Sync>;

pub struct AppState {
    pub config: Config,
    pub canonical_media_dirs: RwLock<Vec<PathBuf>>,
    pub settings: RwLock<AppSettings>,
    pub library: RwLock<Arc<Library>>,
    pub persistent: RwLock<AppPersistentState>,
    pub ffmpeg_available: bool,
    pub ffprobe_available: bool,
    pub transcode_sem: Arc<Semaphore>,
    pub thumb_sem: Arc<Semaphore>,
    pub conn_sem: Arc<Semaphore>,
    pub rate_limiter: Arc<RateLimiter>,
    pub auth: RwLock<Option<Arc<SessionAuth>>>,
    pub probe_cache: RwLock<HashMap<String, MediaProbe>>,
    pub on_title_change: RwLock<Option<TitleCallback>>,
    pub self_sha256: String,
    pub lan_url: RwLock<String>,
    pub active_pids: Mutex<Vec<u32>>,
}

impl AppState {
    pub fn register_child_pid(&self, pid: u32) {
        if let Ok(mut pids) = self.active_pids.lock() {
            if !pids.contains(&pid) {
                pids.push(pid);
            }
        }
    }

    pub fn unregister_child_pid(&self, pid: u32) {
        if let Ok(mut pids) = self.active_pids.lock() {
            pids.retain(|&p| p != pid);
        }
    }

    pub fn kill_all_children(&self) {
        let pids: Vec<u32> = self
            .active_pids
            .lock()
            .map(|mut v| std::mem::take(&mut *v))
            .unwrap_or_default();
        for pid in pids {
            kill_pid(pid);
        }
    }
}

fn kill_pid(pid: u32) {
    use std::process::{Command, Stdio};
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F", "/T"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("kill")
            .args(["-9", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// Discovers the local LAN IP without sending any packets on the network.
pub fn detect_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        for probe in ["192.168.1.1:80", "10.255.255.255:1", "172.16.0.1:80"] {
            if sock.connect(probe).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    let ip = addr.ip();
                    if !ip.is_unspecified() && !ip.is_loopback() {
                        return ip.to_string();
                    }
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

pub fn format_lan_url(host: &str, port: u16) -> String {
    let lan_ip = if host == "0.0.0.0" || host == "::" {
        detect_lan_ip()
    } else {
        host.to_string()
    };
    format!("http://{lan_ip}:{port}")
}

pub async fn rescan_now(state: &Arc<AppState>) -> (usize, usize) {
    let roots = state.canonical_media_dirs.read().await.clone();
    let settings = state.settings.read().await.clone();
    let data_dir = state.config.data_dir.clone();
    let Ok(new_lib) =
        tokio::task::spawn_blocking(move || scan_library(&roots, &settings, &data_dir)).await
    else {
        let lib = state.library.read().await;
        return (lib.items.len(), lib.rejected_count);
    };
    let count = new_lib.items.len();
    let rejected = new_lib.rejected_count;
    *state.library.write().await = Arc::new(new_lib);
    state.probe_cache.write().await.clear();
    (count, rejected)
}

pub fn init_app_state(cfg: Config) -> Result<Arc<AppState>, String> {
    std::fs::create_dir_all(&cfg.data_dir)
        .map_err(|e| format!("Failed to create data dir {:?}: {e}", cfg.data_dir))?;
    let _ = std::fs::create_dir_all(cfg.data_dir.join("thumbs"));
    let _ = std::fs::create_dir_all(cfg.data_dir.join("posters"));
    let _ = std::fs::create_dir_all(cfg.data_dir.join("branding"));

    let settings = AppSettings::load(&cfg.data_dir);

    let canonical_media_dirs: Vec<PathBuf> = if cfg.media_dir_explicit {
        std::fs::create_dir_all(&cfg.media_dir)
            .map_err(|e| format!("Failed to create media dir {:?}: {e}", cfg.media_dir))?;
        let canon = std::fs::canonicalize(&cfg.media_dir)
            .map_err(|e| format!("Failed to canonicalize media dir: {e}"))?;
        vec![canon]
    } else {
        let mut dirs: Vec<PathBuf> = Vec::new();
        for p in settings.effective_media_dirs(&cfg.media_dir) {
            if p.is_dir() {
                if let Ok(canon) = std::fs::canonicalize(&p) {
                    if !dirs.contains(&canon) {
                        dirs.push(canon);
                    }
                }
            }
        }
        if dirs.is_empty() {
            std::fs::create_dir_all(&cfg.media_dir)
                .map_err(|e| format!("Failed to create media dir {:?}: {e}", cfg.media_dir))?;
            let canon = std::fs::canonicalize(&cfg.media_dir)
                .map_err(|e| format!("Failed to canonicalize media dir: {e}"))?;
            dirs.push(canon);
        }
        dirs
    };

    let initial_lib = scan_library(&canonical_media_dirs, &settings, &cfg.data_dir);
    let persistent = AppPersistentState::load(&cfg.data_dir);
    let ffmpeg_available = detect_ffmpeg();
    let ffprobe_available = detect_ffprobe();
    let auth = if let Some(pin) = cfg.pin.as_deref() {
        Some(Arc::new(SessionAuth::new(pin)))
    } else {
        settings
            .pin_auth
            .clone()
            .map(|salted| Arc::new(SessionAuth::from_salted(salted)))
    };
    let self_sha256 = compute_self_sha256().unwrap_or_else(|| "unavailable".to_string());
    let lan_url = format_lan_url(&cfg.host, cfg.port);

    Ok(Arc::new(AppState {
        transcode_sem: Arc::new(Semaphore::new(cfg.max_transcodes)),
        thumb_sem: Arc::new(Semaphore::new(2)),
        conn_sem: Arc::new(Semaphore::new(cfg.max_connections)),
        rate_limiter: Arc::new(RateLimiter::new()),
        config: cfg,
        canonical_media_dirs: RwLock::new(canonical_media_dirs),
        settings: RwLock::new(settings),
        library: RwLock::new(Arc::new(initial_lib)),
        persistent: RwLock::new(persistent),
        ffmpeg_available,
        ffprobe_available,
        auth: RwLock::new(auth),
        probe_cache: RwLock::new(HashMap::new()),
        on_title_change: RwLock::new(None),
        self_sha256,
        lan_url: RwLock::new(lan_url),
        active_pids: Mutex::new(Vec::new()),
    }))
}

pub fn build_app(state: Arc<AppState>) -> Router {
    let upload_routes = Router::new()
        .route(
            "/api/admin/branding/image/{kind}",
            post(upload_branding_image_handler),
        )
        .route(
            "/api/admin/media/{id}/poster",
            post(upload_media_poster_handler),
        )
        .layer(DefaultBodyLimit::max(MAX_IMAGE_UPLOAD_BYTES));

    Router::new()
        .route("/", get(index_handler))
        .route("/assets/style.css", get(style_handler))
        .route("/assets/i18n.js", get(i18n_script_handler))
        .route("/assets/app.js", get(script_handler))
        .route("/assets/logo.png", get(logo_png_handler))
        .route("/favicon.ico", get(favicon_handler))
        .route("/api/branding", get(branding_handler))
        .route("/api/branding/theme.css", get(branding_theme_css_handler))
        .route("/api/branding/image/{kind}", get(branding_image_handler))
        .route("/api/qr.svg", get(qr_svg_handler))
        .route("/api/auth/status", get(auth_status_handler))
        .route("/api/auth/login", post(auth_login_handler))
        .route("/api/auth/logout", post(auth_logout_handler))
        .route("/api/info", get(info_handler))
        .route("/api/library", get(library_handler))
        .route("/api/rescan", post(rescan_handler))
        .route("/api/stream/{id}", get(stream_media_handler))
        .route("/api/transcode/{id}", get(transcode_handler))
        .route("/api/probe/{id}", get(probe_media_handler))
        .route(
            "/api/embedded-sub/{id}/{stream_idx}",
            get(embedded_sub_handler),
        )
        .route("/api/poster/{id}", get(poster_handler))
        .route("/api/subtitle/{id}/{idx}", get(subtitle_handler))
        .route("/api/state", get(get_state_handler))
        .route("/api/progress", post(update_progress_handler))
        .route("/api/profiles", post(add_profile_handler))
        .route("/api/admin/settings", get(get_admin_settings_handler))
        .route("/api/admin/security-status", get(security_status_handler))
        .route("/api/admin/browse", get(browse_dirs_handler))
        .route("/api/admin/media-dir", post(set_media_dir_handler))
        .route("/api/admin/media-dirs", post(media_dirs_handler))
        .route("/api/admin/pin", post(update_pin_handler))
        .route(
            "/api/admin/profile-rules",
            post(update_profile_rules_handler),
        )
        .route("/api/admin/profiles/{name}", delete(delete_profile_handler))
        .route("/api/admin/branding", post(update_branding_handler))
        .route(
            "/api/admin/branding/image/{kind}",
            delete(delete_branding_image_handler),
        )
        .route("/api/admin/media/{id}", post(update_media_metadata_handler))
        .route(
            "/api/admin/media/{id}/poster",
            delete(delete_media_poster_handler),
        )
        .merge(upload_routes)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_middleware,
        ))
        .with_state(state)
}

async fn index_handler() -> Response {
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        INDEX_HTML,
    )
        .into_response()
}

async fn style_handler() -> Response {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], STYLE_CSS).into_response()
}

async fn i18n_script_handler() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        I18N_JS,
    )
        .into_response()
}

async fn script_handler() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        APP_JS,
    )
        .into_response()
}

async fn logo_png_handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO_PNG,
    )
        .into_response()
}

async fn favicon_handler(State(state): State<Arc<AppState>>) -> Response {
    let dir = state.config.data_dir.join("branding");
    if let Some((p, mime)) = find_verified_image(&dir, "logo") {
        if let Ok(bytes) = tokio::fs::read(&p).await {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
                .header(header::CACHE_CONTROL, "no-store")
                .body(axum::body::Body::from(bytes))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        }
    }
    (
        [
            (header::CONTENT_TYPE, "image/x-icon"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        FAVICON_ICO,
    )
        .into_response()
}

async fn qr_svg_handler(State(state): State<Arc<AppState>>) -> Response {
    let url = state.lan_url.read().await.clone();
    match render_qr_svg(&url) {
        Ok(svg) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")
            .header(header::CACHE_CONTROL, "no-store")
            .body(axum::body::Body::from(svg))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        Err(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
    }
}

async fn branding_handler(State(state): State<Arc<AppState>>) -> Json<BrandingConfig> {
    Json(state.settings.read().await.branding.clone())
}

async fn branding_theme_css_handler(State(state): State<Arc<AppState>>) -> Response {
    let css = branding_theme_css(&state.settings.read().await.branding);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .body(axum::body::Body::from(css))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn branding_image_handler(
    State(state): State<Arc<AppState>>,
    Path(kind): Path<String>,
) -> Response {
    if kind != "splash" && kind != "logo" {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }
    let dir = state.config.data_dir.join("branding");
    if let Some((p, mime)) = find_verified_image(&dir, &kind) {
        if let Ok(bytes) = tokio::fs::read(&p).await {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
                .header(header::CACHE_CONTROL, "no-store")
                .body(axum::body::Body::from(bytes))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        }
    }
    (StatusCode::NOT_FOUND, "Image not found").into_response()
}

#[derive(Serialize)]
struct AuthStatusResp {
    pin_required: bool,
    authenticated: bool,
}

async fn auth_status_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Json<AuthStatusResp> {
    let auth_opt = state.auth.read().await.clone();
    let (pin_required, authenticated) = match auth_opt {
        Some(auth) => (true, auth.is_request_authenticated(&headers)),
        None => (false, true),
    };
    Json(AuthStatusResp {
        pin_required,
        authenticated,
    })
}

#[derive(Deserialize)]
struct LoginReq {
    pin: String,
}

async fn auth_login_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginReq>,
) -> Response {
    let auth_opt = state.auth.read().await.clone();
    let Some(auth) = auth_opt else {
        return Json(serde_json::json!({ "ok": true })).into_response();
    };
    if !auth.verify_pin(req.pin.trim()) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Hatali PIN" })),
        )
            .into_response();
    }
    let token = auth.create_token();
    let cookie = format!("{SESSION_COOKIE_NAME}={token}; HttpOnly; SameSite=Strict; Path=/");
    let mut resp = Json(serde_json::json!({ "ok": true })).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    resp
}

async fn auth_logout_handler() -> Response {
    let cookie = format!("{SESSION_COOKIE_NAME}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0");
    let mut resp = Json(serde_json::json!({ "ok": true })).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    resp
}

#[derive(Serialize)]
struct InfoResp {
    version: &'static str,
    lan_url: String,
    ffmpeg_available: bool,
    ffprobe_available: bool,
    lan_only: bool,
    pin_enabled: bool,
    binary_sha256: String,
    media_count: usize,
    rejected_count: usize,
    suspicious_count: usize,
    is_local_admin: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    media_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    media_dirs: Option<Vec<String>>,
}

async fn info_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Json<InfoResp> {
    let is_local_admin = is_loopback_ip(addr.ip());
    let lib = state.library.read().await;
    let lan_url = state.lan_url.read().await.clone();
    let pin_enabled = state.auth.read().await.is_some();
    let (media_dir, media_dirs) = if is_local_admin {
        let dirs: Vec<String> = state
            .canonical_media_dirs
            .read()
            .await
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        (dirs.first().cloned(), Some(dirs))
    } else {
        (None, None)
    };
    Json(InfoResp {
        version: env!("CARGO_PKG_VERSION"),
        lan_url,
        ffmpeg_available: state.ffmpeg_available,
        ffprobe_available: state.ffprobe_available,
        lan_only: !state.config.allow_non_lan,
        pin_enabled,
        binary_sha256: state.self_sha256.clone(),
        media_count: lib.items.len(),
        rejected_count: lib.rejected_count,
        suspicious_count: lib.suspicious_count,
        is_local_admin,
        media_dir,
        media_dirs,
    })
}

async fn library_handler(State(state): State<Arc<AppState>>) -> Response {
    let lib = state.library.read().await.clone();
    match serde_json::to_vec(&*lib) {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
            .header(header::CACHE_CONTROL, "no-store")
            .body(axum::body::Body::from(bytes))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Serialization failed").into_response(),
    }
}

async fn rescan_handler(State(state): State<Arc<AppState>>) -> Response {
    let (count, rejected) = rescan_now(&state).await;
    Json(serde_json::json!({
        "ok": true,
        "media_count": count,
        "rejected_count": rejected
    }))
    .into_response()
}

async fn subtitle_handler(
    State(state): State<Arc<AppState>>,
    Path((id, idx)): Path<(String, usize)>,
) -> Response {
    let track = {
        let lib = state.library.read().await;
        lib.items
            .get(&id)
            .and_then(|item| item.subtitles.get(idx).cloned())
    };
    let Some(track) = track else {
        return (StatusCode::NOT_FOUND, "Subtitle not found").into_response();
    };
    let canon_roots = state.canonical_media_dirs.read().await.clone();
    let Some(safe_path) = canonical_within_any(&canon_roots, &track.path) else {
        return (StatusCode::FORBIDDEN, "Invalid subtitle path").into_response();
    };
    match tokio::task::spawn_blocking(move || load_sanitized_vtt(&safe_path)).await {
        Ok(Ok(vtt)) => ([(header::CONTENT_TYPE, "text/vtt; charset=utf-8")], vtt).into_response(),
        _ => (StatusCode::UNPROCESSABLE_ENTITY, "Invalid subtitle file").into_response(),
    }
}

async fn get_state_handler(State(state): State<Arc<AppState>>) -> Json<AppPersistentState> {
    Json(state.persistent.read().await.clone())
}

#[derive(Deserialize)]
struct ProgressReq {
    profile: String,
    media_id: String,
    position: f64,
    duration: f64,
}

async fn update_progress_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ProgressReq>,
) -> Response {
    // Reject progress writes for nonexistent media IDs so state.json cannot be bloated.
    let exists = state.library.read().await.items.contains_key(&req.media_id);
    if !exists {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Medya bulunamadi" })),
        )
            .into_response();
    }

    let mut persistent = state.persistent.write().await;
    match persistent.update_progress(&req.profile, &req.media_id, req.position, req.duration) {
        Ok(entry) => {
            if let Err(e) = persistent.save(&state.config.data_dir) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response();
            }
            Json(serde_json::json!({ "ok": true, "entry": entry })).into_response()
        }
        Err(msg) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct AddProfileReq {
    name: String,
}

async fn add_profile_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddProfileReq>,
) -> Response {
    let mut persistent = state.persistent.write().await;
    match persistent.add_profile(&req.name) {
        Ok(name) => {
            if let Err(e) = persistent.save(&state.config.data_dir) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response();
            }
            Json(serde_json::json!({
                "ok": true,
                "name": name,
                "profiles": persistent.profiles
            }))
            .into_response()
        }
        Err(msg) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        )
            .into_response(),
    }
}
