use std::process::exit;
use std::time::Duration;

mod audio;
mod config;
mod gui;
mod installer;
mod lyrics;
mod media;
mod model;
mod server;
mod state;
mod tunnel;
mod video;
mod youtube;
mod youtube_auth;

use config::Config;
use state::{Cmd, Shared};
use tokio::sync::mpsc;

fn main() {
    let raw_args: Vec<String> = std::env::args().collect();
    if raw_args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        println!("{}", config::help_text());
        return;
    }
    let cfg = match Config::parse_args(raw_args) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("{msg}");
            exit(2);
        }
    };

    // Ephemeral cache: clear anything left over from previous runs.
    let _ = std::fs::remove_dir_all(&cfg.cache_root);
    if let Err(e) = std::fs::create_dir_all(&cfg.cache_root) {
        eprintln!(
            "สร้างโฟลเดอร์แคชชั่วคราว {} ไม่สำเร็จ: {e}",
            cfg.cache_root.display()
        );
        exit(1);
    }

    // Bind the web server port early so failures are reported clearly.
    let std_listener = match std::net::TcpListener::bind(("0.0.0.0", cfg.port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!(
                "ไม่สามารถเปิดพอร์ต {} ได้: {e}\nลองเปลี่ยนพอร์ตด้วย --port <หมายเลข> หรือ RUSTOKE_PORT",
                cfg.port
            );
            exit(1);
        }
    };
    if let Err(e) = std_listener.set_nonblocking(true) {
        eprintln!("ตั้งค่า TCP listener ไม่สำเร็จ: {e}");
        exit(1);
    }

    let headless = cfg.headless;
    let port = cfg.port;
    let no_tunnel = cfg.no_tunnel;

    let (engine, audio_host) = audio::init_audio();
    if audio_host.is_null {
        eprintln!("[audio] {}", audio_host.info);
    }

    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<Cmd>();
    let shared = Shared::new(cfg, engine, cmd_tx);
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();

    // Tokio runtime + server + tunnel + scheduler run on a dedicated thread so the
    // egui event loop remains on the main thread. Build the runtime early so the
    // shared state always has a handle for background tasks (e.g. auto-install
    // triggered from the desktop UI).
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("เริ่ม tokio runtime ไม่สำเร็จ: {e}");
            exit(1);
        }
    };
    shared.set_runtime_handle(runtime.handle().clone());

    let rt_shared = shared.clone();
    let runtime_thread = std::thread::Builder::new()
        .name("rustoke-runtime".to_string())
        .spawn(move || {
            runtime.block_on(async move {
                let listener = match tokio::net::TcpListener::from_std(std_listener) {
                    Ok(l) => l,
                    Err(e) => {
                        eprintln!("เตรียม TCP listener ไม่สำเร็จ: {e}");
                        rt_shared.request_shutdown();
                        return;
                    }
                };

                let srv_shared = rt_shared.clone();
                tokio::spawn(async move {
                    let app = server::router(srv_shared.clone());
                    if let Err(e) = axum::serve(listener, app)
                        .with_graceful_shutdown(async move {
                            srv_shared.shutdown.cancelled().await;
                        })
                        .await
                    {
                        eprintln!("[server] เซิร์ฟเวอร์หยุดทำงาน: {e}");
                    }
                });

                tokio::spawn(state::dependency_check_task(rt_shared.clone()));
                tokio::spawn(tunnel::tunnel_loop(rt_shared.clone()));
                tokio::spawn(state::director_loop(rt_shared.clone(), cmd_rx));

                if headless {
                    let sig_shared = rt_shared.clone();
                    tokio::spawn(async move {
                        wait_for_signal().await;
                        eprintln!("\n[rustoke] กำลังปิด...");
                        sig_shared.request_shutdown();
                    });
                }

                rt_shared.shutdown.cancelled().await;
                tokio::time::sleep(Duration::from_millis(350)).await;
            });
            let _ = done_tx.send(());
        })
        .expect("spawn runtime thread");

    if headless {
        println!("Rustoke (headless) — กด Ctrl+C เพื่อปิด");
        println!("Local : http://127.0.0.1:{port}/");
        println!("LAN   : {}", shared.local_url);
        if no_tunnel {
            println!("Tunnel: ปิดใช้งาน (--no-tunnel)");
        } else {
            println!("Tunnel: กำลังเชื่อมต่อ Cloudflare Quick Tunnel (URL จะแสดงเมื่อพร้อม)");
        }
        let _ = done_rx.recv();
        shared.cleanup_cache_root();
        let _ = runtime_thread.join();
        return;
    }

    // GUI mode
    let shared_gui = shared.clone();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 840.0])
            .with_min_inner_size([1020.0, 700.0])
            .with_title("Rustoke — คาราโอเกะ"),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Rustoke",
        options,
        Box::new(move |cc| {
            gui::setup(&cc.egui_ctx);
            Ok(Box::new(gui::RustokeApp::new(shared_gui, audio_host)))
        }),
    );

    shared.request_shutdown();
    shared.cleanup_cache_root();
    let _ = done_rx.recv_timeout(Duration::from_secs(3));
    if let Err(e) = result {
        eprintln!("เปิดหน้าต่าง GUI ไม่สำเร็จ: {e}");
        eprintln!("ลองรันด้วย --headless เพื่อใช้งานผ่านเว็บอย่างเดียว");
        exit(1);
    }
}

async fn wait_for_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).ok();
        let mut intr = signal(SignalKind::interrupt()).ok();
        tokio::select! {
            _ = async {
                if let Some(s) = intr.as_mut() {
                    s.recv().await;
                } else {
                    let _ = tokio::signal::ctrl_c().await;
                }
            } => {}
            _ = async {
                if let Some(s) = term.as_mut() {
                    s.recv().await;
                } else {
                    std::future::pending::<()>().await;
                }
            } => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
