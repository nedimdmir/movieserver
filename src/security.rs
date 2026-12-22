use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::fs::File;
use std::hash::{BuildHasher, Hasher};
use std::io::Read;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::AppState;

pub const SESSION_COOKIE_NAME: &str = "ms_session";
pub const MAX_SUBTITLE_BYTES: u64 = 5 * 1024 * 1024;
const GENERAL_LIMIT_PER_MIN: u32 = 300;
const LOGIN_LIMIT_PER_MIN: u32 = 10;

/// Returns true only for loopback addresses (`127.0.0.0/8`, `::1`, and IPv4-mapped `::ffff:127.x.x.x`).
pub fn is_loopback_ip(ip: IpAddr) -> bool {
    let normalized = match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(ip),
        IpAddr::V4(_) => ip,
    };
    normalized.is_loopback()
}

/// Returns true only for loopback, RFC1918 IPv4, IPv6 unique local, and IPv6 link-local addresses.
/// IPv4-mapped IPv6 addresses (e.g. `::ffff:192.168.1.5`) are unwrapped before checking.
pub fn is_lan_ip(ip: IpAddr) -> bool {
    let normalized = match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(ip),
        IpAddr::V4(_) => ip,
    };

    match normalized {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private(),
        IpAddr::V6(v6) => {
            if v6.is_loopback() {
                return true;
            }
            let seg0 = v6.segments()[0];
            // Unique Local Address fc00::/7 or Link-Local fe80::/10
            (seg0 & 0xfe00) == 0xfc00 || (seg0 & 0xffc0) == 0xfe80
        }
    }
}

/// Canonicalizes `candidate` and verifies it resides strictly inside `canonical_root`.
/// Defeats `..` path traversal and symlinks pointing outside the media directory.
pub fn canonical_within(canonical_root: &Path, candidate: &Path) -> Option<PathBuf> {
    let canon = std::fs::canonicalize(candidate).ok()?;
    if canon.starts_with(canonical_root) {
        Some(canon)
    } else {
        None
    }
}

fn has_dangerous_header(buf: &[u8]) -> bool {
    if buf.len() >= 2 && &buf[..2] == b"MZ" {
        return true; // Windows PE executable
    }
    if buf.len() >= 4 {
        let sig = &buf[..4];
        if sig == b"\x7fELF"
            || sig == b"PK\x03\x04"
            || sig == b"PK\x05\x06"
            || sig == [0xFE, 0xED, 0xFA, 0xCE]
            || sig == [0xFE, 0xED, 0xFA, 0xCF]
            || sig == [0xCE, 0xFA, 0xED, 0xFE]
            || sig == [0xCF, 0xFA, 0xED, 0xFE]
            || sig == [0xCA, 0xFE, 0xBA, 0xBE]
            || sig == b"Rar!"
            || sig == [0x37, 0x7A, 0xBC, 0xAF]
        {
            return true;
        }
    }
    let prefix_len = buf.len().min(32);
    let trimmed = buf[..prefix_len]
        .iter()
        .copied()
        .skip_while(|b| b.is_ascii_whitespace())
        .take(16)
        .map(|b| b.to_ascii_lowercase())
        .collect::<Vec<u8>>();
    trimmed.starts_with(b"<!doctype")
        || trimmed.starts_with(b"<html")
        || trimmed.starts_with(b"<script")
        || trimmed.starts_with(b"<svg")
}

/// Validates a leading byte slice against the expected extension and rejects dangerous headers.
pub fn verify_magic_slice(head: &[u8], ext: &str) -> Result<&'static str, &'static str> {
    let n = head.len();
    if n == 0 {
        return Err("empty file");
    }
    if has_dangerous_header(head) {
        return Err("rejected dangerous file signature");
    }

    match ext.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" => {
            if n >= 8 && is_iso_bmff_box(&head[4..8]) {
                Ok("video/mp4")
            } else {
                Err("invalid mp4 header")
            }
        }
        "mov" => {
            if n >= 8 && is_iso_bmff_box(&head[4..8]) {
                Ok("video/quicktime")
            } else {
                Err("invalid mov header")
            }
        }
        "webm" => {
            if n >= 4 && head[..4] == [0x1A, 0x45, 0xDF, 0xA3] {
                Ok("video/webm")
            } else {
                Err("invalid webm header")
            }
        }
        "mkv" => {
            if n >= 4 && head[..4] == [0x1A, 0x45, 0xDF, 0xA3] {
                Ok("video/x-matroska")
            } else {
                Err("invalid mkv header")
            }
        }
        "avi" => {
            if n >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"AVI " {
                Ok("video/x-msvideo")
            } else {
                Err("invalid avi header")
            }
        }
        "ts" | "m2ts" => {
            if (n >= 1 && head[0] == 0x47) || (n >= 5 && head[4] == 0x47) {
                Ok("video/mp2t")
            } else {
                Err("invalid transport stream header")
            }
        }
        "jpg" | "jpeg" => {
            if n >= 3 && head[..3] == [0xFF, 0xD8, 0xFF] {
                Ok("image/jpeg")
            } else {
                Err("invalid jpeg header")
            }
        }
        "png" => {
            if n >= 8 && head[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
                Ok("image/png")
            } else {
                Err("invalid png header")
            }
        }
        "webp" => {
            if n >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP" {
                Ok("image/webp")
            } else {
                Err("invalid webp header")
            }
        }
        _ => Err("unsupported extension"),
    }
}

/// Validates BOTH the file extension and its leading magic bytes.
/// Returns the safe, hard-coded MIME type if valid.
pub fn verify_magic_bytes(path: &Path, ext: &str) -> Result<&'static str, &'static str> {
    let mut file = File::open(path).map_err(|_| "cannot open file")?;
    let meta = file.metadata().map_err(|_| "cannot stat file")?;
    if !meta.is_file() || meta.len() == 0 {
        return Err("not a non-empty regular file");
    }

    let mut buf = [0u8; 32];
    let n = file.read(&mut buf).map_err(|_| "cannot read header")?;
    verify_magic_slice(&buf[..n], ext)
}

/// Returns true if the request is a direct top-level browser navigation / embed
/// rather than playback inside the `<video>` element (helps block direct downloads).
pub fn is_direct_navigation_download(headers: &axum::http::HeaderMap) -> bool {
    let Some(dest) = headers
        .get("sec-fetch-dest")
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    matches!(
        dest.trim().to_ascii_lowercase().as_str(),
        "document" | "iframe" | "object" | "embed"
    )
}

/// Detects a safe uploaded image format strictly by magic bytes (JPEG, PNG, WebP).
/// Explicitly rejects SVG, HTML, executables, archives, and empty payloads.
pub fn detect_image_magic(bytes: &[u8]) -> Result<(&'static str, &'static str), &'static str> {
    if bytes.is_empty() {
        return Err("empty image");
    }
    let head = &bytes[..bytes.len().min(32)];
    if has_dangerous_header(head) {
        return Err("rejected dangerous image signature");
    }
    if bytes.len() >= 3 && bytes[..3] == [0xFF, 0xD8, 0xFF] {
        return Ok(("jpg", "image/jpeg"));
    }
    if bytes.len() >= 8 && bytes[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        return Ok(("png", "image/png"));
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Ok(("webp", "image/webp"));
    }
    Err("only JPG, PNG, and WebP images are supported")
}

fn is_iso_bmff_box(tag: &[u8]) -> bool {
    matches!(tag, b"ftyp" | b"moov" | b"mdat" | b"wide" | b"free")
}

/// Validates a subtitle file before parsing: bounded size, regular file, not a binary/executable.
pub fn verify_subtitle_file(path: &Path) -> Result<(), &'static str> {
    let mut file = File::open(path).map_err(|_| "cannot open subtitle")?;
    let meta = file.metadata().map_err(|_| "cannot stat subtitle")?;
    if !meta.is_file() {
        return Err("subtitle is not a file");
    }
    if meta.len() == 0 || meta.len() > MAX_SUBTITLE_BYTES {
        return Err("subtitle size out of allowed bounds");
    }

    let mut head = [0u8; 64];
    let n = file.read(&mut head).map_err(|_| "cannot read subtitle")?;
    if has_dangerous_header(&head[..n]) {
        return Err("rejected dangerous subtitle signature");
    }
    let is_utf16_bom = n >= 2 && (head[..2] == [0xFF, 0xFE] || head[..2] == [0xFE, 0xFF]);
    if !is_utf16_bom && head[..n].contains(&0) {
        return Err("subtitle appears to be binary");
    }
    Ok(())
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn sha256_file_hex(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hex_encode(&hasher.finalize()))
}

pub fn compute_self_sha256() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    sha256_file_hex(&exe)
}

pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn runtime_entropy_bytes() -> [u8; 32] {
    let mut hasher = Sha256::new();
    for i in 0..4u64 {
        let state = RandomState::new();
        let mut h = state.build_hasher();
        h.write_u64(i);
        hasher.update(h.finish().to_le_bytes());
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    hasher.update(now.as_nanos().to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    let mut out = [0u8; 32];
    out.copy_from_slice(&hasher.finalize());
    out
}

pub struct SessionAuth {
    secret: [u8; 32],
    pin_hash: [u8; 32],
}

impl SessionAuth {
    pub fn new(pin: &str) -> Self {
        let secret = runtime_entropy_bytes();
        let mut hasher = Sha256::new();
        hasher.update(secret);
        hasher.update(b":pin:");
        hasher.update(pin.as_bytes());
        let mut pin_hash = [0u8; 32];
        pin_hash.copy_from_slice(&hasher.finalize());
        Self { secret, pin_hash }
    }

    pub fn verify_pin(&self, candidate: &str) -> bool {
        let mut hasher = Sha256::new();
        hasher.update(self.secret);
        hasher.update(b":pin:");
        hasher.update(candidate.as_bytes());
        let digest = hasher.finalize();
        ct_eq(&digest, &self.pin_hash)
    }

    pub fn create_token(&self) -> String {
        let nonce_bytes = runtime_entropy_bytes();
        let nonce = hex_encode(&nonce_bytes[..16]);
        let sig = self.sign(&nonce);
        format!("{nonce}.{sig}")
    }

    pub fn verify_token(&self, token: &str) -> bool {
        let Some((nonce, sig)) = token.split_once('.') else {
            return false;
        };
        if nonce.len() != 32 || sig.len() != 64 {
            return false;
        }
        let expected = self.sign(nonce);
        ct_eq(sig.as_bytes(), expected.as_bytes())
    }

    pub fn is_request_authenticated(&self, headers: &axum::http::HeaderMap) -> bool {
        let Some(cookie_hdr) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) else {
            return false;
        };
        for part in cookie_hdr.split(';') {
            let trimmed = part.trim();
            if let Some(val) = trimmed.strip_prefix(&format!("{SESSION_COOKIE_NAME}=")) {
                if self.verify_token(val) {
                    return true;
                }
            }
        }
        false
    }

    fn sign(&self, nonce: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.secret);
        hasher.update(b":tok:");
        hasher.update(nonce.as_bytes());
        hex_encode(&hasher.finalize())
    }
}

#[derive(Default)]
struct WindowMap {
    entries: HashMap<IpAddr, (Instant, u32)>,
}

impl WindowMap {
    fn check(&mut self, ip: IpAddr, limit: u32) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(60);

        if self.entries.len() > 1024 {
            self.entries.retain(|_, (start, _)| now.duration_since(*start) < window);
        }

        let entry = self.entries.entry(ip).or_insert((now, 0));
        if now.duration_since(entry.0) >= window {
            *entry = (now, 1);
            true
        } else if entry.1 < limit {
            entry.1 += 1;
            true
        } else {
            false
        }
    }
}

pub struct RateLimiter {
    general: Mutex<WindowMap>,
    login: Mutex<WindowMap>,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            general: Mutex::new(WindowMap::default()),
            login: Mutex::new(WindowMap::default()),
        }
    }

    pub fn allow_general(&self, ip: IpAddr) -> bool {
        self.general
            .lock()
            .map(|mut m| m.check(ip, GENERAL_LIMIT_PER_MIN))
            .unwrap_or(true)
    }

    pub fn allow_login(&self, ip: IpAddr) -> bool {
        self.login
            .lock()
            .map(|mut m| m.check(ip, LOGIN_LIMIT_PER_MIN))
            .unwrap_or(false)
    }
}

fn attach_security_headers(resp: &mut Response) {
    let h = resp.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; media-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        ),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert(
        axum::http::HeaderName::from_static("cross-origin-resource-policy"),
        HeaderValue::from_static("same-origin"),
    );
    h.insert(
        axum::http::HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    h.insert(
        axum::http::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static(
            "camera=(), microphone=(), geolocation=(), usb=(), bluetooth=(), payment=()",
        ),
    );
    h.insert(
        axum::http::HeaderName::from_static("x-download-options"),
        HeaderValue::from_static("noopen"),
    );
    h.insert(
        axum::http::HeaderName::from_static("x-permitted-cross-domain-policies"),
        HeaderValue::from_static("none"),
    );
}

pub async fn security_middleware(
    State(state): State<Arc<AppState>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let peer_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip());

    let Some(ip) = peer_ip else {
        let mut resp = (StatusCode::FORBIDDEN, "Peer address unavailable").into_response();
        attach_security_headers(&mut resp);
        return resp;
    };

    if !state.config.allow_non_lan && !is_lan_ip(ip) {
        let mut resp = (StatusCode::FORBIDDEN, "LAN-only access").into_response();
        attach_security_headers(&mut resp);
        return resp;
    }

    let path = req.uri().path().to_string();

    // Admin endpoints are strictly host/loopback-only ALWAYS (even with --allow-non-lan).
    if path.starts_with("/api/admin/") && !is_loopback_ip(ip) {
        let mut resp = (StatusCode::FORBIDDEN, "Admin access is host-only").into_response();
        attach_security_headers(&mut resp);
        return resp;
    }

    let rate_ok = if path == "/api/auth/login" {
        state.rate_limiter.allow_login(ip)
    } else {
        state.rate_limiter.allow_general(ip)
    };
    if !rate_ok {
        let mut resp = (StatusCode::TOO_MANY_REQUESTS, "Rate limit exceeded").into_response();
        attach_security_headers(&mut resp);
        return resp;
    }

    // Acquire connection semaphore permit for concurrency cap.
    let Ok(_conn_permit) = state.conn_sem.clone().try_acquire_owned() else {
        let mut resp = (StatusCode::SERVICE_UNAVAILABLE, "Server busy").into_response();
        attach_security_headers(&mut resp);
        return resp;
    };

    // Enforce PIN session cookie on /api/* except auth bootstrap and public branding (splash/theme).
    if let Some(auth) = &state.auth {
        if path.starts_with("/api/")
            && path != "/api/auth/status"
            && path != "/api/auth/login"
            && path != "/api/auth/logout"
            && path != "/api/branding"
            && !path.starts_with("/api/branding/")
            && !auth.is_request_authenticated(req.headers())
        {
            let mut resp = (StatusCode::UNAUTHORIZED, "PIN required").into_response();
            attach_security_headers(&mut resp);
            return resp;
        }
    }

    let mut resp = next.run(req).await;
    attach_security_headers(&mut resp);
    resp
}
