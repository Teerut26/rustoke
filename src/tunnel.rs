//! Cloudflare Quick Tunnel supervisor.

use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{ChildStderr, Command};
use tokio::sync::{Notify, oneshot};

use crate::state::{Shared, TunnelState};
use crate::util::truncate_chars;

const START_RETRY: Duration = Duration::from_secs(10);
const RECONNECT_DELAY: Duration = Duration::from_secs(5);
/// Longest pause between new links that all turn out not to work, because
/// Cloudflare limits how many quick tunnels one address may ask for.
const MAX_RENEW_DELAY: Duration = Duration::from_secs(300);

/// How long a new link waits for cloudflared to report its connection.
const REGISTER_TIMEOUT: Duration = Duration::from_secs(15);
/// Pause before a new link is first opened. Looking its name up before it
/// exists makes the system remember it as missing.
const SETTLE_DELAY: Duration = Duration::from_secs(3);
/// How long a new link may take to work. Longer than the minute for which DNS
/// servers remember that its name was missing.
const FIRST_CHECK_LIMIT: Duration = Duration::from_secs(90);
const CHECK_INTERVAL: Duration = Duration::from_secs(30);
const CHECK_RETRY: Duration = Duration::from_secs(3);
const CHECK_TIMEOUT: Duration = Duration::from_secs(8);
/// Failed checks in a row before a link that worked is given up.
const MAX_FAILURES: u32 = 3;

/// Why the tunnel is no longer running.
enum End {
    NotStarted(String),
    Stopped(String),
    /// cloudflared runs, but its link does not open this app.
    Unreachable(String),
}

fn publish(shared: &Shared, url: Option<String>, status: &str, error: Option<String>) {
    let checked_at = url.is_some().then(Instant::now);
    *shared.tunnel.lock().unwrap() = TunnelState {
        url,
        status: status.to_string(),
        error,
        checking: false,
        checked_at,
    };
}

/// Supervises `cloudflared tunnel --url http://127.0.0.1:PORT`, publishing the
/// quick-tunnel URL to the shared state once it is known to work (and retrying
/// if the tunnel drops or its link stops working).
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
    // Kept while reconnecting, so that the LAN link stays up until the new one works.
    let mut last_error = None;
    let mut unreachable = 0;
    loop {
        let status = "กำลังเชื่อมต่อ Cloudflare Tunnel...";
        publish(shared, None, status, last_error.clone());
        let end = run_tunnel(shared, last_error.as_deref()).await;
        // Only links that passed a check are published.
        if shared.tunnel.lock().unwrap().url.is_some() {
            unreachable = 0;
        }
        let (status, error, delay) = match end {
            End::NotStarted(error) => (
                "Cloudflare Tunnel ใช้งานไม่ได้ — ใช้ LAN/localhost แทน",
                error,
                START_RETRY,
            ),
            End::Stopped(error) => (
                "Cloudflare Tunnel หลุด — กำลังเชื่อมต่อใหม่...",
                error,
                RECONNECT_DELAY,
            ),
            End::Unreachable(error) => {
                unreachable += 1;
                (
                    "ลิงก์ Cloudflare ใช้ไม่ได้ — ใช้ LAN แทน กำลังขอลิงก์ใหม่...",
                    error,
                    renew_delay(unreachable),
                )
            }
        };
        eprintln!("[tunnel] {error}");
        publish(shared, None, status, Some(error.clone()));
        last_error = Some(error);
        tokio::select! {
            // Retry at once when the installer has just added cloudflared.
            _ = shared.tools_changed.notified() => {}
            _ = shared.tunnel_check.notified() => {}
            _ = tokio::time::sleep(delay) => {}
        }
    }
}

/// Pause before asking for a new link, after `failures` in a row did not work.
fn renew_delay(failures: u32) -> Duration {
    let factor = 2u32.saturating_pow(failures.saturating_sub(1));
    RECONNECT_DELAY.saturating_mul(factor).min(MAX_RENEW_DELAY)
}

/// Run cloudflared until it exits or its link does not work.
async fn run_tunnel(shared: &Shared, last_error: Option<&str>) -> End {
    let program = shared.cloudflared_program();
    let target = shared.tunnel_target();
    let child = Command::new(&program)
        .args(["tunnel", "--url", &target, "--no-autoupdate"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return End::NotStarted(format!(
                "ไม่พบโปรแกรม cloudflared ({program}). ติดตั้งจาก cloudflare.com/docs/cloudflared หรือกำหนด RUSTOKE_CLOUDFLARED"
            ));
        }
        Err(e) => return End::NotStarted(format!("เริ่ม cloudflared ไม่สำเร็จ: {e}")),
    };

    let mut log_error = None;
    if let Some(stderr) = child.stderr.take() {
        let (url_tx, url_rx) = oneshot::channel();
        let registered = Notify::new();
        tokio::select! {
            error = read_log(stderr, url_tx, &registered) => log_error = error,
            error = watch_link(shared, url_rx, &registered, last_error) => {
                // Gone before the next one starts.
                let _ = child.kill().await;
                return End::Unreachable(error);
            }
        }
    }
    let exit_code = child.wait().await.ok().and_then(|status| status.code());
    End::Stopped(log_error.unwrap_or_else(|| format!("cloudflared หยุดทำงาน (สถานะ {exit_code:?})")))
}

/// Follow the log of cloudflared until it exits. Returns the last error in it.
async fn read_log(
    stderr: ChildStderr,
    url_tx: oneshot::Sender<String>,
    registered: &Notify,
) -> Option<String> {
    let mut url_tx = Some(url_tx);
    let mut last_error = None;
    let mut lines = BufReader::new(stderr).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(url) = extract_cloudflare_url(&line) {
            if let Some(tx) = url_tx.take() {
                eprintln!("[tunnel] {url}");
                let _ = tx.send(url);
            }
        } else if line.contains("Registered tunnel connection") {
            registered.notify_one();
        } else if is_error_line(&line) {
            last_error = Some(truncate_chars(&line, 240));
        }
    }
    last_error
}

/// Publish the link once it works and keep checking it. Returns why it does
/// not work, when it is given up.
async fn watch_link(
    shared: &Shared,
    url: oneshot::Receiver<String>,
    registered: &Notify,
    last_error: Option<&str>,
) -> String {
    let Ok(url) = url.await else {
        // cloudflared exited without a link; its log tells why.
        return std::future::pending().await;
    };
    let status = "กำลังตรวจสอบลิงก์ Cloudflare...";
    publish(shared, None, status, last_error.map(str::to_string));
    let _ = tokio::time::timeout(REGISTER_TIMEOUT, registered.notified()).await;
    tokio::time::sleep(SETTLE_DELAY).await;

    let started = Instant::now();
    while let Err(error) = check_link(&shared.http, &url, &shared.instance_id).await {
        if started.elapsed() >= FIRST_CHECK_LIMIT {
            return error;
        }
        tokio::time::sleep(CHECK_RETRY).await;
    }

    let mut failures = 0;
    loop {
        if failures == 0 {
            publish(
                shared,
                Some(url.clone()),
                "Cloudflare Tunnel พร้อมใช้งาน",
                None,
            );
            tokio::select! {
                _ = shared.tunnel_check.notified() => {}
                _ = tokio::time::sleep(CHECK_INTERVAL) => {}
            }
        } else {
            tokio::time::sleep(CHECK_RETRY).await;
        }
        match check_link(&shared.http, &url, &shared.instance_id).await {
            Ok(()) => failures = 0,
            Err(error) => {
                failures += 1;
                eprintln!("[tunnel] {error} ({failures}/{MAX_FAILURES})");
                if failures >= MAX_FAILURES {
                    return error;
                }
            }
        }
    }
}

/// Open the link the way a phone does, and make sure that this app answers.
async fn check_link(http: &reqwest::Client, url: &str, instance_id: &str) -> Result<(), String> {
    let request = http.get(format!("{url}/api/ping")).timeout(CHECK_TIMEOUT);
    let response = request.send().await.map_err(|e| {
        if e.is_timeout() {
            "ลิงก์ Cloudflare ไม่ตอบสนองภายในเวลาที่กำหนด".to_string()
        } else {
            "เชื่อมต่อลิงก์ Cloudflare ไม่ได้ — ลิงก์ยังไม่พร้อมหรืออินเทอร์เน็ตมีปัญหา".to_string()
        }
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("ลิงก์ Cloudflare เปิดไม่ได้ (HTTP {})", status.as_u16()));
    }
    match response.text().await {
        Ok(body) if body == instance_id => Ok(()),
        _ => Err("ลิงก์ Cloudflare ไม่ได้เปิดมาที่แอปนี้".to_string()),
    }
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
    #[test]
    fn new_links_are_asked_for_less_and_less_often() {
        assert_eq!(renew_delay(1), RECONNECT_DELAY);
        assert_eq!(renew_delay(2), RECONNECT_DELAY * 2);
        assert_eq!(renew_delay(100), MAX_RENEW_DELAY);
    }

    #[tokio::test]
    async fn a_link_works_only_when_this_app_answers() {
        use axum::{Router, http::StatusCode, routing::get};

        let app = Router::new()
            .route("/ok/api/ping", get(|| async { "me" }))
            .route("/other/api/ping", get(|| async { "someone else" }))
            // What Cloudflare answers once the tunnel is gone.
            .route(
                "/gone/api/ping",
                get(|| async { (StatusCode::from_u16(530).unwrap(), "me") }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, app).await });

        let http = reqwest::Client::new();
        let check = |path: &str| {
            let (http, url) = (http.clone(), format!("{base}/{path}"));
            async move { check_link(&http, &url, "me").await }
        };
        assert_eq!(check("ok").await, Ok(()));
        assert!(check("other").await.is_err());
        assert!(check("gone").await.unwrap_err().contains("530"));

        server.abort();
        let _ = server.await;
        let closed = check_link(&reqwest::Client::new(), &base, "me").await;
        assert!(closed.is_err());
    }

    async fn wait(shared: &Shared, secs: u64, done: impl Fn(&TunnelState) -> bool) {
        let started = Instant::now();
        loop {
            let state = shared.tunnel.lock().unwrap().clone();
            if done(&state) {
                return;
            }
            assert!(started.elapsed().as_secs() < secs, "{state:?}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// The app and its web server, on a runtime of its own so that open
    /// connections stop with it.
    fn serve() -> (Arc<Shared>, tokio::runtime::Runtime) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let config = crate::config::Config {
            port: listener.local_addr().unwrap().port(),
            ..Default::default()
        };
        let (engine, _host) = crate::audio::init_null_audio(None);
        let commands = tokio::sync::mpsc::unbounded_channel().0;
        let shared = Shared::new(config, engine, commands);
        let server = tokio::runtime::Runtime::new().unwrap();
        let served = shared.clone();
        server.spawn(async move {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            crate::server::serve(served, listener).await;
        });
        (shared, server)
    }

    #[tokio::test]
    async fn a_link_is_shown_while_it_works() {
        let (shared, server) = serve();
        let (url_tx, url_rx) = oneshot::channel();
        url_tx.send(shared.tunnel_target()).unwrap();
        let registered = Notify::new();
        registered.notify_one();
        let watched = shared.clone();
        let watch = tokio::spawn(async move {
            watch_link(&watched, url_rx, &registered, Some("earlier")).await
        });

        // The LAN link stays up until the new one is known to work.
        wait(&shared, 5, |state| state.error.is_some()).await;
        assert!(shared.tunnel.lock().unwrap().url.is_none());
        wait(&shared, 20, |state| state.url.is_some()).await;
        assert!(shared.tunnel.lock().unwrap().error.is_none());

        shared.check_tunnel();
        wait(&shared, 20, |state| !state.checking).await;
        assert!(shared.tunnel.lock().unwrap().url.is_some());

        server.shutdown_background();
        shared.check_tunnel();
        let given_up = tokio::time::timeout(Duration::from_secs(40), watch).await;
        assert!(!given_up.unwrap().unwrap().is_empty());
    }

    #[tokio::test]
    #[ignore = "opens a live Cloudflare tunnel"]
    async fn live_link_works() {
        let (shared, server) = serve();
        let tunnel = tokio::spawn(tunnel_loop(shared.clone()));
        wait(&shared, 120, |state| state.url.is_some()).await;
        shared.shutdown.cancel();
        tunnel.await.unwrap();
        server.shutdown_background();
    }
}
