use movieserver::config::{firewall_rules_text, help_text, parse_args_from, CliAction};
use movieserver::security::compute_self_sha256;
use movieserver::{build_app, format_lan_url, init_app_state, rescan_now};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn resolve_exe_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.parent().map(Path::to_path_buf)
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".movieserver_write_probe");
    if std::fs::write(&probe, b"").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

async fn bind_listener(
    host: &str,
    start_port: u16,
    explicit: bool,
) -> Result<(tokio::net::TcpListener, u16), String> {
    if explicit {
        let addr = format!("{host}:{start_port}");
        let l = tokio::net::TcpListener::bind(&addr)
            .await
            .map_err(|e| format!("Port dinlenemedi ({addr}): {e}"))?;
        return Ok((l, start_port));
    }

    for port in start_port..=start_port.saturating_add(19) {
        let addr = format!("{host}:{port}");
        if let Ok(l) = tokio::net::TcpListener::bind(&addr).await {
            return Ok((l, port));
        }
    }
    Err(format!(
        "{start_port}-{} araliginda uygun port bulunamadi",
        start_port.saturating_add(19)
    ))
}

#[tokio::main]
async fn main() {
    let action = match parse_args_from(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Hata: {e}\n");
            eprintln!("{}", help_text());
            std::process::exit(2);
        }
    };

    let mut cfg = match action {
        CliAction::Help => {
            println!("{}", help_text());
            return;
        }
        CliAction::Version => {
            let hash = compute_self_sha256().unwrap_or_else(|| "unavailable".to_string());
            println!("movieserver {} (sha256: {hash})", env!("CARGO_PKG_VERSION"));
            return;
        }
        CliAction::PrintFirewallRules { port } => {
            println!("{}", firewall_rules_text(port));
            return;
        }
        CliAction::Run(c) => c,
    };

    // Single-click friendly defaults: place media & data next to the executable when writable.
    if let Some(exe_dir) = resolve_exe_dir() {
        if is_dir_writable(&exe_dir) {
            if !cfg.data_dir_explicit {
                cfg.data_dir = exe_dir.join(".movieserver-data");
            }
            if !cfg.media_dir_explicit {
                cfg.media_dir = exe_dir.join("media");
            }
        }
    }

    let (listener, actual_port) = match bind_listener(&cfg.host, cfg.port, cfg.port_explicit).await {
        Ok(res) => res,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    cfg.port = actual_port;

    let state = match init_app_state(cfg.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Baslatma hatasi: {e}");
            std::process::exit(1);
        }
    };

    // Ensure lan_url reflects the actual bound port (important on auto-port fallback).
    let lan_url = format_lan_url(&cfg.host, actual_port);
    *state.lan_url.write().await = lan_url.clone();

    // Periodic background library rescan.
    let rescan_state = state.clone();
    let rescan_secs = cfg.rescan_interval_secs;
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(rescan_secs));
        interval.tick().await;
        loop {
            interval.tick().await;
            let _ = rescan_now(&rescan_state).await;
        }
    });

    let lib = state.library.read().await;
    let media_dir_display = state.canonical_media_dir.read().await.display().to_string();
    println!("============================================================");
    println!("  MovieServer v{} hazir!", env!("CARGO_PKG_VERSION"));
    println!("============================================================");
    println!("  Ev Agi (TV/Tel/PC): {lan_url}");
    println!("  Yonetim Studyosu  : http://127.0.0.1:{actual_port}");
    println!("  Medya Klasoru     : {media_dir_display}");
    println!(
        "  Icerik            : {} film, {} dizi, {} video ({} reddedildi)",
        lib.movies.len(),
        lib.series.len(),
        lib.videos.len(),
        lib.rejected_count
    );
    println!(
        "  FFmpeg Destegi    : {}",
        if state.ffmpeg_available {
            "Aktif (MKV/AVI donusum + kucuk resim)"
        } else {
            "Yok (MP4/WebM dogrudan oynatma)"
        }
    );
    println!(
        "  PIN Korumasi      : {}",
        if state.auth.is_some() {
            "Acik"
        } else {
            "Kapali (--pin ile acabilirsiniz)"
        }
    );
    println!(
        "  LAN Korumasi      : {}",
        if cfg.allow_non_lan {
            "DEVRE DISI (--allow-non-lan)"
        } else {
            "Aktif (yalnizca yerel ag IP'leri)"
        }
    );
    println!("  Binary SHA-256    : {}", state.self_sha256);
    println!("------------------------------------------------------------");
    println!("  Guvenlik duvari kurallari: movieserver --print-firewall-rules");
    println!("  Durdurmak icin Ctrl+C (veya bu pencereyi kapatin)");
    println!("============================================================");
    drop(lib);

    // Automatically open local browser on single-click desktop launches.
    let in_docker = Path::new("/.dockerenv").exists();
    if !cfg.no_open && std::env::var("CI").is_err() && !in_docker {
        let local_url = format!("http://127.0.0.1:{actual_port}/");
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(250)).await;
            open_browser(&local_url);
        });
    }

    let app = build_app(state);
    let serve = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
        println!("\nMovieServer kapatiliyor...");
    });

    if let Err(e) = serve.await {
        eprintln!("Sunucu hatasi: {e}");
        std::process::exit(1);
    }
}
