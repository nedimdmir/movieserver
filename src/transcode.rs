use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use std::io;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, ReadBuf};
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::OwnedSemaphorePermit;
use tokio_util::io::ReaderStream;

use crate::security::{canonical_within, is_direct_navigation_download, verify_magic_bytes};
use crate::AppState;

const TRANSCODE_CHUNK_SIZE: usize = 256 * 1024;

#[derive(Debug, Deserialize)]
pub struct TranscodeQuery {
    #[serde(default)]
    pub t: f64,
    #[serde(default)]
    pub mode: Option<String>,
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

/// Keeps the FFmpeg child process and semaphore permit alive for the lifetime of the HTTP stream.
/// When the client disconnects, the body drops this struct, killing FFmpeg and freeing the slot.
struct OwnedChildStdout {
    stdout: ChildStdout,
    _child: Child,
    _permit: OwnedSemaphorePermit,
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

    let canon_root = state.canonical_media_dir.read().await.clone();
    let Some(safe_path) = canonical_within(&canon_root, &item.path) else {
        return (StatusCode::FORBIDDEN, "Invalid media path").into_response();
    };
    if verify_magic_bytes(&safe_path, &item.extension).is_err() {
        return (StatusCode::FORBIDDEN, "Media failed integrity verification").into_response();
    }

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
