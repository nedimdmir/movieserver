pub mod config;
pub mod library;
pub mod security;
pub mod state;
pub mod streaming;
pub mod subtitles;
pub mod transcode;

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::net::UdpSocket;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{RwLock, Semaphore};

use crate::config::Config;
use crate::library::{scan_library, Library};
use crate::security::{
    canonical_within, compute_self_sha256, security_middleware, RateLimiter, SessionAuth,
    SESSION_COOKIE_NAME,
};
use crate::state::AppPersistentState;
use crate::streaming::{poster_handler, stream_media_handler};
use crate::subtitles::load_sanitized_vtt;
use crate::transcode::{detect_ffmpeg, transcode_handler};

const INDEX_HTML: &str = include_str!("web/index.html");
const STYLE_CSS: &str = include_str!("web/style.css");
const APP_JS: &str = include_str!("web/app.js");

pub struct AppState {
    pub config: Config,
    pub canonical_media_dir: PathBuf,
    pub library: RwLock<Library>,
    pub persistent: RwLock<AppPersistentState>,
    pub ffmpeg_available: bool,
    pub transcode_sem: Arc<Semaphore>,
    pub thumb_sem: Arc<Semaphore>,
    pub conn_sem: Arc<Semaphore>,
    pub rate_limiter: Arc<RateLimiter>,
    pub auth: Option<Arc<SessionAuth>>,
    pub self_sha256: String,
    pub lan_url: String,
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

pub fn init_app_state(cfg: Config) -> Result<Arc<AppState>, String> {
    std::fs::create_dir_all(&cfg.media_dir)
        .map_err(|e| format!("Failed to create media dir {:?}: {e}", cfg.media_dir))?;
    std::fs::create_dir_all(&cfg.data_dir)
        .map_err(|e| format!("Failed to create data dir {:?}: {e}", cfg.data_dir))?;
    let _ = std::fs::create_dir_all(cfg.data_dir.join("thumbs"));

    let canonical_media_dir = std::fs::canonicalize(&cfg.media_dir)
        .map_err(|e| format!("Failed to canonicalize media dir: {e}"))?;

    let initial_lib = scan_library(&canonical_media_dir);
    let persistent = AppPersistentState::load(&cfg.data_dir);
    let ffmpeg_available = detect_ffmpeg();
    let auth = cfg.pin.as_deref().map(|p| Arc::new(SessionAuth::new(p)));
    let self_sha256 = compute_self_sha256().unwrap_or_else(|| "unavailable".to_string());
    let lan_ip = if cfg.host == "0.0.0.0" || cfg.host == "::" {
        detect_lan_ip()
    } else {
        cfg.host.clone()
    };
    let lan_url = format!("http://{lan_ip}:{}", cfg.port);

    Ok(Arc::new(AppState {
        transcode_sem: Arc::new(Semaphore::new(cfg.max_transcodes)),
        thumb_sem: Arc::new(Semaphore::new(2)),
        conn_sem: Arc::new(Semaphore::new(cfg.max_connections)),
        rate_limiter: Arc::new(RateLimiter::new()),
        config: cfg,
        canonical_media_dir,
        library: RwLock::new(initial_lib),
        persistent: RwLock::new(persistent),
        ffmpeg_available,
        auth,
        self_sha256,
        lan_url,
    }))
}

pub fn build_app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(index_handler))
        .route("/assets/style.css", get(style_handler))
        .route("/assets/app.js", get(script_handler))
        .route("/api/auth/status", get(auth_status_handler))
        .route("/api/auth/login", post(auth_login_handler))
        .route("/api/auth/logout", post(auth_logout_handler))
        .route("/api/info", get(info_handler))
        .route("/api/library", get(library_handler))
        .route("/api/rescan", post(rescan_handler))
        .route("/api/stream/{id}", get(stream_media_handler))
        .route("/api/transcode/{id}", get(transcode_handler))
        .route("/api/poster/{id}", get(poster_handler))
        .route("/api/subtitle/{id}/{idx}", get(subtitle_handler))
        .route("/api/state", get(get_state_handler))
        .route("/api/progress", post(update_progress_handler))
        .route("/api/profiles", post(add_profile_handler))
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

#[derive(Serialize)]
struct AuthStatusResp {
    pin_required: bool,
    authenticated: bool,
}

async fn auth_status_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Json<AuthStatusResp> {
    let (pin_required, authenticated) = match &state.auth {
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
    let Some(auth) = &state.auth else {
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
    lan_only: bool,
    pin_enabled: bool,
    binary_sha256: String,
    media_count: usize,
    rejected_count: usize,
}

async fn info_handler(State(state): State<Arc<AppState>>) -> Json<InfoResp> {
    let lib = state.library.read().await;
    Json(InfoResp {
        version: env!("CARGO_PKG_VERSION"),
        lan_url: state.lan_url.clone(),
        ffmpeg_available: state.ffmpeg_available,
        lan_only: !state.config.allow_non_lan,
        pin_enabled: state.auth.is_some(),
        binary_sha256: state.self_sha256.clone(),
        media_count: lib.items.len(),
        rejected_count: lib.rejected_count,
    })
}

async fn library_handler(State(state): State<Arc<AppState>>) -> Json<Library> {
    let lib = state.library.read().await.clone();
    Json(lib)
}

async fn rescan_handler(State(state): State<Arc<AppState>>) -> Response {
    let root = state.canonical_media_dir.clone();
    let Ok(new_lib) = tokio::task::spawn_blocking(move || scan_library(&root)).await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Rescan failed").into_response();
    };
    let count = new_lib.items.len();
    let rejected = new_lib.rejected_count;
    *state.library.write().await = new_lib;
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
    let Some(safe_path) = canonical_within(&state.canonical_media_dir, &track.path) else {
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
