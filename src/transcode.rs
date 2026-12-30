use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::io;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, ReadBuf};
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::OwnedSemaphorePermit;
use tokio_util::io::ReaderStream;

use crate::security::{canonical_within_any, is_direct_navigation_download, verify_magic_bytes};
use crate::subtitles::convert_and_sanitize_to_vtt;
use crate::AppState;

const TRANSCODE_CHUNK_SIZE: usize = 256 * 1024;
const MAX_EMBEDDED_SUB_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct StreamTrack {
    pub index: usize,
    pub codec: String,
    pub lang: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MediaProbe {
    pub duration: f64,
    pub audio_tracks: Vec<StreamTrack>,
    pub subtitle_tracks: Vec<StreamTrack>,
}

#[derive(Debug, Deserialize)]
pub struct TranscodeQuery {
    #[serde(default)]
    pub t: f64,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub audio: Option<usize>,
}

/// Checks if `ffmpeg` is installed and callable directly without a shell.
pub fn detect_ffmpeg() -> bool {
    std::process::Command::new("ffmpeg")
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Checks if `ffprobe` is installed and callable directly without a shell.
pub fn detect_ffprobe() -> bool {
    std::process::Command::new("ffprobe")
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Keeps the FFmpeg child process and permits alive for the lifetime of the HTTP stream.
struct OwnedChildStdout {
    stdout: ChildStdout,
    _child: Child,
    _permit: OwnedSemaphorePermit,
    _conn_permit: OwnedSemaphorePermit,
    state: Arc<AppState>,
    pid: Option<u32>,
}

impl Drop for OwnedChildStdout {
    fn drop(&mut self) {
        if let Some(p) = self.pid {
            self.state.unregister_child_pid(p);
        }
    }
}

impl AsyncRead for OwnedChildStdout {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stdout).poll_read(cx, buf)
    }
}

pub async fn probe_media_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Response {
    if !state.ffprobe_available {
        return Json(MediaProbe {
            duration: 0.0,
            audio_tracks: Vec::new(),
            subtitle_tracks: Vec::new(),
        })
        .into_response();
    }

    if let Some(cached) = state.probe_cache.read().await.get(&id).cloned() {
        return Json(cached).into_response();
    }

    let item = {
        let lib = state.library.read().await;
        lib.items.get(&id).cloned()
    };
    let Some(item) = item else {
        return (StatusCode::NOT_FOUND, "Media not found").into_response();
    };
    let canon_roots = state.canonical_media_dirs.read().await.clone();
    let Some(safe_path) = canonical_within_any(&canon_roots, &item.path) else {
        return (StatusCode::FORBIDDEN, "Invalid media path").into_response();
    };
    if verify_magic_bytes(&safe_path, &item.extension).is_err() {
        return (StatusCode::FORBIDDEN, "Media failed integrity verification").into_response();
    }

    let output = match Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file,pipe",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(&safe_path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await
    {
        Ok(o) if o.status.success() => o,
        _ => {
            return Json(MediaProbe {
                duration: 0.0,
                audio_tracks: Vec::new(),
                subtitle_tracks: Vec::new(),
            })
            .into_response();
        }
    };

    let parsed: serde_json::Value = match serde_json::from_slice(&output.stdout) {
        Ok(v) => v,
        Err(_) => {
            return Json(MediaProbe {
                duration: 0.0,
                audio_tracks: Vec::new(),
                subtitle_tracks: Vec::new(),
            })
            .into_response();
        }
    };

    let duration = parsed["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|d| d.is_finite() && *d >= 0.0)
        .unwrap_or(0.0);

    let mut audio_tracks = Vec::new();
    let mut subtitle_tracks = Vec::new();
    if let Some(streams) = parsed["streams"].as_array() {
        for s in streams {
            let Some(idx) = s["index"].as_u64().map(|u| u as usize) else {
                continue;
            };
            let codec_type = s["codec_type"].as_str().unwrap_or("");
            let codec = s["codec_name"].as_str().unwrap_or("").to_string();
            let lang = s["tags"]["language"].as_str().unwrap_or("und").to_string();
            let title = s["tags"]["title"].as_str().unwrap_or("").to_string();

            if codec_type == "audio" {
                audio_tracks.push(StreamTrack {
                    index: idx,
                    codec,
                    lang,
                    title,
                });
            } else if codec_type == "subtitle"
                && matches!(
                    codec.as_str(),
                    "subrip" | "ass" | "ssa" | "webvtt" | "mov_text" | "text"
                )
            {
                subtitle_tracks.push(StreamTrack {
                    index: idx,
                    codec,
                    lang,
                    title,
                });
            }
        }
    }

    let probe = MediaProbe {
        duration,
        audio_tracks,
        subtitle_tracks,
    };
    {
        let mut cache = state.probe_cache.write().await;
        if cache.len() > 1000 {
            cache.clear();
        }
        cache.insert(id, probe.clone());
    }
    Json(probe).into_response()
}

pub async fn embedded_sub_handler(
    State(state): State<Arc<AppState>>,
    Path((id, stream_idx)): Path<(String, usize)>,
) -> Response {
    if !state.ffmpeg_available || stream_idx > 64 {
        return (StatusCode::NOT_FOUND, "Subtitle unavailable").into_response();
    }
    let item = {
        let lib = state.library.read().await;
        lib.items.get(&id).cloned()
    };
    let Some(item) = item else {
        return (StatusCode::NOT_FOUND, "Media not found").into_response();
    };
    let canon_roots = state.canonical_media_dirs.read().await.clone();
    let Some(safe_path) = canonical_within_any(&canon_roots, &item.path) else {
        return (StatusCode::FORBIDDEN, "Invalid media path").into_response();
    };
    if verify_magic_bytes(&safe_path, &item.extension).is_err() {
        return (StatusCode::FORBIDDEN, "Media failed integrity verification").into_response();
    }

    let output = match Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-protocol_whitelist",
            "file,pipe",
            "-i",
        ])
        .arg(&safe_path)
        .args(["-map", &format!("0:{stream_idx}"), "-f", "webvtt", "pipe:1"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await
    {
        Ok(o) if o.status.success() && o.stdout.len() <= MAX_EMBEDDED_SUB_BYTES => o,
        _ => return (StatusCode::UNPROCESSABLE_ENTITY, "Subtitle extraction failed").into_response(),
    };

    let raw = String::from_utf8_lossy(&output.stdout);
    let clean = convert_and_sanitize_to_vtt(&raw);
    ([(header::CONTENT_TYPE, "text/vtt; charset=utf-8")], clean).into_response()
}

pub async fn transcode_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<TranscodeQuery>,
    headers: HeaderMap,
) -> Response {
    if is_direct_navigation_download(&headers) {
        return (
            StatusCode::FORBIDDEN,
            "Direct download disabled; view inside player only",
        )
            .into_response();
    }
    if !state.ffmpeg_available {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "FFmpeg is not installed on this server",
        )
            .into_response();
    }

    let item = {
        let lib = state.library.read().await;
        lib.items.get(&id).cloned()
    };
    let Some(item) = item else {
        return (StatusCode::NOT_FOUND, "Media not found").into_response();
    };

    let canon_roots = state.canonical_media_dirs.read().await.clone();
    let Some(safe_path) = canonical_within_any(&canon_roots, &item.path) else {
        return (StatusCode::FORBIDDEN, "Invalid media path").into_response();
    };
    if verify_magic_bytes(&safe_path, &item.extension).is_err() {
        return (StatusCode::FORBIDDEN, "Media failed integrity verification").into_response();
    }

    let Ok(conn_permit) = state.conn_sem.clone().try_acquire_owned() else {
        return (StatusCode::SERVICE_UNAVAILABLE, "Server busy").into_response();
    };

    let Ok(permit) = state.transcode_sem.clone().try_acquire_owned() else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "Max concurrent transcodes reached",
        )
            .into_response();
    };

    let start_sec = if query.t.is_finite() && query.t >= 0.0 {
        query.t.min(86_400.0)
    } else {
        0.0
    };
    let mode = query.mode.as_deref().unwrap_or("copy");
    let full_transcode = mode == "transcode";

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-nostdin")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-protocol_whitelist")
        .arg("file,pipe");

    if start_sec > 0.5 {
        cmd.arg("-ss").arg(format!("{start_sec:.2}"));
    }

    cmd.arg("-i").arg(&safe_path);

    if let Some(aidx) = query.audio {
        if aidx <= 64 {
            cmd.arg("-map")
                .arg("0:v:0")
                .arg("-map")
                .arg(format!("0:{aidx}"));
        }
    }

    if full_transcode {
        cmd.arg("-c:v")
            .arg("libx264")
            .arg("-preset")
            .arg("veryfast")
            .arg("-crf")
            .arg("23")
            .arg("-pix_fmt")
            .arg("yuv420p");
    } else {
        cmd.arg("-c:v").arg("copy");
    }

    cmd.arg("-c:a")
        .arg("aac")
        .arg("-ac")
        .arg("2")
        .arg("-b:a")
        .arg("192k")
        .arg("-movflags")
        .arg("frag_keyframe+empty_moov+default_base_moof")
        .arg("-f")
        .arg("mp4")
        .arg("pipe:1")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to spawn FFmpeg",
            )
                .into_response();
        }
    };

    let Some(stdout) = child.stdout.take() else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Missing FFmpeg stdout").into_response();
    };

    let pid = child.id();
    if let Some(p) = pid {
        state.register_child_pid(p);
    }

    let owned = OwnedChildStdout {
        stdout,
        _child: child,
        _permit: permit,
        _conn_permit: conn_permit,
        state: state.clone(),
        pid,
    };
    let stream = ReaderStream::with_capacity(owned, TRANSCODE_CHUNK_SIZE);

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "video/mp4")
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::CONTENT_DISPOSITION, "inline")
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
