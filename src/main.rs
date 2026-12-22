use std::net::TcpListener;
use std::process::exit;
use std::sync::Arc;
use std::time::Duration;

mod audio;
mod config;
mod gui;
mod installer;
mod lyrics;
mod lyrics_sync;
mod media;
mod model;
mod server;
mod state;
mod tunnel;
mod util;
mod video;
mod youtube;
mod youtube_auth;

use audio::AudioHost;
use config::Config;
use gui::RustokeApp;
use state::{Cmd, Shared};
use tokio::sync::mpsc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        println!("{}", config::help_text());
        return;
    }
    let result = Config::parse_args(args)
        .map_err(|msg| (2, msg))
        .and_then(|cfg| run(cfg).map_err(|msg| (1, msg)));
    if let Err((code, msg)) = result {
        eprintln!("{msg}");
        exit(code);
    }
}

fn run(cfg: Config) -> Result<(), String> {
    // Ephemeral cache: clear anything left over from previous runs.
    let _ = std::fs::remove_dir_all(&cfg.cache_root);
    std::fs::create_dir_all(&cfg.cache_root).map_err(|e| {
        format!(
            "สร้างโฟลเดอร์แคชชั่วคราว {} ไม่สำเร็จ: {e}",
            cfg.cache_root.display()
        )
    })?;
    // Bind the web server port early so failures are reported clearly.
    let listener = bind_port(cfg.port)?;

    let (engine, audio_host) = audio::init_audio();
    if audio_host.is_null() {
        eprintln!("[audio] {}", audio_host.info);
    }
    let headless = cfg.headless;
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
    let shared = Shared::new(cfg, engine, cmd_tx);

    // Server, tunnel and scheduler run on a dedicated thread so the egui event
    // loop stays on the main thread. Build the runtime first so the shared
    // state always has a handle for background tasks started from the UI.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| format!("เริ่ม tokio runtime ไม่สำเร็จ: {e}"))?;
    shared.set_runtime_handle(runtime.handle().clone());
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let services = run_services(shared.clone(), listener, cmd_rx);
    let runtime_thread = std::thread::Builder::new()
        .name("rustoke-runtime".to_string())
        .spawn(move || {
            runtime.block_on(services);
            // Do not wait for a song that is still being decoded.
            runtime.shutdown_timeout(Duration::from_millis(500));
            let _ = done_tx.send(());
        })
        .expect("spawn runtime thread");

    if headless {
        print_headless_info(&shared);
        let _ = done_rx.recv();
        shared.cleanup_cache_root();
        let _ = runtime_thread.join();
        return Ok(());
    }

    let result = run_window(shared.clone(), audio_host);
    shared.request_shutdown();
    shared.cleanup_cache_root();
    let _ = done_rx.recv_timeout(Duration::from_secs(3));
    result.map_err(|e| {
        format!("เปิดหน้าต่าง GUI ไม่สำเร็จ: {e}\nลองรันด้วย --headless เพื่อใช้งานผ่านเว็บอย่างเดียว")
    })
}

fn bind_port(port: u16) -> Result<TcpListener, String> {
    let listener = TcpListener::bind(("0.0.0.0", port)).map_err(|e| {
        format!("ไม่สามารถเปิดพอร์ต {port} ได้: {e}\nลองเปลี่ยนพอร์ตด้วย --port <หมายเลข> หรือ RUSTOKE_PORT")
    })?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("ตั้งค่า TCP listener ไม่สำเร็จ: {e}"))?;
    Ok(listener)
}

/// Run every background service until shutdown is requested.
async fn run_services(
    shared: Arc<Shared>,
    listener: TcpListener,
    commands: mpsc::UnboundedReceiver<Cmd>,
) {
    let listener = match tokio::net::TcpListener::from_std(listener) {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("เตรียม TCP listener ไม่สำเร็จ: {e}");
            shared.request_shutdown();
            return;
        }
    };
    tokio::spawn(server::serve(shared.clone(), listener));
    tokio::spawn(state::dependency_check_task(shared.clone()));
    tokio::spawn(tunnel::tunnel_loop(shared.clone()));
    tokio::spawn(state::director_loop(shared.clone(), commands));
    if shared.config.headless {
        let shared = shared.clone();
        tokio::spawn(async move {
            wait_for_signal().await;
            eprintln!("\n[rustoke] กำลังปิด...");
            shared.request_shutdown();
        });
    }
    shared.shutdown.cancelled().await;
    // Give child processes and open connections a moment to stop.
    tokio::time::sleep(Duration::from_millis(350)).await;
}

fn print_headless_info(shared: &Shared) {
    println!("Rustoke (headless) — กด Ctrl+C เพื่อปิด");
    println!("Local : http://127.0.0.1:{}/", shared.config.port);
    println!("LAN   : {}", shared.local_url);
    if shared.config.no_tunnel {
        println!("Tunnel: ปิดใช้งาน (--no-tunnel)");
    } else {
        println!("Tunnel: กำลังเชื่อมต่อ Cloudflare Quick Tunnel (URL จะแสดงเมื่อพร้อม)");
    }
}

fn run_window(shared: Arc<Shared>, audio_host: AudioHost) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 840.0])
            .with_min_inner_size([1020.0, 700.0])
            .with_title("Rustoke — คาราโอเกะ")
            // Matches packaging/rustoke.desktop so Linux docks show the right icon.
            .with_app_id("rustoke")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png"))
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "Rustoke",
        options,
        Box::new(move |cc| Ok(Box::new(RustokeApp::new(&cc.egui_ctx, shared, audio_host)))),
    )
}

/// Wait for Ctrl+C (or SIGTERM on Unix).
async fn wait_for_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = term.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}
