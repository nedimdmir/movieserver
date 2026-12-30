use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::path::{Path as StdPath, PathBuf};
use std::sync::Arc;

use crate::config::firewall_rules_text;
use crate::library::Category;
use crate::rescan_now;
use crate::security::{detect_image_magic, hash_pin_with_salt, SessionAuth};
use crate::settings::{sanitize_branding_update, sanitize_tags, MediaOverride};
use crate::AppState;

const IMAGE_EXTS: &[&str] = &["jpg", "png", "webp"];
const MAX_MEDIA_DIRS: usize = 8;

fn is_valid_hex_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

fn remove_other_exts(dir: &StdPath, stem: &str) {
    for ext in IMAGE_EXTS {
        let p = dir.join(format!("{stem}.{ext}"));
        let _ = std::fs::remove_file(p);
    }
}

fn write_atomic_bytes(target: &StdPath, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = target.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, target).map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn get_admin_settings_handler(State(state): State<Arc<AppState>>) -> Response {
    let media_dirs: Vec<String> = state
        .canonical_media_dirs
        .read()
        .await
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    let primary = media_dirs.first().cloned().unwrap_or_default();
    let settings = state.settings.read().await.clone();
    let pin_enabled = state.auth.read().await.is_some();
    let persistent = state.persistent.read().await;
    Json(serde_json::json!({
        "media_dir": primary,
        "media_dirs": media_dirs,
        "pin_enabled": pin_enabled,
        "profiles": persistent.profiles,
        "blocked_tags": persistent.blocked_tags,
        "settings": {
            "branding": settings.branding,
            "overrides": settings.overrides
        }
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct BrowseQuery {
    #[serde(default)]
    pub path: String,
}

#[derive(Debug, Serialize)]
pub struct BrowseEntry {
    pub name: String,
    pub path: String,
}

pub async fn browse_dirs_handler(Query(query): Query<BrowseQuery>) -> Response {
    let requested = query.path.trim().to_string();
    let result = tokio::task::spawn_blocking(move || list_directories(&requested)).await;
    match result {
        Ok(Ok(val)) => Json(val).into_response(),
        Ok(Err(msg)) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        )
            .into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Browse failed").into_response(),
    }
}

fn list_directories(requested: &str) -> Result<serde_json::Value, String> {
    if requested.is_empty() {
        let mut entries: Vec<BrowseEntry> = Vec::new();
        #[cfg(target_os = "windows")]
        {
            if let Ok(profile) = std::env::var("USERPROFILE") {
                let p = PathBuf::from(&profile);
                for (label, sub) in [
                    ("Masaüstü", "Desktop"),
                    ("Videolar", "Videos"),
                    ("İndirilenler", "Downloads"),
                    ("Kullanıcı Klasörü", ""),
                ] {
                    let cand = if sub.is_empty() {
                        p.clone()
                    } else {
                        p.join(sub)
                    };
                    if cand.is_dir() {
                        entries.push(BrowseEntry {
                            name: label.to_string(),
                            path: cand.to_string_lossy().to_string(),
                        });
                    }
                }
            }
            for letter in b'A'..=b'Z' {
                let drive = format!("{}:\\", letter as char);
                if StdPath::new(&drive).is_dir() {
                    entries.push(BrowseEntry {
                        name: format!("Sürücü ({}:)", letter as char),
                        path: drive,
                    });
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            if let Ok(home) = std::env::var("HOME") {
                let hp = PathBuf::from(&home);
                for (label, cand) in [
                    ("Ana Klasör", hp.clone()),
                    ("Videolar", hp.join("Videos")),
                    ("Masaüstü", hp.join("Desktop")),
                    ("İndirilenler", hp.join("Downloads")),
                ] {
                    if cand.is_dir() {
                        entries.push(BrowseEntry {
                            name: label.to_string(),
                            path: cand.to_string_lossy().to_string(),
                        });
                    }
                }
            }
            for root in ["/Volumes", "/media", "/mnt", "/"] {
                if StdPath::new(root).is_dir() {
                    entries.push(BrowseEntry {
                        name: root.to_string(),
                        path: root.to_string(),
                    });
                }
            }
        }
        return Ok(serde_json::json!({
            "current": "",
            "parent": serde_json::Value::Null,
            "entries": entries
        }));
    }

    let path = PathBuf::from(requested);
    if !path.is_dir() {
        return Err("Secilen klasor bulunamadi".to_string());
    }
    let parent = path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut entries: Vec<BrowseEntry> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&path) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let p = entry.path();
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                entries.push(BrowseEntry {
                    name,
                    path: p.to_string_lossy().to_string(),
                });
            }
        }
    }
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    Ok(serde_json::json!({
        "current": path.to_string_lossy().to_string(),
        "parent": parent,
        "entries": entries
    }))
}

#[derive(Debug, Deserialize)]
pub struct SetMediaDirReq {
    pub path: String,
}

pub async fn set_media_dir_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SetMediaDirReq>,
) -> Response {
    update_media_dirs_inner(state, "set", &req.path).await
}

#[derive(Debug, Deserialize)]
pub struct MediaDirsReq {
    pub action: String,
    pub path: String,
}

pub async fn media_dirs_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<MediaDirsReq>,
) -> Response {
    update_media_dirs_inner(state, req.action.trim(), &req.path).await
}

async fn update_media_dirs_inner(
    state: Arc<AppState>,
    action: &str,
    raw_path: &str,
) -> Response {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Klasor yolu bos olamaz" })),
        )
            .into_response();
    }

    if action == "remove" {
        let mut dirs = state.canonical_media_dirs.write().await;
        if dirs.len() <= 1 {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "En az bir medya klasoru kalmalidir" })),
            )
                .into_response();
        }
        let target = PathBuf::from(trimmed);
        let target_canon = std::fs::canonicalize(&target).unwrap_or(target);
        dirs.retain(|d| d != &target_canon && d.to_string_lossy() != trimmed);
        let saved_dirs = dirs.clone();
        drop(dirs);

        let mut settings = state.settings.write().await;
        settings.media_dirs = saved_dirs.clone();
        settings.media_dir = saved_dirs.first().cloned();
        if let Err(e) = settings.save(&state.config.data_dir) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response();
        }
        drop(settings);

        let (count, rejected) = rescan_now(&state).await;
        let out_dirs: Vec<String> = saved_dirs
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        return Json(serde_json::json!({
            "ok": true,
            "media_dir": out_dirs.first().cloned().unwrap_or_default(),
            "media_dirs": out_dirs,
            "media_count": count,
            "rejected_count": rejected
        }))
        .into_response();
    }

    // Do NOT silently create missing typo directories!
    let target = PathBuf::from(trimmed);
    if !target.exists() || !target.is_dir() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Klasor bulunamadi (lutfen gecerli bir klasor secin)" })),
        )
            .into_response();
    }
    let Ok(canon) = std::fs::canonicalize(&target) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Klasor yolu dogrulanamadi" })),
        )
            .into_response();
    };

    let saved_dirs = {
        let mut dirs = state.canonical_media_dirs.write().await;
        match action {
            "add" => {
                if !dirs.contains(&canon) {
                    if dirs.len() >= MAX_MEDIA_DIRS {
                        return (
                            StatusCode::BAD_REQUEST,
                            Json(serde_json::json!({ "error": "En fazla 8 medya klasoru eklenebilir" })),
                        )
                            .into_response();
                    }
                    dirs.push(canon.clone());
                }
            }
            _ => {
                *dirs = vec![canon.clone()];
            }
        }
        dirs.clone()
    };

    {
        let mut settings = state.settings.write().await;
        settings.media_dirs = saved_dirs.clone();
        settings.media_dir = saved_dirs.first().cloned();
        if let Err(e) = settings.save(&state.config.data_dir) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response();
        }
    }

    let (count, rejected) = rescan_now(&state).await;
    let out_dirs: Vec<String> = saved_dirs
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    Json(serde_json::json!({
        "ok": true,
        "media_dir": out_dirs.first().cloned().unwrap_or_default(),
        "media_dirs": out_dirs,
        "media_count": count,
        "rejected_count": rejected
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct BrandingUpdateReq {
    pub app_name: Option<String>,
    pub tagline: Option<String>,
    pub accent_color: Option<String>,
    pub bg_color: Option<String>,
    pub splash_enabled: Option<bool>,
    pub splash_duration_ms: Option<u32>,
    pub splash_animation: Option<String>,
}

pub async fn update_branding_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<BrandingUpdateReq>,
) -> Response {
    let mut settings = state.settings.write().await;
    let updated = match sanitize_branding_update(
        &settings.branding,
        req.app_name,
        req.tagline,
        req.accent_color,
        req.bg_color,
        req.splash_enabled,
        req.splash_duration_ms,
        req.splash_animation,
    ) {
        Ok(b) => b,
        Err(msg) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": msg })),
            )
                .into_response();
        }
    };
    settings.branding = updated.clone();
    if let Err(e) = settings.save(&state.config.data_dir) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response();
    }
    drop(settings);
    if let Some(cb) = state.on_title_change.read().await.clone() {
        cb(updated.app_name.clone());
    }
    Json(serde_json::json!({ "ok": true, "branding": updated })).into_response()
}

pub async fn upload_branding_image_handler(
    State(state): State<Arc<AppState>>,
    Path(kind): Path<String>,
    body: Bytes,
) -> Response {
    if kind != "splash" && kind != "logo" {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Gecersiz gorsel turu" })),
        )
            .into_response();
    }
    let Ok((ext, _mime)) = detect_image_magic(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Yalnizca gecerli JPG, PNG veya WebP gorsel yuklenebilir" })),
        )
            .into_response();
    };

    let dir = state.config.data_dir.join("branding");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response();
    }
    remove_other_exts(&dir, &kind);
    let target = dir.join(format!("{kind}.{ext}"));
    if let Err(e) = write_atomic_bytes(&target, &body) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response();
    }

    let mut settings = state.settings.write().await;
    if kind == "splash" {
        settings.branding.has_splash_image = true;
        settings.branding.splash_image_ext = Some(ext.to_string());
    } else {
        settings.branding.has_logo_image = true;
        settings.branding.logo_image_ext = Some(ext.to_string());
    }
    if let Err(e) = settings.save(&state.config.data_dir) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response();
    }
    Json(serde_json::json!({ "ok": true, "branding": settings.branding })).into_response()
}

pub async fn delete_branding_image_handler(
    State(state): State<Arc<AppState>>,
    Path(kind): Path<String>,
) -> Response {
    if kind != "splash" && kind != "logo" {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Gecersiz gorsel turu" })),
        )
            .into_response();
    }
    let dir = state.config.data_dir.join("branding");
    remove_other_exts(&dir, &kind);

    let mut settings = state.settings.write().await;
    if kind == "splash" {
        settings.branding.has_splash_image = false;
        settings.branding.splash_image_ext = None;
    } else {
        settings.branding.has_logo_image = false;
        settings.branding.logo_image_ext = None;
    }
    if let Err(e) = settings.save(&state.config.data_dir) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response();
    }
    Json(serde_json::json!({ "ok": true, "branding": settings.branding })).into_response()
}

#[derive(Debug, Deserialize)]
pub struct MediaMetadataReq {
    pub title: Option<String>,
    pub year: Option<u16>,
    pub category: Option<Category>,
    pub series_name: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub description: Option<String>,
}

pub async fn update_media_metadata_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<MediaMetadataReq>,
) -> Response {
    if !is_valid_hex_id(&id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Gecersiz medya kimligi" })),
        )
            .into_response();
    }
    if let Some(y) = req.year {
        if !(1900..=2100).contains(&y) {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Yil 1900-2100 araliginda olmalidir" })),
            )
                .into_response();
        }
    }

    {
        let mut settings = state.settings.write().await;
        let existing = settings.overrides.entry(id.clone()).or_default();
        existing.title = req
            .title
            .map(|t| t.trim().chars().take(120).collect::<String>())
            .filter(|t| !t.is_empty());
        existing.year = req.year;
        existing.category = req.category;
        existing.series_name = req
            .series_name
            .map(|t| t.trim().chars().take(120).collect::<String>())
            .filter(|t| !t.is_empty());
        existing.season = req.season;
        existing.episode = req.episode;
        existing.tags = sanitize_tags(&req.tags);
        existing.description = req
            .description
            .map(|d| d.trim().chars().take(1000).collect::<String>())
            .filter(|d| !d.is_empty());

        if let Err(e) = settings.save(&state.config.data_dir) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response();
        }
    }

    let (count, _) = rescan_now(&state).await;
    Json(serde_json::json!({ "ok": true, "media_count": count })).into_response()
}

pub async fn upload_media_poster_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    if !is_valid_hex_id(&id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Gecersiz medya kimligi" })),
        )
            .into_response();
    }
    let Ok((ext, _mime)) = detect_image_magic(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Yalnizca gecerli JPG, PNG veya WebP gorsel yuklenebilir" })),
        )
            .into_response();
    };

    let dir = state.config.data_dir.join("posters");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response();
    }
    remove_other_exts(&dir, &id);
    let target = dir.join(format!("{id}.{ext}"));
    if let Err(e) = write_atomic_bytes(&target, &body) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response();
    }

    {
        let mut settings = state.settings.write().await;
        let entry: &mut MediaOverride = settings.overrides.entry(id).or_default();
        entry.custom_poster_ext = Some(ext.to_string());
        if let Err(e) = settings.save(&state.config.data_dir) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response();
        }
    }

    let _ = rescan_now(&state).await;
    Json(serde_json::json!({ "ok": true, "ext": ext })).into_response()
}

pub async fn delete_media_poster_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Response {
    if !is_valid_hex_id(&id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Gecersiz medya kimligi" })),
        )
            .into_response();
    }
    let dir = state.config.data_dir.join("posters");
    remove_other_exts(&dir, &id);

    {
        let mut settings = state.settings.write().await;
        if let Some(entry) = settings.overrides.get_mut(&id) {
            entry.custom_poster_ext = None;
        }
        if let Err(e) = settings.save(&state.config.data_dir) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response();
        }
    }

    let _ = rescan_now(&state).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

fn check_windows_firewall_isolated() -> Option<bool> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Stdio;
        let ok = std::process::Command::new("netsh")
            .args([
                "advfirewall",
                "firewall",
                "show",
                "rule",
                "name=MovieServer-Block-Outbound-LAN-192",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        Some(ok)
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

pub async fn security_status_handler(State(state): State<Arc<AppState>>) -> Response {
    let port = state.config.port;
    let lan_url = state.lan_url.read().await.clone();
    let (suspicious_count, rejected_count, suspicious_files) = {
        let lib = state.library.read().await;
        (
            lib.suspicious_count,
            lib.rejected_count,
            lib.suspicious_files.clone(),
        )
    };
    let firewall_isolated = tokio::task::spawn_blocking(check_windows_firewall_isolated)
        .await
        .ok()
        .flatten();
    let firewall_rules = firewall_rules_text(port);

    Json(serde_json::json!({
        "port": port,
        "lan_url": lan_url,
        "suspicious_count": suspicious_count,
        "rejected_count": rejected_count,
        "suspicious_files": suspicious_files,
        "firewall_isolated": firewall_isolated,
        "firewall_rules": firewall_rules
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct UpdatePinReq {
    pub pin: Option<String>,
}

pub async fn update_pin_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdatePinReq>,
) -> Response {
    let pin_clean = req.pin.unwrap_or_default().trim().to_string();
    if pin_clean.is_empty() {
        {
            let mut settings = state.settings.write().await;
            settings.pin_auth = None;
            if let Err(e) = settings.save(&state.config.data_dir) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response();
            }
        }
        *state.auth.write().await = None;
        return Json(serde_json::json!({ "ok": true, "pin_enabled": false })).into_response();
    }

    if pin_clean.len() < 4 || pin_clean.len() > 32 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "PIN 4-32 karakter olmalidir" })),
        )
            .into_response();
    }

    let salted = hash_pin_with_salt(&pin_clean);
    {
        let mut settings = state.settings.write().await;
        settings.pin_auth = Some(salted.clone());
        if let Err(e) = settings.save(&state.config.data_dir) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response();
        }
    }
    *state.auth.write().await = Some(Arc::new(SessionAuth::from_salted(salted)));
    Json(serde_json::json!({ "ok": true, "pin_enabled": true })).into_response()
}

#[derive(Debug, Deserialize)]
pub struct ProfileRulesReq {
    pub profile: String,
    #[serde(default)]
    pub blocked_tags: Vec<String>,
}

pub async fn update_profile_rules_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ProfileRulesReq>,
) -> Response {
    let mut persistent = state.persistent.write().await;
    match persistent.set_blocked_tags(&req.profile, req.blocked_tags) {
        Ok(clean) => {
            if let Err(e) = persistent.save(&state.config.data_dir) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response();
            }
            Json(serde_json::json!({
                "ok": true,
                "profile": req.profile,
                "blocked_tags": clean,
                "all_blocked_tags": persistent.blocked_tags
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

pub async fn delete_profile_handler(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Response {
    let mut persistent = state.persistent.write().await;
    match persistent.remove_profile(&name) {
        Ok(()) => {
            if let Err(e) = persistent.save(&state.config.data_dir) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response();
            }
            Json(serde_json::json!({
                "ok": true,
                "profiles": persistent.profiles,
                "blocked_tags": persistent.blocked_tags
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
