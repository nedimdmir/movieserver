#![cfg_attr(all(target_os = "windows", feature = "desktop"), windows_subsystem = "windows")]

use movieserver::config::{firewall_rules_text, help_text, parse_args_from, CliAction};
use movieserver::library::compute_dirs_fingerprint;
use movieserver::security::compute_self_sha256;
use movieserver::{build_app, format_lan_url, init_app_state, rescan_now};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[cfg(all(target_os = "windows", feature = "desktop"))]
fn attach_parent_console() {
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(all(target_os = "windows", feature = "desktop")))]
fn attach_parent_console() {}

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

#[cfg_attr(not(feature = "desktop"), allow(dead_code))]
struct ServerReady {
    port: u16,
    app_name: String,
    data_dir: PathBuf,
    state: std::sync::Arc<movieserver::AppState>,
}

fn show_error_dialog(msg: &str) {
    attach_parent_console();
    eprintln!("Baslatma hatasi: {msg}");
    #[cfg(all(target_os = "windows", feature = "desktop"))]
    {
        extern "system" {
            fn MessageBoxW(hwnd: usize, text: *const u16, caption: *const u16, utype: u32) -> i32;
        }
        let text: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
        let caption: Vec<u16> = "MovieServer Hatasi"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            MessageBoxW(0, text.as_ptr(), caption.as_ptr(), 0x10);
        }
    }
}

fn main() {
    let action = match parse_args_from(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            attach_parent_console();
            eprintln!("Hata: {e}\n");
            eprintln!("{}", help_text());
            std::process::exit(2);
        }
    };

    let mut cfg = match action {
        CliAction::Help => {
            attach_parent_console();
            println!("{}", help_text());
            return;
        }
        CliAction::Version => {
            attach_parent_console();
            let hash = compute_self_sha256().unwrap_or_else(|| "unavailable".to_string());
            println!("movieserver {} (sha256: {hash})", env!("CARGO_PKG_VERSION"));
            return;
        }
        CliAction::PrintFirewallRules { port } => {
            attach_parent_console();
            println!("{}", firewall_rules_text(port));
            return;
        }
        CliAction::Run(c) => c,
    };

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

    let in_docker = Path::new("/.dockerenv").exists();
    let use_desktop =
        cfg!(feature = "desktop") && !cfg.headless && std::env::var("CI").is_err() && !in_docker;

    if !use_desktop {
        attach_parent_console();
    }

    let (ready_tx, ready_rx) = mpsc::channel::<Result<ServerReady, String>>();
    let (done_tx, done_rx) = mpsc::channel::<()>();
    #[cfg_attr(not(feature = "desktop"), allow(unused_variables))]
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    let server_thread = std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(r) => r,
            Err(e) => {
                let _ = ready_tx.send(Err(format!("Tokio runtime hatasi: {e}")));
                return;
            }
        };

        rt.block_on(async move {
            let (listener, actual_port) =
                match bind_listener(&cfg.host, cfg.port, cfg.port_explicit).await {
                    Ok(res) => res,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        return;
                    }
                };
            cfg.port = actual_port;

            let state = match init_app_state(cfg.clone()) {
                Ok(s) => s,
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                    return;
                }
            };

            let lan_url = format_lan_url(&cfg.host, actual_port);
            *state.lan_url.write().await = lan_url.clone();

            let app_name = state.settings.read().await.branding.app_name.clone();
            let data_dir = state.config.data_dir.clone();

            // Fast directory fingerprint watcher (detects added files / USB drives within 5s) + periodic fallback.
            let watch_state = state.clone();
            let fallback_interval = Duration::from_secs(cfg.rescan_interval_secs);
            let initial_roots = watch_state.canonical_media_dirs.read().await.clone();
            tokio::spawn(async move {
                let mut last_fp =
                    tokio::task::spawn_blocking(move || compute_dirs_fingerprint(&initial_roots))
                        .await
                        .unwrap_or(0);
                let mut last_full = Instant::now();
                let mut tick = tokio::time::interval(Duration::from_secs(5));
                tick.tick().await;
                loop {
                    tick.tick().await;
                    let roots = watch_state.canonical_media_dirs.read().await.clone();
                    let fp = tokio::task::spawn_blocking(move || compute_dirs_fingerprint(&roots))
                        .await
                        .unwrap_or(last_fp);
                    if fp != last_fp || last_full.elapsed() >= fallback_interval {
                        last_fp = fp;
                        last_full = Instant::now();
                        let _ = rescan_now(&watch_state).await;
                    }
                }
            });

            if !use_desktop {
                let lib = state.library.read().await;
                let dirs: Vec<String> = state
                    .canonical_media_dirs
                    .read()
                    .await
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect();
                println!("============================================================");
                println!("  MovieServer v{} hazir!", env!("CARGO_PKG_VERSION"));
                println!("============================================================");
                println!("  Ev Agi (TV/Tel/PC): {lan_url}");
                println!("  Yonetim Studyosu  : http://127.0.0.1:{actual_port}");
                println!("  Medya Klasorleri  : {}", dirs.join(", "));
                println!(
                    "  Icerik            : {} film, {} dizi, {} video ({} reddedildi)",
                    lib.movies.len(),
                    lib.series.len(),
                    lib.videos.len(),
                    lib.rejected_count
                );
                println!("  Binary SHA-256    : {}", state.self_sha256);
                println!("  Durdurmak icin Ctrl+C");
                println!("============================================================");
            }

            let _ = ready_tx.send(Ok(ServerReady {
                port: actual_port,
                app_name,
                data_dir,
                state: state.clone(),
            }));

            let app = build_app(state.clone());
            let serve = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(async move {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = shutdown_rx => {}
                }
            });

            if let Err(e) = serve.await {
                eprintln!("Sunucu hatasi: {e}");
            }
            state.kill_all_children();
            let _ = done_tx.send(());
        });
    });

    #[cfg_attr(not(feature = "desktop"), allow(unused_variables))]
    let ready = match ready_rx.recv() {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            show_error_dialog(&e);
            std::process::exit(1);
        }
        Err(_) => {
            show_error_dialog("Sunucu baslatilamadi");
            std::process::exit(1);
        }
    };

    if !use_desktop {
        let _ = server_thread.join();
        return;
    }

    #[cfg(feature = "desktop")]
    {
        if let Err(e) = run_desktop_window(ready, shutdown_tx, done_rx) {
            show_error_dialog(&format!("Uygulama penceresi acilamadi: {e}"));
            std::process::exit(1);
        }
        let _ = server_thread.join();
    }
    #[cfg(not(feature = "desktop"))]
    let _ = done_rx;
}

#[cfg(feature = "desktop")]
#[derive(Debug)]
enum UserEvent {
    SetTitle(String),
}

#[cfg(feature = "desktop")]
fn run_desktop_window(
    ready: ServerReady,
    shutdown_tx: tokio::sync::oneshot::Sender<()>,
    done_rx: mpsc::Receiver<()>,
) -> Result<(), String> {
    use std::sync::Arc;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::window::{Icon, WindowBuilder};
    use wry::{WebContext, WebViewBuilder};

    const ICON_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");
    let icon = Icon::from_rgba(ICON_RGBA.to_vec(), 64, 64).ok();

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // Wire live window title updates when user renames the app in Admin Studio.
    if let Ok(mut slot) = ready.state.on_title_change.try_write() {
        *slot = Some(Arc::new(move |title: String| {
            let _ = proxy.send_event(UserEvent::SetTitle(title));
        }));
    }

    let window = WindowBuilder::new()
        .with_title(&ready.app_name)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(820.0, 560.0))
        .with_window_icon(icon)
        .build(&event_loop)
        .map_err(|e| e.to_string())?;

    let webview_dir = ready.data_dir.join("webview");
    let _ = std::fs::create_dir_all(&webview_dir);
    let mut web_context = WebContext::new(Some(webview_dir));

    let url = format!("http://127.0.0.1:{}/", ready.port);
    let allowed_origin = url.clone();
    let builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url(&url)
        .with_navigation_handler(move |uri| uri.starts_with(&allowed_origin))
        .with_download_started_handler(|_, _| false)
        .with_devtools(cfg!(debug_assertions));

    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window).map_err(|e| e.to_string())?;

    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window
            .default_vbox()
            .ok_or_else(|| "GTK container unavailable".to_string())?;
        builder.build_gtk(vbox).map_err(|e| e.to_string())?
    };

    let state = ready.state;
    let mut webview = Some(webview);
    let mut shutdown_tx = Some(shutdown_tx);
    let mut done_rx = Some(done_rx);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::SetTitle(title)) => {
                window.set_title(&title);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let _ = webview.take();
                state.kill_all_children();
                if let Some(tx) = shutdown_tx.take() {
                    let _ = tx.send(());
                }
                if let Some(rx) = done_rx.take() {
                    let _ = rx.recv_timeout(Duration::from_millis(300));
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::LoopDestroyed => {
                state.kill_all_children();
                std::process::exit(0);
            }
            _ => {}
        }
    });
}
