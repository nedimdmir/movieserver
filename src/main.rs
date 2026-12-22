use movieserver::config::{firewall_rules_text, help_text, parse_args_from, CliAction};
use movieserver::library::scan_library;
use movieserver::security::compute_self_sha256;
use movieserver::{build_app, init_app_state};
use std::net::SocketAddr;
use std::time::Duration;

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

    let cfg = match action {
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

    let state = match init_app_state(cfg.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Baslatma hatasi: {e}");
            std::process::exit(1);
        }
    };

    // Periodic background library rescan.
    let rescan_state = state.clone();
    let rescan_secs = cfg.rescan_interval_secs;
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(rescan_secs));
        interval.tick().await; // skip immediate first tick (already scanned)
        loop {
            interval.tick().await;
            let root = rescan_state.canonical_media_dir.clone();
            if let Ok(new_lib) = tokio::task::spawn_blocking(move || scan_library(&root)).await {
                *rescan_state.library.write().await = new_lib;
            }
        }
    });

    let bind_addr = format!("{}:{}", cfg.host, cfg.port);
    let listener = match tokio::net::TcpListener::bind(&bind_addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Port dinlenemedi ({bind_addr}): {e}");
            std::process::exit(1);
        }
    };

    let lib = state.library.read().await;
    println!("============================================================");
    println!("  MovieServer v{} hazir!", env!("CARGO_PKG_VERSION"));
    println!("============================================================");
    println!("  Ev Agi (TV/Tel/PC): {}", state.lan_url);
    println!("  Bu Bilgisayar     : http://127.0.0.1:{}", cfg.port);
    println!(
        "  Medya Klasoru     : {}",
        state.canonical_media_dir.display()
    );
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
    println!("  Guvenlik duvar kurallari: movieserver --print-firewall-rules");
    println!("  Durdurmak icin Ctrl+C");
    println!("============================================================");
    drop(lib);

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
