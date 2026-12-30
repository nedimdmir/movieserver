use movieserver::config::Config;
use movieserver::library::{compute_dirs_fingerprint, parse_media_filename, Category};
use movieserver::qr::render_qr_svg;
use movieserver::security::{
    canonical_within, detect_image_magic, is_lan_ip, is_loopback_ip, verify_magic_bytes,
    RateLimiter,
};
use movieserver::settings::{
    branding_theme_css, validate_hex_color, validate_splash_animation, BrandingConfig,
};
use movieserver::state::AppPersistentState;
use movieserver::streaming::parse_range_header;
use movieserver::subtitles::load_sanitized_vtt;
use movieserver::{build_app, init_app_state};
use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

fn make_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("movieserver_test_{label}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn minimal_mp4_bytes() -> Vec<u8> {
    let mut v = vec![0x00, 0x00, 0x00, 0x18];
    v.extend_from_slice(b"ftypisom");
    v.extend_from_slice(&[0x00; 32]);
    v
}

#[test]
fn magic_bytes_accepts_valid_and_rejects_disguised() {
    let dir = make_temp_dir("magic");

    let mp4 = dir.join("movie.mp4");
    fs::write(&mp4, minimal_mp4_bytes()).unwrap();
    assert_eq!(verify_magic_bytes(&mp4, "mp4").unwrap(), "video/mp4");

    let mkv = dir.join("clip.mkv");
    fs::write(&mkv, [0x1A, 0x45, 0xDF, 0xA3, 0x93, 0x42, 0x82, 0x88]).unwrap();
    assert_eq!(verify_magic_bytes(&mkv, "mkv").unwrap(), "video/x-matroska");

    let webm = dir.join("clip.webm");
    fs::write(&webm, [0x1A, 0x45, 0xDF, 0xA3, 0x01, 0x02, 0x03, 0x04]).unwrap();
    assert_eq!(verify_magic_bytes(&webm, "webm").unwrap(), "video/webm");

    let avi = dir.join("old.avi");
    fs::write(&avi, b"RIFF\x24\x00\x00\x00AVI LIST").unwrap();
    assert_eq!(verify_magic_bytes(&avi, "avi").unwrap(), "video/x-msvideo");

    let jpg = dir.join("poster.jpg");
    fs::write(&jpg, [0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]).unwrap();
    assert_eq!(verify_magic_bytes(&jpg, "jpg").unwrap(), "image/jpeg");

    let png = dir.join("poster.png");
    fs::write(&png, [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00]).unwrap();
    assert_eq!(verify_magic_bytes(&png, "png").unwrap(), "image/png");

    // Disguised malicious files must be rejected.
    let fake_exe = dir.join("virus.mp4");
    fs::write(&fake_exe, b"MZ\x90\x00\x03\x00\x00\x00PEfake").unwrap();
    assert!(verify_magic_bytes(&fake_exe, "mp4").is_err());

    let fake_elf = dir.join("linux.mkv");
    fs::write(&fake_elf, b"\x7fELF\x02\x01\x01\x00payload").unwrap();
    assert!(verify_magic_bytes(&fake_elf, "mkv").is_err());

    let fake_html = dir.join("xss.mp4");
    fs::write(&fake_html, b"<script>alert(1)</script>").unwrap();
    assert!(verify_magic_bytes(&fake_html, "mp4").is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn lan_ip_filter_behaves_correctly() {
    for addr in [
        "127.0.0.1",
        "192.168.1.42",
        "10.0.0.5",
        "172.16.0.1",
        "172.31.255.254",
        "::1",
        "fc00::1",
        "fd12:3456::1",
        "fe80::1",
        "::ffff:192.168.1.10",
    ] {
        let ip: IpAddr = addr.parse().unwrap();
        assert!(is_lan_ip(ip), "expected LAN IP: {addr}");
    }

    for addr in [
        "8.8.8.8",
        "1.1.1.1",
        "172.32.0.1",
        "192.169.1.1",
        "2001:4860:4860::8888",
        "::ffff:8.8.8.8",
    ] {
        let ip: IpAddr = addr.parse().unwrap();
        assert!(!is_lan_ip(ip), "expected non-LAN IP: {addr}");
    }
}

#[test]
fn canonical_within_blocks_traversal() {
    let base = make_temp_dir("canon");
    let inside = base.join("media");
    let outside = base.join("secret.txt");
    fs::create_dir_all(&inside).unwrap();
    fs::write(&outside, b"top secret").unwrap();
    let canon_root = fs::canonicalize(&inside).unwrap();

    assert!(canonical_within(&canon_root, &inside.join("..").join("secret.txt")).is_none());

    let valid = inside.join("ok.mp4");
    fs::write(&valid, minimal_mp4_bytes()).unwrap();
    assert!(canonical_within(&canon_root, &valid).is_some());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn subtitle_sanitization_and_turkish_encoding() {
    let dir = make_temp_dir("sub");
    let sub_path = dir.join("test.tr.srt");

    // Windows-1254 bytes for Turkish characters: ğ ü ş ı ö ç
    let mut raw: Vec<u8> = Vec::new();
    raw.extend_from_slice(b"1\r\n00:00:01,200 --> 00:00:04,500\r\n");
    raw.extend_from_slice(b"<i>Merhaba</i> <script>alert(1)</script><img src=x onerror=alert(2)> ");
    raw.extend_from_slice(&[0xF0, 0xFC, 0xFE, 0xFD, 0xF6, 0xE7]); // ğüşıöç in Windows-1254
    raw.extend_from_slice(b"\r\n");
    fs::write(&sub_path, raw).unwrap();

    let vtt = load_sanitized_vtt(&sub_path).unwrap();
    assert!(vtt.starts_with("WEBVTT"));
    assert!(vtt.contains("00:00:01.200 --> 00:00:04.500"));
    assert!(vtt.contains("<i>Merhaba</i>"));
    assert!(vtt.contains("ğüşıöç"));
    assert!(!vtt.to_lowercase().contains("<script"));
    assert!(!vtt.to_lowercase().contains("alert(1)"));
    assert!(!vtt.to_lowercase().contains("<img"));
    assert!(!vtt.to_lowercase().contains("onerror"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn media_filename_parser_handles_movies_and_series() {
    let movie = parse_media_filename("Inception.2010.1080p.BluRay.x264", &["Filmler".into()]);
    assert_eq!(movie.category, Category::Movie);
    assert_eq!(movie.title, "Inception");
    assert_eq!(movie.year, Some(2010));

    let ep1 = parse_media_filename("Dark.S01E02.Lies.1080p.WEB-DL", &["Diziler".into()]);
    assert_eq!(ep1.category, Category::Series);
    assert_eq!(ep1.series_name.as_deref(), Some("Dark"));
    assert_eq!(ep1.season, Some(1));
    assert_eq!(ep1.episode, Some(2));
    assert_eq!(ep1.title, "Lies");

    let ep2 = parse_media_filename("Lost 2x05 Found", &[]);
    assert_eq!(ep2.category, Category::Series);
    assert_eq!(ep2.season, Some(2));
    assert_eq!(ep2.episode, Some(5));
}

#[test]
fn range_header_parser() {
    assert_eq!(parse_range_header("bytes=0-15", 100), Ok((0, 15)));
    assert_eq!(parse_range_header("bytes=10-", 100), Ok((10, 99)));
    assert_eq!(parse_range_header("bytes=-5", 100), Ok((95, 99)));
    assert_eq!(parse_range_header("bytes=90-500", 100), Ok((90, 99)));
    assert!(parse_range_header("bytes=100-120", 100).is_err());
    assert!(parse_range_header("bytes=20-10", 100).is_err());
    assert!(parse_range_header("bytes=0-1, 2-3", 100).is_err());
    assert!(parse_range_header("items=0-5", 100).is_err());
}

#[test]
fn persistent_state_roundtrip_and_validation() {
    let dir = make_temp_dir("state");
    let mut s = AppPersistentState::default();
    assert_eq!(s.add_profile("Salon TV").unwrap(), "Salon TV");
    assert!(s.add_profile("bad/name!").is_err());
    assert!(s.update_progress("Salon TV", "deadbeef01020304", 120.5, 600.0).is_ok());
    assert!(s.update_progress("Unknown", "deadbeef01020304", 10.0, 100.0).is_err());
    s.save(&dir).unwrap();

    let loaded = AppPersistentState::load(&dir);
    assert!(loaded.profiles.contains(&"Salon TV".to_string()));
    assert_eq!(
        loaded.progress["Salon TV::deadbeef01020304"].position,
        120.5
    );
    let _ = fs::remove_dir_all(&dir);
}

async fn raw_http_request_bytes(addr: SocketAddr, req: &[u8]) -> (String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream.write_all(req).await.unwrap();
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await.unwrap();
    let split = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| {
            panic!(
                "missing HTTP header terminator; raw={:?}",
                String::from_utf8_lossy(&buf)
            )
        });
    let head = String::from_utf8_lossy(&buf[..split]).to_string();
    let body = buf[split + 4..].to_vec();
    (head, body)
}

async fn raw_http_request(addr: SocketAddr, req: &str) -> (String, Vec<u8>) {
    raw_http_request_bytes(addr, req.as_bytes()).await
}

#[test]
fn loopback_ip_and_branding_validation() {
    for addr in ["127.0.0.1", "127.0.0.42", "::1", "::ffff:127.0.0.1"] {
        assert!(is_loopback_ip(addr.parse().unwrap()), "expected loopback: {addr}");
    }
    for addr in ["192.168.1.50", "10.0.0.1", "8.8.8.8", "::ffff:192.168.1.2"] {
        assert!(!is_loopback_ip(addr.parse().unwrap()), "expected non-loopback: {addr}");
    }

    assert_eq!(validate_hex_color("#E50914").unwrap(), "#e50914");
    assert!(validate_hex_color("red; background:url(x)").is_err());
    assert!(validate_hex_color("#123").is_err());

    let malicious = BrandingConfig {
        accent_color: "#fff; } body { display:none".to_string(),
        bg_color: "invalid".to_string(),
        ..Default::default()
    };
    let css = branding_theme_css(&malicious);
    assert!(css.contains("--accent: #e50914;"));
    assert!(css.contains("--bg: #0b0c10;"));
    assert!(!css.contains("display:none"));

    for anim in ["cinema", "zoom", "pulse", "slide", "none"] {
        assert_eq!(validate_splash_animation(anim).unwrap(), anim);
    }
    assert!(validate_splash_animation("bounce; alert(1)").is_err());
}

#[test]
fn detect_image_magic_strict() {
    assert_eq!(detect_image_magic(&[0xFF, 0xD8, 0xFF, 0xE0]).unwrap(), ("jpg", "image/jpeg"));
    let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00];
    assert_eq!(detect_image_magic(&png).unwrap(), ("png", "image/png"));
    assert_eq!(detect_image_magic(b"RIFF\x10\x00\x00\x00WEBP").unwrap(), ("webp", "image/webp"));

    assert!(detect_image_magic(b"MZ\x90\x00exe").is_err());
    assert!(detect_image_magic(b"<svg onload=alert(1)>").is_err());
    assert!(detect_image_magic(b"<script>alert(1)</script>").is_err());
    assert!(detect_image_magic(b"").is_err());
}

#[tokio::test]
async fn end_to_end_http_security_streaming_subtitles_and_pin() {
    let root = make_temp_dir("e2e");
    let media_dir = root.join("media");
    let data_dir = root.join("data");
    fs::create_dir_all(media_dir.join("Filmler")).unwrap();

    // Valid MP4 + malicious fake MP4 + XSS subtitle
    let mp4_data = minimal_mp4_bytes();
    fs::write(media_dir.join("Filmler").join("Demo.2026.mp4"), &mp4_data).unwrap();
    fs::write(
        media_dir.join("Filmler").join("Demo.2026.tr.srt"),
        "1\n00:00:00,500 --> 00:00:02,000\n<i>Selam</i><script>alert(1)</script>\n",
    )
    .unwrap();
    fs::write(
        media_dir.join("Filmler").join("virus.mp4"),
        b"MZ\x90\x00disguised_exe",
    )
    .unwrap();
    fs::write(
        media_dir.join("autorun.inf"),
        b"[autorun]\nopen=payload.exe\n",
    )
    .unwrap();
    fs::write(
        media_dir.join("payload.exe"),
        b"MZ\x90\x00usb_malware",
    )
    .unwrap();
    fs::write(
        media_dir.join("shortcut.lnk"),
        b"fake_lnk_shortcut",
    )
    .unwrap();

    let cfg = Config {
        host: "127.0.0.1".to_string(),
        port: 0,
        media_dir,
        data_dir,
        pin: Some("4321".to_string()),
        ..Config::default()
    };
    let state = init_app_state(cfg).unwrap();
    let app = build_app(state);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });

    // 1) Index has strict security headers.
    let (head, body) = raw_http_request(
        addr,
        "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(head.starts_with("HTTP/1.1 200 OK"), "unexpected head: {head}");
    let head_lower = head.to_lowercase();
    assert!(head_lower.contains("content-security-policy:"));
    assert!(head_lower.contains("x-content-type-options: nosniff"));
    assert!(head_lower.contains("x-frame-options: deny"));
    assert!(head_lower.contains("x-download-options: noopen"));
    assert!(head_lower.contains("x-permitted-cross-domain-policies: none"));
    let html = String::from_utf8_lossy(&body);
    assert!(html.contains("MOVIESERVER"));
    assert!(html.contains("id=\"lang-overlay\""));
    assert!(html.contains("id=\"lang-select\""));
    assert!(html.contains("src=\"/assets/i18n.js\""));
    assert!(html.contains("id=\"studio-qr-img\""));
    assert!(html.contains("id=\"transcode-seek-bar\""));

    // 2) Protected API returns 401 before PIN login.
    let (unauth_head, _) = raw_http_request(
        addr,
        "GET /api/library HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(unauth_head.starts_with("HTTP/1.1 401"), "got: {unauth_head}");

    // 3) Login with valid PIN and extract cookie.
    let login_body = r#"{"pin":"4321"}"#;
    let login_req = format!(
        "POST /api/auth/login HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        login_body.len(),
        login_body
    );
    let (login_head, _) = raw_http_request(addr, &login_req).await;
    assert!(login_head.starts_with("HTTP/1.1 200"), "got: {login_head}");
    let cookie_line = login_head
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("set-cookie:"))
        .expect("missing set-cookie");
    let cookie = cookie_line
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    assert!(login_head.to_ascii_lowercase().contains("httponly"));
    assert!(login_head.to_ascii_lowercase().contains("samesite=strict"));

    // 4) Library contains only the valid MP4, rejecting disguised virus.mp4.
    let lib_req = format!(
        "GET /api/library HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"
    );
    let (lib_head, lib_body) = raw_http_request(addr, &lib_req).await;
    assert!(lib_head.starts_with("HTTP/1.1 200"));
    let lib_json: serde_json::Value = serde_json::from_slice(&lib_body).unwrap();
    let movies = lib_json["movies"].as_array().unwrap();
    assert_eq!(movies.len(), 1);
    assert_eq!(movies[0]["title"], "Demo");
    assert_eq!(lib_json["rejected_count"], 1);
    assert_eq!(lib_json["suspicious_count"], 4);
    assert!(lib_json.get("suspicious_files").is_none());
    let media_id = movies[0]["id"].as_str().unwrap();

    // 5) Direct navigation download attempt is blocked (403); <video> Range request returns 206 + no-store.
    let direct_dl_req = format!(
        "GET /api/stream/{media_id} HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nSec-Fetch-Dest: document\r\nConnection: close\r\n\r\n"
    );
    let (dl_head, _) = raw_http_request(addr, &direct_dl_req).await;
    assert!(dl_head.starts_with("HTTP/1.1 403"), "expected 403, got: {dl_head}");

    let stream_req = format!(
        "GET /api/stream/{media_id} HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nSec-Fetch-Dest: video\r\nRange: bytes=0-7\r\nConnection: close\r\n\r\n"
    );
    let (stream_head, stream_body) = raw_http_request(addr, &stream_req).await;
    assert!(stream_head.starts_with("HTTP/1.1 206"), "got: {stream_head}");
    assert!(stream_head.to_ascii_lowercase().contains("content-range: bytes 0-7/"));
    assert!(stream_head.to_ascii_lowercase().contains("cache-control: no-store"));
    assert_eq!(stream_body, &mp4_data[..8]);

    // 6) Subtitle endpoint returns sanitized WebVTT.
    let sub_req = format!(
        "GET /api/subtitle/{media_id}/0 HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"
    );
    let (sub_head, sub_body) = raw_http_request(addr, &sub_req).await;
    assert!(sub_head.starts_with("HTTP/1.1 200"));
    let vtt = String::from_utf8_lossy(&sub_body);
    assert!(vtt.contains("WEBVTT"));
    assert!(vtt.contains("<i>Selam</i>"));
    assert!(!vtt.to_lowercase().contains("script"));

    // 7) Branding & theme CSS work BEFORE PIN login (for splash screen).
    let (brand_head, _) = raw_http_request(
        addr,
        "GET /api/branding HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(brand_head.starts_with("HTTP/1.1 200"), "got: {brand_head}");

    let (css_head, css_body) = raw_http_request(
        addr,
        "GET /api/branding/theme.css HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(css_head.starts_with("HTTP/1.1 200"));
    assert!(String::from_utf8_lossy(&css_body).contains("--accent: #e50914;"));

    // 8) Admin studio endpoints work from loopback: update branding, reject fake poster, upload valid PNG & edit metadata.
    let brand_update = r##"{"app_name":"Aile Sinemasi","tagline":"Hos Geldiniz","accent_color":"#2563eb","splash_duration_ms":1500,"splash_animation":"zoom"}"##;
    let brand_post = format!(
        "POST /api/admin/branding HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        brand_update.len(),
        brand_update
    );
    let (bp_head, _) = raw_http_request(addr, &brand_post).await;
    assert!(bp_head.starts_with("HTTP/1.1 200"), "got: {bp_head}");

    let (_, brand_after_body) = raw_http_request(
        addr,
        "GET /api/branding HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    let brand_after: serde_json::Value = serde_json::from_slice(&brand_after_body).unwrap();
    assert_eq!(brand_after["splash_animation"], "zoom");

    let (_, updated_css) = raw_http_request(
        addr,
        "GET /api/branding/theme.css HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(String::from_utf8_lossy(&updated_css).contains("--accent: #2563eb;"));

    // Fake EXE uploaded as poster must be rejected.
    let fake_exe = b"MZ\x90\x00disguised_poster";
    let mut bad_req = format!(
        "POST /api/admin/media/{media_id}/poster HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        fake_exe.len()
    )
    .into_bytes();
    bad_req.extend_from_slice(fake_exe);
    let (bad_head, _) = raw_http_request_bytes(addr, &bad_req).await;
    assert!(bad_head.starts_with("HTTP/1.1 400"), "expected 400, got: {bad_head}");

    // Valid PNG splash image & poster upload succeed.
    let valid_png: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D];
    let mut splash_req = format!(
        "POST /api/admin/branding/image/splash HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        valid_png.len()
    )
    .into_bytes();
    splash_req.extend_from_slice(valid_png);
    let (sp_head, _) = raw_http_request_bytes(addr, &splash_req).await;
    assert!(sp_head.starts_with("HTTP/1.1 200"), "got: {sp_head}");

    // Upload custom logo and confirm /favicon.ico serves it.
    let mut logo_req = format!(
        "POST /api/admin/branding/image/logo HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        valid_png.len()
    )
    .into_bytes();
    logo_req.extend_from_slice(valid_png);
    let (lg_head, _) = raw_http_request_bytes(addr, &logo_req).await;
    assert!(lg_head.starts_with("HTTP/1.1 200"), "got: {lg_head}");

    let (fav_head, fav_body) = raw_http_request(
        addr,
        "GET /favicon.ico HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(fav_head.starts_with("HTTP/1.1 200"), "got: {fav_head}");
    assert!(fav_head.to_ascii_lowercase().contains("content-type: image/png"));
    assert_eq!(fav_body, valid_png);

    let mut poster_req = format!(
        "POST /api/admin/media/{media_id}/poster HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        valid_png.len()
    )
    .into_bytes();
    poster_req.extend_from_slice(valid_png);
    let (po_head, _) = raw_http_request_bytes(addr, &poster_req).await;
    assert!(po_head.starts_with("HTTP/1.1 200"), "got: {po_head}");

    let (gp_head, gp_body) = raw_http_request(
        addr,
        &format!("GET /api/poster/{media_id} HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"),
    )
    .await;
    assert!(gp_head.starts_with("HTTP/1.1 200"), "got: {gp_head}");
    assert_eq!(gp_body, valid_png);

    // Update metadata (title, tags, description) and confirm /api/library reflects it.
    let meta_body = r#"{"title":"Özel Başlık","year":2025,"category":"movie","tags":["Aile","Favori"],"description":"Harika film"}"#;
    let meta_req = format!(
        "POST /api/admin/media/{media_id} HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        meta_body.len(),
        meta_body
    );
    let (mp_head, _) = raw_http_request(addr, &meta_req).await;
    assert!(mp_head.starts_with("HTTP/1.1 200"), "got: {mp_head}");

    let (_, lib2_body) = raw_http_request(addr, &lib_req).await;
    let lib2_json: serde_json::Value = serde_json::from_slice(&lib2_body).unwrap();
    assert_eq!(lib2_json["movies"][0]["title"], "Özel Başlık");
    assert_eq!(lib2_json["movies"][0]["description"], "Harika film");
    assert_eq!(lib2_json["tags"].as_array().unwrap().len(), 2);

    // 9) Host-only /api/admin/security-status reports USB/suspicious files and firewall rules.
    let (sec_head, sec_body) = raw_http_request(
        addr,
        &format!("GET /api/admin/security-status HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"),
    )
    .await;
    assert!(sec_head.starts_with("HTTP/1.1 200"), "got: {sec_head}");
    let sec_json: serde_json::Value = serde_json::from_slice(&sec_body).unwrap();
    assert_eq!(sec_json["suspicious_count"], 4);
    let names: Vec<String> = sec_json["suspicious_files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap().to_string())
        .collect();
    assert!(names.iter().any(|n| n.ends_with("autorun.inf")));
    assert!(names.iter().any(|n| n.ends_with("payload.exe")));
    assert!(names.iter().any(|n| n.ends_with("shortcut.lnk")));
    assert!(names.iter().any(|n| n.ends_with("virus.mp4")));
    let rules_str = sec_json["firewall_rules"].as_str().unwrap();
    assert!(rules_str.contains("NoDriveTypeAutoRun"));
    assert!(rules_str.contains("MovieServer-Block-Outbound-LAN-192"));

    // 10) v0.3.0 endpoints: QR SVG, transcode document-block, progress 404, media-dirs validation, parental rules, dynamic PIN.
    let (qr_head, qr_body) = raw_http_request(
        addr,
        &format!("GET /api/qr.svg HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"),
    )
    .await;
    assert!(qr_head.starts_with("HTTP/1.1 200"), "got: {qr_head}");
    assert!(qr_head.to_ascii_lowercase().contains("content-type: image/svg+xml"));
    assert!(String::from_utf8_lossy(&qr_body).contains("<svg"));

    let (tr_dl_head, _) = raw_http_request(
        addr,
        &format!("GET /api/transcode/{media_id} HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nSec-Fetch-Dest: document\r\nConnection: close\r\n\r\n"),
    )
    .await;
    assert!(tr_dl_head.starts_with("HTTP/1.1 403"), "expected 403, got: {tr_dl_head}");

    let bad_prog = r#"{"profile":"Ev","media_id":"doesnotexist0000","position":12.0,"duration":100.0}"#;
    let (pr_head, _) = raw_http_request(
        addr,
        &format!("POST /api/progress HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", bad_prog.len(), bad_prog),
    )
    .await;
    assert!(pr_head.starts_with("HTTP/1.1 404"), "expected 404, got: {pr_head}");

    let bad_dir = r#"{"action":"add","path":"Z:\\nonexistent_typo_folder_xyz"}"#;
    let (md_head, _) = raw_http_request(
        addr,
        &format!("POST /api/admin/media-dirs HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", bad_dir.len(), bad_dir),
    )
    .await;
    assert!(md_head.starts_with("HTTP/1.1 400"), "expected 400, got: {md_head}");

    let rule_body = r#"{"profile":"Ev","blocked_tags":["Korku","+18"]}"#;
    let (rl_head, rl_body) = raw_http_request(
        addr,
        &format!("POST /api/admin/profile-rules HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", rule_body.len(), rule_body),
    )
    .await;
    assert!(rl_head.starts_with("HTTP/1.1 200"), "got: {rl_head}");
    let rl_json: serde_json::Value = serde_json::from_slice(&rl_body).unwrap();
    assert_eq!(rl_json["blocked_tags"].as_array().unwrap().len(), 2);

    // Disable PIN dynamically and confirm /api/library becomes accessible without cookie.
    let pin_off = r#"{"pin":""}"#;
    let (po_off_head, _) = raw_http_request(
        addr,
        &format!("POST /api/admin/pin HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {cookie}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", pin_off.len(), pin_off),
    )
    .await;
    assert!(po_off_head.starts_with("HTTP/1.1 200"), "got: {po_off_head}");
    let (lib_open_head, _) = raw_http_request(
        addr,
        "GET /api/library HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(lib_open_head.starts_with("HTTP/1.1 200"), "expected 200 after disabling PIN, got: {lib_open_head}");

    // Re-enable PIN dynamically and confirm unauthenticated /api/library is blocked again.
    let pin_on = r#"{"pin":"9876"}"#;
    let (po_on_head, _) = raw_http_request(
        addr,
        &format!("POST /api/admin/pin HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", pin_on.len(), pin_on),
    )
    .await;
    assert!(po_on_head.starts_with("HTTP/1.1 200"), "got: {po_on_head}");
    let (lib_locked_head, _) = raw_http_request(
        addr,
        "GET /api/library HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(lib_locked_head.starts_with("HTTP/1.1 401"), "expected 401 after enabling PIN, got: {lib_locked_head}");

    server.abort();
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn qr_svg_utf16_subtitles_numeric_dialog_and_rate_limiter() {
    // 1) Pure-Rust QR code SVG
    let svg = render_qr_svg("http://192.168.1.10:8080").unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("viewBox="));
    assert!(svg.contains("<path"));
    assert!(render_qr_svg(&"x".repeat(90)).is_err());

    // 2) UTF-16LE SRT with BOM and numeric dialog line ("1984")
    let dir = make_temp_dir("utf16sub");
    let sub_path = dir.join("num.en.srt");
    let text = "1\r\n00:00:01,000 --> 00:00:03,000\r\n1984\r\n\r\n2\r\n00:00:04,000 --> 00:00:06,000\r\nHello\r\n";
    let mut bytes = vec![0xFFu8, 0xFEu8];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    fs::write(&sub_path, bytes).unwrap();
    let vtt = load_sanitized_vtt(&sub_path).unwrap();
    assert!(vtt.contains("1984"), "numeric dialog line should be preserved: {vtt}");
    assert!(vtt.contains("Hello"));
    assert!(!vtt.contains("\n1\n"));

    // 3) Directory fingerprint changes when a file is added
    let fp1 = compute_dirs_fingerprint(&[dir.clone()]);
    fs::write(dir.join("new.mp4"), b"dummy").unwrap();
    let fp2 = compute_dirs_fingerprint(&[dir.clone()]);
    assert_ne!(fp1, fp2);

    // 4) RateLimiter caps
    let rl = RateLimiter::new();
    let ip: IpAddr = "192.168.1.55".parse().unwrap();
    for _ in 0..10 {
        assert!(rl.allow_login(ip));
    }
    assert!(!rl.allow_login(ip));
    for _ in 0..300 {
        assert!(rl.allow_general(ip));
    }
    assert!(!rl.allow_general(ip));

    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn non_loopback_peer_blocked_from_admin_and_rescan() {
    let root = make_temp_dir("lan_block");
    let media_dir = root.join("media");
    let data_dir = root.join("data");
    fs::create_dir_all(&media_dir).unwrap();

    let cfg = Config {
        host: "127.0.0.1".to_string(),
        port: 0,
        media_dir,
        data_dir,
        ..Config::default()
    };
    let state = init_app_state(cfg).unwrap();
    let app = build_app(state).layer(axum::middleware::from_fn(
        |mut req: axum::extract::Request, next: axum::middleware::Next| async move {
            req.extensions_mut()
                .insert(axum::extract::ConnectInfo(SocketAddr::from((
                    [192, 168, 1, 50],
                    44444,
                ))));
            next.run(req).await
        },
    ));

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, app.into_make_service()).await.unwrap();
    });

    let (adm_head, _) = raw_http_request(
        addr,
        "GET /api/admin/settings HTTP/1.1\r\nHost: 192.168.1.10\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(adm_head.starts_with("HTTP/1.1 403"), "expected 403 on admin, got: {adm_head}");

    let (rescan_head, _) = raw_http_request(
        addr,
        "POST /api/rescan HTTP/1.1\r\nHost: 192.168.1.10\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(rescan_head.starts_with("HTTP/1.1 403"), "expected 403 on rescan, got: {rescan_head}");

    server.abort();
    let _ = fs::remove_dir_all(&root);
}
