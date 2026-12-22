//! External tool detection and automatic installation at startup.

use std::sync::Arc;

use super::{Shared, TUNNEL_DISABLED_STATUS};
use crate::installer;
use crate::media::{self, Deps};

/// Probe external tools and publish the result. `None` when shutting down.
async fn check_and_publish(shared: &Shared) -> Option<Deps> {
    let deps = media::check_dependencies(
        &shared.ffmpeg_program(),
        &shared.demucs_program(),
        &shared.cloudflared_program(),
    )
    .await;
    if shared.shutdown.is_cancelled() {
        return None;
    }
    *shared.deps.lock().unwrap() = deps.clone();
    Some(deps)
}

pub async fn refresh_dependencies(shared: &Shared) {
    if check_and_publish(shared).await.is_some() {
        shared.tools_changed.notify_one();
    }
}

pub async fn dependency_check_task(shared: Arc<Shared>) {
    let Some(deps) = check_and_publish(&shared).await else {
        return;
    };
    let tunnel_enabled = !shared.config.no_tunnel;
    if !tunnel_enabled {
        shared.tunnel.lock().unwrap().status = TUNNEL_DISABLED_STATUS.to_string();
    } else if !deps.cloudflared {
        let mut t = shared.tunnel.lock().unwrap();
        t.status = "ไม่พบ cloudflared — ใช้ LAN/localhost แทน".to_string();
        t.error = Some("ไม่พบโปรแกรม cloudflared ใน PATH (ติดตั้งจาก cloudflare.com/docs/cloudflared หรือกำหนด RUSTOKE_CLOUDFLARED)".to_string());
    }

    // Auto-install ffmpeg, what the selected model needs (Demucs or Sherpa-ONNX runtime +
    // model), plus cloudflared only when the tunnel is enabled.
    let needs_cloudflared = tunnel_enabled && !deps.cloudflared;
    if (!deps.ffmpeg || shared.separation_needs_install(deps.demucs) || needs_cloudflared)
        && let Err(e) = installer::start(shared.clone())
    {
        eprintln!("[install] เริ่มติดตั้งอัตโนมัติไม่ได้: {e}");
    }
}
