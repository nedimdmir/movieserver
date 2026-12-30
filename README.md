<div align="center">
  <img src="assets/logo.png" width="110" alt="MovieServer Logo">
  <h1>MovieServer</h1>
  <p><strong>Self-hosted, Netflix-style home media server &amp; native desktop app built in Rust — single executable for Windows, macOS &amp; Linux.</strong></p>
  <p>
    <a href="https://github.com/nedimdmir/movieserver/releases/latest"><img src="https://img.shields.io/github/v/release/nedimdmir/movieserver?style=flat-square&color=e50914" alt="Latest Release"></a>
    <a href="https://github.com/nedimdmir/movieserver/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/nedimdmir/movieserver/ci.yml?branch=main&style=flat-square" alt="CI"></a>
    <a href="LICENSE"><img src="https://img.shields.io/github/license/nedimdmir/movieserver?style=flat-square" alt="MIT License"></a>
    <img src="https://img.shields.io/badge/Rust-Single%20Binary-orange?style=flat-square&logo=rust" alt="Rust">
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-blue?style=flat-square" alt="Platforms">
  </p>
  <p>
    <a href="https://github.com/nedimdmir/movieserver/releases/latest"><strong>⬇️ Download</strong></a> &bull;
    <a href="README.tr.md">🇹🇷 Türkçe Dokümantasyon</a> &bull;
    <a href="SECURITY.md">🛡️ Security Guide</a>
  </p>
</div>

---

**MovieServer** is an ultra-lightweight, privacy-first **self-hosted home media server** and **offline Plex / Jellyfin alternative** written in **Rust**. Drop your movies, TV shows, and personal videos into a folder and stream them over your local Wi-Fi/LAN in a **Netflix-style browser UI** on any **Smart TV, phone, tablet, or PC** — with zero accounts, zero cloud telemetry, and zero installation.

## Download Single Executable

No installers, no databases, no external assets. Everything (logo, icons, web UI, desktop window, and security shield) is embedded inside one standalone binary:

| Platform | Binary | Notes |
|---|---|---|
| **Windows (x64)** | [`movieserver-windows-x86_64.exe`](https://github.com/nedimdmir/movieserver/releases/latest) | Static CRT, zero CMD window, embedded icon, WebView2 desktop app |
| **macOS (Apple Silicon)** | [`movieserver-macos-arm64`](https://github.com/nedimdmir/movieserver/releases/latest) / `.app.zip` | Native WKWebView desktop window (M1–M4) |
| **macOS (Intel x64)** | [`movieserver-macos-x86_64`](https://github.com/nedimdmir/movieserver/releases/latest) / `.app.zip` | Native WKWebView desktop window |
| **Linux (x64)** | [`movieserver-linux-x86_64`](https://github.com/nedimdmir/movieserver/releases/latest) / `-desktop.tar.gz` | Native WebKitGTK desktop window (or build `--no-default-features` for headless) |

Verify downloads against `SHA256SUMS.txt` on each release page.

## Key Features

- **One-Click Native Desktop App:** Double-click and go — no terminal window or external browser opens on your host PC. Window title updates live with your custom branding, and closing cleanly terminates the HTTP server, WebView, and every active `ffmpeg` child process.
- **First-Launch Language Selector:** Choose between **Turkish, English, German, French, and Spanish** on first launch in both the desktop app and every connected browser (saved per device).
- **Netflix-Style & Smart TV UI:** Hero spotlight, Continue Watching, Movies/Series/Videos carousels, tag filtering, instant search, multi-profile watch progress, parental tag rules, and full D-Pad / arrow-key remote navigation.
- **Host-Only Admin Studio (`localhost` only):**
  - **Connection, QR & Multi-Folder Picker:** Big copyable LAN URL plus an **offline pure-Rust QR code** for phones/tablets, and multiple media folders (including removable USB drives) with automatic 5-second change detection.
  - **Metadata, Covers & Tags:** Edit title, year, category, series/season/episode, tags, description, and upload custom JPG/PNG/WebP posters.
  - **Custom Splash & Branding:** Personalize app name, tagline, accent/background colors, logo (also served as `/favicon.ico` to all browsers), splash image, duration, and **splash animation** (`cinema`, `zoom`, `pulse`, `slide`, `none`).
  - **Security, PIN & USB Shield:** Manage household PIN protection & profile parental rules directly in the UI, detect dangerous USB files (`autorun.inf`, `.exe`, `.bat`, `.ps1`, `.lnk`, `.scr`, etc.) by filename without opening them, check Windows outbound LAN firewall status, and copy isolation + USB AutoRun disable commands.
- **View-Only / Anti-Download Hardening:** LAN devices are strictly read-only. Direct navigation download attempts (`Sec-Fetch-Dest: document|iframe|object|embed`) return `403`, streams send `Cache-Control: no-store` and `Content-Disposition: inline`, `<video>` uses `controlsList="nodownload"` + `disablePictureInPicture`, right-click saving is blocked, and desktop WebView downloads are disabled.
- **Fast LAN Streaming & MKV Tracks:** `256 KiB` HTTP Range (`206 Partial Content`) streaming, single-handle async magic-byte verification, zero-clone `Arc<Library>` API responses, plus optional `ffmpeg`/`ffprobe` transmux/transcode with **embedded audio & subtitle track selection** and a **transcode timeline seek bar**.
- **Defense-in-Depth Security:** LAN-only IP allowlist (blocks public IPs by default), strict CSP with zero inline scripts/styles, XSS-sanitized `.srt`/`.vtt` subtitles (UTF-8 & Windows-1254), path traversal & symlink containment, magic-byte validation on every media/image file, optional household PIN, and zero outbound network calls.

## Quick Start

### 1. Desktop (Single Click)
1. Download the binary for your OS from [Releases](https://github.com/nedimdmir/movieserver/releases/latest).
2. Double-click it (`movieserver.exe` / `./movieserver`).
3. Pick your language, open **Studio → Connection & Folder**, select your media folder, and customize posters, tags, logo, or splash screen.
4. Enter the displayed `http://<LAN_IP>:8080` address in any Smart TV, phone, tablet, or PC browser on your home network.

*(Optional folder layout for automatic organization: `media/Movies`, `media/Series/Show/Show.S01E01.mp4`, `media/Videos`.)*

### 2. Docker (Hardened Headless Mode)
```bash
docker build -t movieserver .
docker run -d --name movieserver \
  --read-only \
  --cap-drop ALL \
  --security-opt no-new-privileges \
  -p 8080:8080 \
  -v /path/to/media:/media:ro \
  -v /path/to/data:/data \
  movieserver
```

### 3. Build From Source
```bash
# Desktop app (requires libwebkit2gtk-4.1-dev libgtk-3-dev on Linux)
cargo build --release

# Headless server only (no GUI dependencies)
cargo build --release --no-default-features
```

## CLI Options

| Flag | Default | Description |
|---|---|---|
| `--host <IP>` | `0.0.0.0` | Bind address |
| `--port <PORT>` | `8080` | Server port (auto-tries `8081..=8099` if busy) |
| `--media-dir <PATH>` | `./media` | Movies/series/videos directory |
| `--data-dir <PATH>` | `./.movieserver-data` | Settings, posters, WebView cache, and watch state |
| `--pin <PIN>` | Off | Optional household login PIN (4–32 chars) |
| `--max-transcodes <N>` | `2` | Max concurrent FFmpeg transcode jobs |
| `--max-connections <N>` | `64` | Max concurrent HTTP connections |
| `--rescan-secs <SEC>` | `300` | Automatic library rescan interval |
| `--allow-non-lan` | Off | Allow non-LAN client IPs (not recommended) |
| `--headless` | Off | Run without opening a desktop window |
| `--print-firewall-rules` | — | Print Windows/Linux/macOS isolation & USB AutoRun rules |
| `-V, --version` | — | Print version and binary SHA-256 hash |

## Security Note

No single user-space application can contain malware if an infected host OS executes an untrusted USB payload with user/admin privileges. Read [SECURITY.md](SECURITY.md) for the honest threat model and copy-pasteable OS firewall, USB AutoRun disable, non-admin account, and router VLAN / Guest Wi-Fi isolation steps.

## Contributing & License

Issues and pull requests are welcome! Licensed under the [MIT License](LICENSE).
