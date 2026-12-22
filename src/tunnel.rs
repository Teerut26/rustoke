//! Cloudflare Quick Tunnel supervisor.

use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::state::{Shared, TunnelState};
use crate::util::truncate_chars;

const START_RETRY: Duration = Duration::from_secs(10);
const RECONNECT_DELAY: Duration = Duration::from_secs(5);

fn publish(shared: &Shared, url: Option<String>, status: &str, error: Option<String>) {
    *shared.tunnel.lock().unwrap() = TunnelState {
        url,
        status: status.to_string(),
        error,
    };
}

/// Supervises `cloudflared tunnel --url http://127.0.0.1:PORT`, publishing the
/// quick-tunnel URL to the shared state (and retrying if the tunnel drops).
pub async fn tunnel_loop(shared: Arc<Shared>) {
    if shared.config.no_tunnel {
        return;
    }
    // Dropping `supervise` on shutdown also kills the cloudflared process.
    tokio::select! {
        _ = shared.shutdown.cancelled() => {}
        _ = supervise(&shared) => {}
    }
}

async fn supervise(shared: &Shared) {
    loop {
        publish(shared, None, "กำลังเชื่อมต่อ Cloudflare Tunnel...", None);
        match run_tunnel(shared).await {
            Err(error) => {
                eprintln!("[tunnel] {error}");
                let status = "Cloudflare Tunnel ใช้งานไม่ได้ — ใช้ LAN/localhost แทน";
                publish(shared, None, status, Some(error));
                // Retry at once when the installer has just added cloudflared.
                tokio::select! {
                    _ = shared.tools_changed.notified() => {}
                    _ = tokio::time::sleep(START_RETRY) => {}
                }
            }
            Ok(reason) => {
                eprintln!("[tunnel] {reason}");
                let status = "Cloudflare Tunnel หลุด — กำลังเชื่อมต่อใหม่...";
                publish(shared, None, status, Some(reason));
                tokio::time::sleep(RECONNECT_DELAY).await;
            }
        }
    }
}

/// Run cloudflared until it exits. `Ok` holds why it stopped, `Err` why it
/// could not be started.
async fn run_tunnel(shared: &Shared) -> Result<String, String> {
    let program = shared.cloudflared_program();
    let target = shared.tunnel_target();
    let mut child = Command::new(&program)
        .args(["tunnel", "--url", &target, "--no-autoupdate"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!(
                    "ไม่พบโปรแกรม cloudflared ({program}). ติดตั้งจาก cloudflare.com/docs/cloudflared หรือกำหนด RUSTOKE_CLOUDFLARED"
                )
            } else {
                format!("เริ่ม cloudflared ไม่สำเร็จ: {e}")
            }
        })?;

    let mut last_error = None;
    if let Some(stderr) = child.stderr.take() {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(url) = extract_cloudflare_url(&line) {
                eprintln!("[tunnel] {url}");
                publish(shared, Some(url), "Cloudflare Tunnel พร้อมใช้งาน", None);
            } else if is_error_line(&line) {
                last_error = Some(truncate_chars(&line, 240));
            }
        }
    }
    let exit_code = child.wait().await.ok().and_then(|status| status.code());
    Ok(last_error.unwrap_or_else(|| format!("cloudflared หยุดทำงาน (สถานะ {exit_code:?})")))
}

fn is_error_line(line: &str) -> bool {
    let line = line.to_ascii_lowercase();
    [" err ", "error", "failed"]
        .iter()
        .any(|word| line.contains(word))
}

/// Extract a Cloudflare Quick Tunnel URL from a log line.
fn extract_cloudflare_url(line: &str) -> Option<String> {
    for token in line.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| {
            c.is_whitespace() || matches!(c, '|' | '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']')
        });
        if cleaned.starts_with("https://") && cleaned.contains(".trycloudflare.com") {
            return Some(cleaned.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloudflare_url_parsing() {
        let line = "2026-01-01T00:00:00Z INF |  https://funny-name-1234.trycloudflare.com  |";
        assert_eq!(
            extract_cloudflare_url(line).as_deref(),
            Some("https://funny-name-1234.trycloudflare.com")
        );
        assert!(extract_cloudflare_url("https://example.com").is_none());
    }
}
