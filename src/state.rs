use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_PROFILES: usize = 10;
const MAX_PROGRESS_ENTRIES: usize = 2000;
const STATE_FILE: &str = "state.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchProgress {
    pub position: f64,
    pub duration: f64,
    pub updated_at: u64,
    pub watched: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPersistentState {
    pub profiles: Vec<String>,
    pub progress: HashMap<String, WatchProgress>,
    pub blocked_tags: HashMap<String, Vec<String>>,
}

impl Default for AppPersistentState {
    fn default() -> Self {
        Self {
            profiles: vec!["Ev".to_string()],
            progress: HashMap::new(),
            blocked_tags: HashMap::new(),
        }
    }
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn validate_profile_name(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 || len > 24 {
        return Err("Profil adi 1-24 karakter olmalidir");
    }
    if !trimmed
        .chars()
        .all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_')
    {
        return Err("Profil adi yalnizca harf, rakam, bosluk, - veya _ icerebilir");
    }
    Ok(trimmed.to_string())
}

pub fn progress_key(profile: &str, media_id: &str) -> String {
    format!("{profile}::{media_id}")
}

impl AppPersistentState {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join(STATE_FILE);
        let Ok(bytes) = std::fs::read(&path) else {
            return Self::default();
        };
        let mut loaded: Self = serde_json::from_slice(&bytes).unwrap_or_default();
        if loaded.profiles.is_empty() {
            loaded.profiles.push("Ev".to_string());
        }
        loaded
    }

    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
        let target = data_dir.join(STATE_FILE);
        let tmp = data_dir.join("state.json.tmp");
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn add_profile(&mut self, raw_name: &str) -> Result<String, &'static str> {
        let name = validate_profile_name(raw_name)?;
        if self.profiles.iter().any(|p| p.eq_ignore_ascii_case(&name)) {
            return Err("Bu profil zaten mevcut");
        }
        if self.profiles.len() >= MAX_PROFILES {
            return Err("Maksimum profil sayisina ulasildi (10)");
        }
        self.profiles.push(name.clone());
        Ok(name)
    }

    pub fn remove_profile(&mut self, raw_name: &str) -> Result<(), &'static str> {
        if self.profiles.len() <= 1 {
            return Err("Son profil silinemez");
        }
        let Some(pos) = self.profiles.iter().position(|p| p == raw_name) else {
            return Err("Profil bulunamadi");
        };
        self.profiles.remove(pos);
        self.blocked_tags.remove(raw_name);
        let prefix = format!("{raw_name}::");
        self.progress.retain(|k, _| !k.starts_with(&prefix));
        Ok(())
    }

    pub fn set_blocked_tags(
        &mut self,
        profile: &str,
        tags: Vec<String>,
    ) -> Result<Vec<String>, &'static str> {
        if !self.profiles.iter().any(|p| p == profile) {
            return Err("Gecersiz profil");
        }
        let clean = crate::settings::sanitize_tags(&tags);
        if clean.is_empty() {
            self.blocked_tags.remove(profile);
        } else {
            self.blocked_tags.insert(profile.to_string(), clean.clone());
        }
        Ok(clean)
    }

    pub fn update_progress(
        &mut self,
        profile: &str,
        media_id: &str,
        position: f64,
        duration: f64,
    ) -> Result<WatchProgress, &'static str> {
        if !self.profiles.iter().any(|p| p == profile) {
            return Err("Gecersiz profil");
        }
        if media_id.is_empty()
            || media_id.len() > 64
            || !media_id.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Err("Gecersiz medya kimligi");
        }
        if !position.is_finite() || position < 0.0 || !duration.is_finite() || duration < 0.0 {
            return Err("Gecersiz zaman degeri");
        }
        let clamped_pos = if duration > 0.0 {
            position.min(duration)
        } else {
            position
        };
        let watched = duration > 0.0 && (clamped_pos / duration) >= 0.92;
        let entry = WatchProgress {
            position: clamped_pos,
            duration,
            updated_at: now_unix_secs(),
            watched,
        };
        self.progress
            .insert(progress_key(profile, media_id), entry.clone());
        if self.progress.len() > MAX_PROGRESS_ENTRIES {
            let mut keys: Vec<(String, u64)> = self
                .progress
                .iter()
                .map(|(k, v)| (k.clone(), v.updated_at))
                .collect();
            keys.sort_by_key(|(_, ts)| *ts);
            let remove_count = self.progress.len() - MAX_PROGRESS_ENTRIES;
            for (k, _) in keys.into_iter().take(remove_count) {
                self.progress.remove(&k);
            }
        }
        Ok(entry)
    }
}
