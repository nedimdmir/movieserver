use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::library::Category;
use crate::security::SaltedPinHash;

const SETTINGS_FILE: &str = "settings.json";
const MAX_TAGS: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrandingConfig {
    pub app_name: String,
    pub tagline: String,
    pub accent_color: String,
    pub bg_color: String,
    pub splash_enabled: bool,
    pub splash_duration_ms: u32,
    pub splash_animation: String,
    pub has_splash_image: bool,
    pub splash_image_ext: Option<String>,
    pub has_logo_image: bool,
    pub logo_image_ext: Option<String>,
}

impl Default for BrandingConfig {
    fn default() -> Self {
        Self {
            app_name: "MOVIESERVER".to_string(),
            tagline: "Ev Sinema Sunucusu".to_string(),
            accent_color: "#e50914".to_string(),
            bg_color: "#0b0c10".to_string(),
            splash_enabled: true,
            splash_duration_ms: 2000,
            splash_animation: "cinema".to_string(),
            has_splash_image: false,
            splash_image_ext: None,
            has_logo_image: false,
            logo_image_ext: None,
        }
    }
}

pub fn validate_splash_animation(raw: &str) -> Result<String, &'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cinema" | "zoom" | "pulse" | "slide" | "none" => {
            Ok(raw.trim().to_ascii_lowercase())
        }
        _ => Err("Gecersiz splash animasyon secimi"),
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaOverride {
    pub title: Option<String>,
    pub year: Option<u16>,
    pub category: Option<Category>,
    pub series_name: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub custom_poster_ext: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub media_dir: Option<PathBuf>,
    pub media_dirs: Vec<PathBuf>,
    pub pin_auth: Option<SaltedPinHash>,
    pub branding: BrandingConfig,
    pub overrides: HashMap<String, MediaOverride>,
}

impl AppSettings {
    /// Returns all configured media folders (migrating legacy single `media_dir` cleanly).
    pub fn effective_media_dirs(&self, fallback: &Path) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = Vec::new();
        for p in &self.media_dirs {
            if !out.contains(p) {
                out.push(p.clone());
            }
        }
        if let Some(single) = &self.media_dir {
            if !out.contains(single) {
                out.push(single.clone());
            }
        }
        if out.is_empty() {
            out.push(fallback.to_path_buf());
        }
        out
    }
}

/// Validates a strict `#RRGGBB` CSS hex color and returns it lowercased.
pub fn validate_hex_color(raw: &str) -> Result<String, &'static str> {
    let s = raw.trim();
    if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Renk kodu #RRGGBB biciminde olmalidir");
    }
    Ok(s.to_ascii_lowercase())
}

/// Slightly lightens a validated `#RRGGBB` color for hover states.
pub fn compute_hover_color(hex: &str) -> String {
    let Ok(valid) = validate_hex_color(hex) else {
        return "#f6121d".to_string();
    };
    let r = u8::from_str_radix(&valid[1..3], 16).unwrap_or(229);
    let g = u8::from_str_radix(&valid[3..5], 16).unwrap_or(9);
    let b = u8::from_str_radix(&valid[5..7], 16).unwrap_or(20);
    let lr = r.saturating_add(24);
    let lg = g.saturating_add(24);
    let lb = b.saturating_add(24);
    format!("#{lr:02x}{lg:02x}{lb:02x}")
}

/// Builds a safe, injection-proof dynamic CSS theme stylesheet from `BrandingConfig`.
pub fn branding_theme_css(branding: &BrandingConfig) -> String {
    let accent =
        validate_hex_color(&branding.accent_color).unwrap_or_else(|_| "#e50914".to_string());
    let hover = compute_hover_color(&accent);
    let bg = validate_hex_color(&branding.bg_color).unwrap_or_else(|_| "#0b0c10".to_string());
    format!(":root {{\n  --accent: {accent};\n  --accent-hover: {hover};\n  --bg: {bg};\n}}\n")
}

pub fn sanitize_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in tags {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let clean: String = trimmed.chars().take(30).collect();
        if !out.iter().any(|t| t.eq_ignore_ascii_case(&clean)) {
            out.push(clean);
        }
        if out.len() >= MAX_TAGS {
            break;
        }
    }
    out
}

pub fn sanitize_branding_update(
    current: &BrandingConfig,
    app_name: Option<String>,
    tagline: Option<String>,
    accent_color: Option<String>,
    bg_color: Option<String>,
    splash_enabled: Option<bool>,
    splash_duration_ms: Option<u32>,
    splash_animation: Option<String>,
) -> Result<BrandingConfig, &'static str> {
    let mut next = current.clone();
    if let Some(name) = app_name {
        let t = name.trim();
        if t.is_empty() || t.chars().count() > 40 {
            return Err("Uygulama adi 1-40 karakter olmalidir");
        }
        next.app_name = t.to_string();
    }
    if let Some(tag) = tagline {
        let t = tag.trim();
        if t.chars().count() > 100 {
            return Err("Alt baslik en fazla 100 karakter olabilir");
        }
        next.tagline = t.to_string();
    }
    if let Some(acc) = accent_color {
        next.accent_color = validate_hex_color(&acc)?;
    }
    if let Some(bg) = bg_color {
        next.bg_color = validate_hex_color(&bg)?;
    }
    if let Some(enabled) = splash_enabled {
        next.splash_enabled = enabled;
    }
    if let Some(ms) = splash_duration_ms {
        next.splash_duration_ms = ms.clamp(500, 8000);
    }
    if let Some(anim) = splash_animation {
        next.splash_animation = validate_splash_animation(&anim)?;
    }
    Ok(next)
}

impl AppSettings {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join(SETTINGS_FILE);
        let Ok(bytes) = std::fs::read(&path) else {
            return Self::default();
        };
        let mut loaded: Self = serde_json::from_slice(&bytes).unwrap_or_default();
        // Re-validate stored colors on load as defense-in-depth.
        if validate_hex_color(&loaded.branding.accent_color).is_err() {
            loaded.branding.accent_color = "#e50914".to_string();
        }
        if validate_hex_color(&loaded.branding.bg_color).is_err() {
            loaded.branding.bg_color = "#0b0c10".to_string();
        }
        loaded.branding.splash_duration_ms = loaded.branding.splash_duration_ms.clamp(500, 8000);
        if validate_splash_animation(&loaded.branding.splash_animation).is_err() {
            loaded.branding.splash_animation = "cinema".to_string();
        }
        loaded
    }

    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
        let target = data_dir.join(SETTINGS_FILE);
        let tmp = data_dir.join("settings.json.tmp");
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
        Ok(())
    }
}
