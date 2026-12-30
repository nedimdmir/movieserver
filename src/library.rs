use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::security::{
    canonical_within, find_verified_image, hex_encode, verify_magic_bytes, verify_subtitle_file,
};
use crate::settings::AppSettings;
use crate::state::now_unix_secs;

const MAX_SCAN_DEPTH: usize = 10;
const MAX_SUSPICIOUS_LOG: usize = 50;
const VIDEO_EXTS: &[&str] = &["mp4", "m4v", "webm", "mkv", "avi", "mov", "ts", "m2ts"];
const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp"];
const SUB_EXTS: &[&str] = &["srt", "vtt"];
const DANGEROUS_EXTS: &[&str] = &[
    "exe", "dll", "bat", "cmd", "ps1", "vbs", "vbe", "js", "jse", "scr", "com", "pif", "msi",
    "lnk", "inf", "hta", "sh", "reg", "app", "dmg", "pkg", "apk",
];

#[derive(Debug, Clone, Serialize)]
pub struct SuspiciousFile {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Movie,
    Series,
    Video,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubtitleTrack {
    pub index: usize,
    pub label: String,
    pub lang: String,
    #[serde(skip_serializing)]
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct MediaItem {
    pub id: String,
    pub title: String,
    pub year: Option<u16>,
    pub category: Category,
    pub series_name: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub extension: String,
    pub mime: String,
    pub browser_native: bool,
    pub size_bytes: u64,
    pub modified_ts: u64,
    pub has_poster: bool,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub subtitles: Vec<SubtitleTrack>,
    #[serde(skip_serializing)]
    pub path: PathBuf,
    #[serde(skip_serializing)]
    pub poster_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SeasonGroup {
    pub season: u32,
    pub episodes: Vec<MediaItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SeriesGroup {
    pub id: String,
    pub name: String,
    pub poster_item_id: String,
    pub episode_count: usize,
    pub seasons: Vec<SeasonGroup>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Library {
    #[serde(skip_serializing)]
    pub items: HashMap<String, MediaItem>,
    pub movies: Vec<MediaItem>,
    pub series: Vec<SeriesGroup>,
    pub videos: Vec<MediaItem>,
    pub recent: Vec<MediaItem>,
    pub tags: Vec<String>,
    pub scanned_at: u64,
    pub rejected_count: usize,
    pub suspicious_count: usize,
    #[serde(skip_serializing)]
    pub suspicious_files: Vec<SuspiciousFile>,
}

fn record_suspicious(lib: &mut Library, name: String, reason: &str) {
    lib.suspicious_count += 1;
    if lib.suspicious_files.len() < MAX_SUSPICIOUS_LOG {
        lib.suspicious_files.push(SuspiciousFile {
            name,
            reason: reason.to_string(),
        });
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedName {
    pub title: String,
    pub year: Option<u16>,
    pub category: Category,
    pub series_name: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
}

pub fn stable_id(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex_encode(&hasher.finalize()[..8])
}

pub fn is_browser_native(ext: &str) -> bool {
    matches!(ext, "mp4" | "m4v" | "webm")
}

fn has_custom_poster(data_dir: &Path, id: &str) -> bool {
    find_verified_image(&data_dir.join("posters"), id).is_some()
}

/// Computes a lightweight fingerprint (entry counts & folder mtimes up to depth 2)
/// so the background watcher detects added/removed files or USB drives quickly.
pub fn compute_dirs_fingerprint(roots: &[PathBuf]) -> u64 {
    let mut h = DefaultHasher::new();
    for root in roots {
        root.hash(&mut h);
        fingerprint_walk(root, 0, &mut h);
    }
    h.finish()
}

fn fingerprint_walk(dir: &Path, depth: usize, h: &mut DefaultHasher) {
    if depth > 2 {
        return;
    }
    let Ok(meta) = std::fs::metadata(dir) else {
        0u8.hash(h);
        return;
    };
    1u8.hash(h);
    if let Ok(mtime) = meta.modified() {
        if let Ok(dur) = mtime.duration_since(UNIX_EPOCH) {
            dur.as_secs().hash(h);
        }
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut count = 0usize;
    let mut names: Vec<String> = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        count += 1;
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            fingerprint_walk(&entry.path(), depth + 1, h);
        } else if names.len() < 128 {
            names.push(name);
        }
    }
    names.sort();
    count.hash(h);
    names.hash(h);
}

/// Scans one or more `canonical_roots` recursively, validating every media file, poster, and subtitle.
pub fn scan_library(canonical_roots: &[PathBuf], settings: &AppSettings, data_dir: &Path) -> Library {
    let mut lib = Library {
        scanned_at: now_unix_secs(),
        ..Default::default()
    };
    let mut all_tags: BTreeSet<String> = BTreeSet::new();
    let mut series_map: BTreeMap<String, BTreeMap<u32, Vec<MediaItem>>> = BTreeMap::new();

    for (root_idx, canonical_root) in canonical_roots.iter().enumerate() {
        if !canonical_root.is_dir() {
            continue;
        }
        let root_hash = stable_id(&canonical_root.to_string_lossy());
        let mut files: Vec<PathBuf> = Vec::new();
        collect_files(canonical_root, canonical_root, 0, &mut files, &mut lib);

        // Group auxiliary files by directory for fast sidecar lookups.
        let mut dir_images: HashMap<PathBuf, Vec<(String, PathBuf)>> = HashMap::new();
        let mut dir_subs: HashMap<PathBuf, Vec<(String, String, PathBuf)>> = HashMap::new();

        for path in &files {
            let Some(ext) = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
            else {
                continue;
            };
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Some(parent) = path.parent() else {
                continue;
            };

            let rel_display = path
                .strip_prefix(canonical_root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");

            if DANGEROUS_EXTS.contains(&ext.as_str()) {
                // Flagged purely by filename; never opened or executed.
                record_suspicious(&mut lib, rel_display, "Tehlikeli çalıştırılabilir/betik dosyası");
                continue;
            }

            if IMAGE_EXTS.contains(&ext.as_str()) {
                if verify_magic_bytes(path, &ext).is_ok() {
                    dir_images
                        .entry(parent.to_path_buf())
                        .or_default()
                        .push((stem.to_ascii_lowercase(), path.clone()));
                } else {
                    record_suspicious(&mut lib, rel_display, "Sahte veya bozuk görsel imzası");
                }
            } else if SUB_EXTS.contains(&ext.as_str()) {
                if verify_subtitle_file(path).is_ok() {
                    dir_subs.entry(parent.to_path_buf()).or_default().push((
                        stem.to_ascii_lowercase(),
                        ext,
                        path.clone(),
                    ));
                } else {
                    record_suspicious(&mut lib, rel_display, "Güvensiz veya ikili altyazı dosyası");
                }
            }
        }

        for path in files {
            let Some(ext) = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
            else {
                continue;
            };
            if !VIDEO_EXTS.contains(&ext.as_str()) {
                continue;
            }

            let raw_rel = path
                .strip_prefix(canonical_root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");

            let Some(safe_path) = canonical_within(canonical_root, &path) else {
                lib.rejected_count += 1;
                record_suspicious(&mut lib, raw_rel, "Klasör dışı symlink engellendi");
                continue;
            };

            let Ok(mime) = verify_magic_bytes(&safe_path, &ext) else {
                lib.rejected_count += 1;
                record_suspicious(&mut lib, raw_rel, "Sahte/bozuk medya imzası (engellendi)");
                continue;
            };

            let Ok(meta) = std::fs::metadata(&safe_path) else {
                continue;
            };
            let modified_ts = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);

            let rel = safe_path
                .strip_prefix(canonical_root)
                .unwrap_or(&safe_path);
            let rel_norm = rel.to_string_lossy().replace('\\', "/");
            let mut id = stable_id(&rel_norm);
            if root_idx > 0 && lib.items.contains_key(&id) {
                id = stable_id(&format!("{root_hash}:{rel_norm}"));
            }

            let stem = safe_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Video")
                .to_string();

            let parent_folders: Vec<String> = rel
                .parent()
                .map(|p| {
                    p.components()
                        .filter_map(|c| c.as_os_str().to_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();

            let parsed = parse_media_filename(&stem, &parent_folders);

            let parent_dir = safe_path.parent().map(Path::to_path_buf).unwrap_or_default();
            let stem_lower = stem.to_ascii_lowercase();

            let poster_path = find_poster(&parent_dir, &stem_lower, &dir_images);
            let subtitles = find_subtitles(&parent_dir, &stem_lower, &dir_subs);

            let mut item = MediaItem {
                id: id.clone(),
                title: parsed.title,
                year: parsed.year,
                category: parsed.category,
                series_name: parsed.series_name.clone(),
                season: parsed.season,
                episode: parsed.episode,
                browser_native: is_browser_native(&ext),
                extension: ext,
                mime: mime.to_string(),
                size_bytes: meta.len(),
                modified_ts,
                has_poster: poster_path.is_some() || has_custom_poster(data_dir, &id),
                tags: Vec::new(),
                description: None,
                subtitles,
                path: safe_path,
                poster_path,
            };

            if let Some(ov) = settings.overrides.get(&id) {
                if let Some(t) = &ov.title {
                    if !t.trim().is_empty() {
                        item.title = t.trim().to_string();
                    }
                }
                if ov.year.is_some() {
                    item.year = ov.year;
                }
                if let Some(cat) = ov.category {
                    item.category = cat;
                }
                if ov.series_name.is_some() {
                    item.series_name = ov.series_name.clone();
                }
                if ov.season.is_some() {
                    item.season = ov.season;
                }
                if ov.episode.is_some() {
                    item.episode = ov.episode;
                }
                if !ov.tags.is_empty() {
                    item.tags = ov.tags.clone();
                    for tag in &item.tags {
                        all_tags.insert(tag.clone());
                    }
                }
                if ov.description.is_some() {
                    item.description = ov.description.clone();
                }
            }

            lib.items.insert(id, item.clone());

            match item.category {
                Category::Movie => lib.movies.push(item),
                Category::Video => lib.videos.push(item),
                Category::Series => {
                    let sname = item
                        .series_name
                        .clone()
                        .unwrap_or_else(|| "Dizi".to_string());
                    let season = item.season.unwrap_or(1);
                    series_map
                        .entry(sname)
                        .or_default()
                        .entry(season)
                        .or_default()
                        .push(item);
                }
            }
        }
    }

    lib.movies
        .sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    lib.videos
        .sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));

    for (name, seasons_map) in series_map {
        let mut seasons = Vec::new();
        let mut episode_count = 0usize;
        let mut poster_item_id = String::new();

        for (season_num, mut episodes) in seasons_map {
            episodes.sort_by_key(|e| (e.episode.unwrap_or(0), e.title.clone()));
            for ep in &episodes {
                if poster_item_id.is_empty() {
                    poster_item_id = ep.id.clone();
                } else if ep.has_poster {
                    // Prefer an episode that actually carries a poster for the series cover.
                    let current_has = lib
                        .items
                        .get(&poster_item_id)
                        .map(|i| i.has_poster)
                        .unwrap_or(false);
                    if !current_has {
                        poster_item_id = ep.id.clone();
                    }
                }
            }
            episode_count += episodes.len();
            seasons.push(SeasonGroup {
                season: season_num,
                episodes,
            });
        }

        lib.series.push(SeriesGroup {
            id: stable_id(&format!("series::{name}")),
            name,
            poster_item_id,
            episode_count,
            seasons,
        });
    }

    let mut recent: Vec<MediaItem> = lib.items.values().cloned().collect();
    recent.sort_by(|a, b| b.modified_ts.cmp(&a.modified_ts));
    recent.truncate(20);
    lib.recent = recent;
    lib.tags = all_tags.into_iter().collect();

    lib
}

fn collect_files(
    canonical_root: &Path,
    dir: &Path,
    depth: usize,
    out: &mut Vec<PathBuf>,
    lib: &mut Library,
) {
    if depth > MAX_SCAN_DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            let Some(canon) = canonical_within(canonical_root, &path) else {
                let rel_display = path
                    .strip_prefix(canonical_root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                lib.rejected_count += 1;
                record_suspicious(lib, rel_display, "Klasör dışı symlink engellendi");
                continue;
            };
            if canon.is_dir() {
                collect_files(canonical_root, &canon, depth + 1, out, lib);
            } else if canon.is_file() {
                out.push(canon);
            }
            continue;
        }
        if file_type.is_dir() {
            collect_files(canonical_root, &path, depth + 1, out, lib);
        } else if file_type.is_file() {
            out.push(path);
        }
    }
}

fn find_poster(
    parent_dir: &Path,
    stem_lower: &str,
    dir_images: &HashMap<PathBuf, Vec<(String, PathBuf)>>,
) -> Option<PathBuf> {
    let imgs = dir_images.get(parent_dir)?;
    if let Some((_, p)) = imgs.iter().find(|(s, _)| s == stem_lower) {
        return Some(p.clone());
    }
    for generic in ["poster", "folder", "cover"] {
        if let Some((_, p)) = imgs.iter().find(|(s, _)| s == generic) {
            return Some(p.clone());
        }
    }
    None
}

fn find_subtitles(
    parent_dir: &Path,
    stem_lower: &str,
    dir_subs: &HashMap<PathBuf, Vec<(String, String, PathBuf)>>,
) -> Vec<SubtitleTrack> {
    let Some(subs) = dir_subs.get(parent_dir) else {
        return Vec::new();
    };
    let prefix = format!("{stem_lower}.");
    let mut matches: Vec<(String, String, PathBuf)> = subs
        .iter()
        .filter(|(s, _, _)| s == stem_lower || s.starts_with(&prefix))
        .cloned()
        .collect();
    matches.sort_by(|a, b| a.0.cmp(&b.0));

    matches
        .into_iter()
        .enumerate()
        .map(|(index, (sub_stem, _ext, path))| {
            let lang_tag = sub_stem
                .strip_prefix(&prefix)
                .unwrap_or("")
                .trim()
                .to_string();
            let (lang, label) = friendly_sub_label(&lang_tag, index);
            SubtitleTrack {
                index,
                label,
                lang,
                path,
            }
        })
        .collect()
}

fn friendly_sub_label(tag: &str, idx: usize) -> (String, String) {
    match tag.to_ascii_lowercase().as_str() {
        "" => ("und".to_string(), format!("Altyazi {}", idx + 1)),
        "tr" | "tur" | "turkish" | "turkce" => ("tr".to_string(), "Turkce".to_string()),
        "en" | "eng" | "english" => ("en".to_string(), "English".to_string()),
        "de" | "deu" | "ger" | "german" => ("de".to_string(), "Deutsch".to_string()),
        "fr" | "fra" | "fre" | "french" => ("fr".to_string(), "Francais".to_string()),
        "es" | "spa" | "spanish" => ("es".to_string(), "Espanol".to_string()),
        "it" | "ita" | "italian" => ("it".to_string(), "Italiano".to_string()),
        "ru" | "rus" | "russian" => ("ru".to_string(), "Russian".to_string()),
        "ar" | "ara" | "arabic" => ("ar".to_string(), "Arabic".to_string()),
        other => (
            other.chars().take(8).collect(),
            other.to_uppercase().chars().take(16).collect(),
        ),
    }
}

/// Parses movie, series episode, or personal video names cleanly without heavy regex crates.
pub fn parse_media_filename(stem: &str, parent_folders: &[String]) -> ParsedName {
    let normalized = stem.replace(['.', '_', '(', ')', '[', ']'], " ");
    let tokens: Vec<&str> = normalized.split_whitespace().collect();

    let folder_hint = detect_folder_category(parent_folders);

    // 1) Look for S01E02 or 1x02 pattern in tokens.
    let mut ep_match: Option<(usize, u32, u32)> = None;
    for (i, tok) in tokens.iter().enumerate() {
        if let Some((s, e)) = parse_episode_token(tok) {
            ep_match = Some((i, s, e));
            break;
        }
    }

    if let Some((ep_idx, season, episode)) = ep_match {
        let mut series_tokens: Vec<&str> = tokens[..ep_idx]
            .iter()
            .copied()
            .filter(|t| *t != "-")
            .collect();
        // Strip trailing year from series name if present (e.g. "Dark 2017 S01E01").
        let mut year = None;
        if let Some(last) = series_tokens.last() {
            if let Some(y) = parse_year_token(last) {
                if series_tokens.len() > 1 {
                    year = Some(y);
                    series_tokens.pop();
                }
            }
        }
        let series_name = if series_tokens.is_empty() {
            guess_series_name_from_folders(parent_folders)
        } else {
            series_tokens.join(" ")
        };

        let ep_title_tokens: Vec<&str> = tokens[ep_idx + 1..]
            .iter()
            .copied()
            .take_while(|t| !is_release_tag(t))
            .filter(|t| *t != "-")
            .collect();

        let title = if ep_title_tokens.is_empty() {
            format!("Bölüm {episode}")
        } else {
            ep_title_tokens.join(" ")
        };

        return ParsedName {
            title,
            year,
            category: Category::Series,
            series_name: Some(series_name),
            season: Some(season),
            episode: Some(episode),
        };
    }

    // 2) Otherwise treat as Movie or Video, stripping trailing release tags and extracting year.
    let mut title_tokens = Vec::new();
    let mut year = None;
    for (i, tok) in tokens.iter().enumerate() {
        if *tok == "-" {
            continue;
        }
        if is_release_tag(tok) && i > 0 {
            break;
        }
        if let Some(y) = parse_year_token(tok) {
            if i > 0 {
                year = Some(y);
                break;
            }
        }
        title_tokens.push(*tok);
    }

    let title = if title_tokens.is_empty() {
        stem.trim().to_string()
    } else {
        title_tokens.join(" ")
    };

    let category = folder_hint.unwrap_or(Category::Movie);
    let series_name = if category == Category::Series {
        Some(guess_series_name_from_folders(parent_folders))
    } else {
        None
    };

    ParsedName {
        title,
        year,
        category,
        series_name,
        season: if category == Category::Series {
            Some(1)
        } else {
            None
        },
        episode: None,
    }
}

fn detect_folder_category(parent_folders: &[String]) -> Option<Category> {
    for f in parent_folders {
        match f.to_ascii_lowercase().as_str() {
            "series" | "diziler" | "dizi" | "tv" | "shows" => return Some(Category::Series),
            "videos" | "videolar" | "video" | "clips" | "klip" => return Some(Category::Video),
            "movies" | "filmler" | "film" => return Some(Category::Movie),
            _ => {}
        }
    }
    None
}

fn guess_series_name_from_folders(parent_folders: &[String]) -> String {
    for f in parent_folders.iter().rev() {
        let lower = f.to_ascii_lowercase();
        if lower.starts_with("season")
            || lower.starts_with("sezon")
            || matches!(
                lower.as_str(),
                "series" | "diziler" | "dizi" | "tv" | "shows"
            )
        {
            continue;
        }
        return f.replace(['.', '_'], " ").trim().to_string();
    }
    "Dizi".to_string()
}

fn parse_episode_token(tok: &str) -> Option<(u32, u32)> {
    let lower = tok.to_ascii_lowercase();
    // Pattern: S01E02
    if let Some(rest) = lower.strip_prefix('s') {
        if let Some((s_str, e_str)) = rest.split_once('e') {
            if !s_str.is_empty()
                && s_str.len() <= 2
                && !e_str.is_empty()
                && e_str.len() <= 3
                && s_str.chars().all(|c| c.is_ascii_digit())
                && e_str.chars().all(|c| c.is_ascii_digit())
            {
                let s = s_str.parse::<u32>().ok()?;
                let e = e_str.parse::<u32>().ok()?;
                return Some((s, e));
            }
        }
    }
    // Pattern: 1x02
    if let Some((s_str, e_str)) = lower.split_once('x') {
        if !s_str.is_empty()
            && s_str.len() <= 2
            && !e_str.is_empty()
            && e_str.len() <= 3
            && s_str.chars().all(|c| c.is_ascii_digit())
            && e_str.chars().all(|c| c.is_ascii_digit())
        {
            let s = s_str.parse::<u32>().ok()?;
            let e = e_str.parse::<u32>().ok()?;
            return Some((s, e));
        }
    }
    None
}

fn parse_year_token(tok: &str) -> Option<u16> {
    if tok.len() == 4 && tok.chars().all(|c| c.is_ascii_digit()) {
        let y = tok.parse::<u16>().ok()?;
        if (1920..=2035).contains(&y) {
            return Some(y);
        }
    }
    None
}

fn is_release_tag(tok: &str) -> bool {
    matches!(
        tok.to_ascii_lowercase().as_str(),
        "2160p"
            | "1080p"
            | "720p"
            | "480p"
            | "4k"
            | "uhd"
            | "bluray"
            | "bdrip"
            | "brrip"
            | "web-dl"
            | "webdl"
            | "webrip"
            | "hdtv"
            | "hdrip"
            | "dvdrip"
            | "x264"
            | "x265"
            | "h264"
            | "h265"
            | "hevc"
            | "av1"
            | "aac"
            | "ac3"
            | "eac3"
            | "dts"
            | "truehd"
            | "atmos"
            | "hdr"
            | "hdr10"
            | "dv"
            | "remux"
            | "dual"
            | "multi"
            | "proper"
            | "repack"
            | "extended"
            | "uncut"
            | "yify"
            | "rarbg"
            | "turkce"
            | "dublaj"
            | "altyazi"
    )
}
