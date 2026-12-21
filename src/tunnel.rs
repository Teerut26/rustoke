use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::audio::extract_cloudflare_url;
use crate::state::Shared;

fn set_status(shared: &Shared, url: Option<String>, status: &str, error: Option<String>) {
    let mut t = shared.tunnel.lock().unwrap();
    t.url = url;
    t.status = status.to_string();
    t.error = error;
}

/// Supervises `cloudflared tunnel --url http://127.0.0.1:PORT`, publishing the
/// quick-tunnel URL to the shared state (and retrying if the tunnel drops).
pub async fn tunnel_loop(shared: Arc<Shared>) {
    if shared.config.no_tunnel {
        return;
    }
    loop {
        if shared.shutdown.is_cancelled() {
            break;
        }
        set_status(
            &shared,
            None,
            "กำลังเชื่อมต่อ Cloudflare Tunnel...",
            None,
        );

        let program = shared.cloudflared_program();
        let mut cmd = Command::new(&program);
        cmd.args([
            "tunnel",
            "--url",
            &shared.tunnel_target(),
            "--no-autoupdate",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let msg = if e.kind() == std::io::ErrorKind::NotFound {
                    format!(
                        "ไม่พบโปรแกรม cloudflared ({}). ติดตั้งจาก cloudflare.com/docs/cloudflared หรือกำหนด RUSTOKE_CLOUDFLARED",
                        program
                    )
                } else {
                    format!("เริ่ม cloudflared ไม่สำเร็จ: {e}")
                };
                set_status(
                    &shared,
                    None,
                    "Cloudflare Tunnel ใช้งานไม่ได้ — ใช้ LAN/localhost แทน",
                    Some(msg.clone()),
                );
                eprintln!("[tunnel] {msg}");
                tokio::select! {
                    _ = shared.shutdown.cancelled() => break,
                    _ = shared.tools_changed.notified() => {}
                    _ = tokio::time::sleep(Duration::from_secs(10)) => {}
                }
                continue;
            }
        };

        let mut last_error = String::new();
        if let Some(stderr) = child.stderr.take() {
            let mut lines = BufReader::new(stderr).lines();
            loop {
                tokio::select! {
                    _ = shared.shutdown.cancelled() => {
                        let _ = child.kill().await;
                        let _ = child.wait().await;
                        return;
                    }
                    line = lines.next_line() => {
                        match line {
                            Ok(Some(line)) => {
                                if let Some(url) = extract_cloudflare_url(&line) {
                                    set_status(
                                        &shared,
                                        Some(url.clone()),
                                        "Cloudflare Tunnel พร้อมใช้งาน",
                                        None,
                                    );
                                    eprintln!("[tunnel] {url}");
                                } else {
                                    let low = line.to_ascii_lowercase();
                                    if low.contains(" err ") || low.contains("error") || low.contains("failed") {
                                        last_error = line.chars().take(240).collect();
                                    }
                                }
                            }
                            _ => break,
                        }
                    }
                }
            }
        }

        let exit_status = tokio::select! {
            _ = shared.shutdown.cancelled() => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                return;
            }
            res = child.wait() => res.ok(),
        };

        if shared.shutdown.is_cancelled() {
            break;
        }
        let detail = if last_error.is_empty() {
            format!("cloudflared หยุดทำงาน (สถานะ {:?})", exit_status.and_then(|s| s.code()))
        } else {
            last_error.clone()
        };
        eprintln!("[tunnel] {detail}");
        set_status(
            &shared,
            None,
            "Cloudflare Tunnel หลุด — กำลังเชื่อมต่อใหม่...",
            Some(detail),
        );
        tokio::select! {
            _ = shared.shutdown.cancelled() => break,
            _ = tokio::time::sleep(Duration::from_secs(5)) => {}
        }
    }
}
