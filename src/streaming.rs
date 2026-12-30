use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use std::io::{self, SeekFrom};
use std::path::Path as StdPath;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncSeekExt, ReadBuf};
use tokio::process::Command;
use tokio::sync::OwnedSemaphorePermit;
use tokio_util::io::ReaderStream;

use crate::security::{
    canonical_within_any, find_verified_image, is_direct_navigation_download, verify_magic_bytes,
    verify_magic_slice,
};
use crate::AppState;

const STREAM_CHUNK_SIZE: usize = 256 * 1024;

/// Holds a connection semaphore permit alive until the HTTP response stream finishes or drops.
struct PermitReader<R> {
    inner: R,
    _permit: OwnedSemaphorePermit,
}

impl<R: AsyncRead + Unpin> AsyncRead for PermitReader<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

/// Parses a single HTTP `Range: bytes=...` header into an inclusive `(start, end)` byte range.
pub fn parse_range_header(header_val: &str, file_size: u64) -> Result<(u64, u64), ()> {
    if file_size == 0 {
        return Err(());
    }
    let spec = header_val.trim().strip_prefix("bytes=").ok_or(())?;
    // Reject multi-range requests to keep streaming simple and safe.
    if spec.contains(',') {
        return Err(());
    }
    let (start_s, end_s) = spec.split_once('-').ok_or(())?;
    let start_s = start_s.trim();
    let end_s = end_s.trim();

    if start_s.is_empty() {
        // Suffix range: bytes=-N
        let suffix = end_s.parse::<u64>().map_err(|_| ())?;
        if suffix == 0 {
            return Err(());
        }
        let start = file_size.saturating_sub(suffix);
        return Ok((start, file_size - 1));
    }

    let start = start_s.parse::<u64>().map_err(|_| ())?;
    if start >= file_size {
        return Err(());
    }

    let end = if end_s.is_empty() {
        file_size - 1
    } else {
        end_s.parse::<u64>().map_err(|_| ())?.min(file_size - 1)
    };

    if start > end {
        return Err(());
    }
    Ok((start, end))
}

pub async fn stream_media_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if is_direct_navigation_download(&headers) {
        return (
            StatusCode::FORBIDDEN,
            "Direct download disabled; view inside player only",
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

    let Ok(conn_permit) = state.conn_sem.clone().try_acquire_owned() else {
        return (StatusCode::SERVICE_UNAVAILABLE, "Server busy").into_response();
    };

    // Re-verify path containment and open file once asynchronously.
    let canon_roots = state.canonical_media_dirs.read().await.clone();
    let Some(safe_path) = canonical_within_any(&canon_roots, &item.path) else {
        return (StatusCode::FORBIDDEN, "Invalid media path").into_response();
    };

    let Ok(mut file) = tokio::fs::File::open(&safe_path).await else {
        return (StatusCode::NOT_FOUND, "Cannot open media file").into_response();
    };
    let Ok(meta) = file.metadata().await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Cannot stat media file").into_response();
    };
    if !meta.is_file() || meta.len() == 0 {
        return (StatusCode::FORBIDDEN, "Invalid media file").into_response();
    }
    let file_size = meta.len();

    // Verify magic bytes on the open handle (zero double-open, zero blocking I/O).
    let mut head_buf = [0u8; 32];
    let head_len = file.read(&mut head_buf).await.unwrap_or(0);
    let Ok(mime) = verify_magic_slice(&head_buf[..head_len], &item.extension) else {
        return (StatusCode::FORBIDDEN, "Media failed integrity verification").into_response();
    };

    let range_hdr = headers.get(header::RANGE).and_then(|v| v.to_str().ok());

    if let Some(range_str) = range_hdr {
        let Ok((start, end)) = parse_range_header(range_str, file_size) else {
            return Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{file_size}"))
                .body(Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        };

        if file.seek(SeekFrom::Start(start)).await.is_err() {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Seek failed").into_response();
        }
        let chunk_len = end - start + 1;
        let reader = PermitReader {
            inner: file.take(chunk_len),
            _permit: conn_permit,
        };
        let stream = ReaderStream::with_capacity(reader, STREAM_CHUNK_SIZE);

        Response::builder()
            .status(StatusCode::PARTIAL_CONTENT)
            .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
            .header(header::ACCEPT_RANGES, "bytes")
            .header(
                header::CONTENT_RANGE,
                format!("bytes {start}-{end}/{file_size}"),
            )
            .header(header::CONTENT_LENGTH, chunk_len.to_string())
            .header(header::CONTENT_DISPOSITION, "inline")
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from_stream(stream))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
    } else {
        if file.seek(SeekFrom::Start(0)).await.is_err() {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Seek failed").into_response();
        }
        let reader = PermitReader {
            inner: file,
            _permit: conn_permit,
        };
        let stream = ReaderStream::with_capacity(reader, STREAM_CHUNK_SIZE);
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_LENGTH, file_size.to_string())
            .header(header::CONTENT_DISPOSITION, "inline")
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from_stream(stream))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
    }
}

pub async fn poster_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Response {
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return (StatusCode::BAD_REQUEST, "Invalid media id").into_response();
    }

    // 0) Serve custom uploaded poster (works for both media IDs and series IDs).
    let custom_dir = state.config.data_dir.join("posters");
    if let Some((cand, mime)) = find_verified_image(&custom_dir, &id) {
        if let Ok(bytes) = tokio::fs::read(&cand).await {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
                .header(header::CACHE_CONTROL, "no-cache")
                .body(Body::from(bytes))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        }
    }

    let item = {
        let lib = state.library.read().await;
        lib.items.get(&id).cloned()
    };
    let Some(item) = item else {
        return (StatusCode::NOT_FOUND, "Media not found").into_response();
    };

    // 1) Serve verified sidecar poster if available.
    let canon_roots = state.canonical_media_dirs.read().await.clone();
    if let Some(poster_path) = item.poster_path {
        if let Some(safe_poster) = canonical_within_any(&canon_roots, &poster_path) {
            if let Some(ext) = safe_poster
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
            {
                if let Ok(mime) = verify_magic_bytes(&safe_poster, &ext) {
                    if let Ok(bytes) = tokio::fs::read(&safe_poster).await {
                        return Response::builder()
                            .status(StatusCode::OK)
                            .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
                            .header(header::CACHE_CONTROL, "private, max-age=3600")
                            .body(Body::from(bytes))
                            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
                    }
                }
            }
        }
    }

    // 2) Otherwise generate a thumbnail with FFmpeg (if available).
    if !state.ffmpeg_available {
        return (StatusCode::NOT_FOUND, "No poster available").into_response();
    }

    let thumb_dir = state.config.data_dir.join("thumbs");
    let thumb_path = thumb_dir.join(format!("{id}.jpg"));

    if !thumb_path.exists() {
        let Some(safe_media) = canonical_within_any(&canon_roots, &item.path) else {
            return (StatusCode::FORBIDDEN, "Invalid media path").into_response();
        };
        if verify_magic_bytes(&safe_media, &item.extension).is_err() {
            return (StatusCode::FORBIDDEN, "Media failed verification").into_response();
        }
        let Ok(_permit) = state.thumb_sem.clone().acquire_owned().await else {
            return (StatusCode::SERVICE_UNAVAILABLE, "Busy").into_response();
        };
        // Re-check after waiting for semaphore; use unique temp filename to avoid races.
        if !thumb_path.exists() {
            let _ = tokio::fs::create_dir_all(&thumb_dir).await;
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let tmp_path = thumb_dir.join(format!("{id}.{}.{nonce}.tmp.jpg", std::process::id()));
            let ok = run_ffmpeg_thumb(&state, &safe_media, &tmp_path, "00:00:15").await
                || run_ffmpeg_thumb(&state, &safe_media, &tmp_path, "00:00:01").await;
            if ok {
                let _ = tokio::fs::rename(&tmp_path, &thumb_path).await;
            } else {
                let _ = tokio::fs::remove_file(&tmp_path).await;
                return (StatusCode::NOT_FOUND, "Thumbnail generation failed").into_response();
            }
        }
    }

    if verify_magic_bytes(&thumb_path, "jpg").is_err() {
        return (StatusCode::NOT_FOUND, "Invalid thumbnail").into_response();
    }

    match tokio::fs::read(&thumb_path).await {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg"))
            .header(header::CACHE_CONTROL, "private, max-age=3600")
            .body(Body::from(bytes))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        Err(_) => (StatusCode::NOT_FOUND, "Thumbnail not found").into_response(),
    }
}

async fn run_ffmpeg_thumb(
    state: &Arc<AppState>,
    media_path: &StdPath,
    out_path: &StdPath,
    seek: &str,
) -> bool {
    let Ok(mut child) = Command::new("ffmpeg")
        .arg("-nostdin")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-protocol_whitelist")
        .arg("file,pipe")
        .arg("-ss")
        .arg(seek)
        .arg("-i")
        .arg(media_path)
        .arg("-frames:v")
        .arg("1")
        .arg("-vf")
        .arg("scale=480:-1")
        .arg("-q:v")
        .arg("4")
        .arg(out_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
    else {
        return false;
    };

    let pid = child.id();
    if let Some(p) = pid {
        state.register_child_pid(p);
    }
    let status = child.wait().await;
    if let Some(p) = pid {
        state.unregister_child_pid(p);
    }

    match status {
        Ok(s) if s.success() => verify_magic_bytes(out_path, "jpg").is_ok(),
        _ => false,
    }
}
