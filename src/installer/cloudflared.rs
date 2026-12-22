//! cloudflared download (used for the Quick Tunnel).

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use super::paths::{exe, managed_cloudflared_path};
use super::process::{Download, TempDir, extract_archive, place_binary, run_check};
use super::{InstallError, Tool, set_progress};
use crate::state::Shared;
use crate::util::find_file;

const RELEASE_BASE: &str = "https://github.com/cloudflare/cloudflared/releases/latest/download";

fn cloudflared_asset() -> Result<&'static str, InstallError> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    match (os, arch) {
        ("macos", "aarch64") => Ok("cloudflared-darwin-arm64.tgz"),
        ("macos", "x86_64") => Ok("cloudflared-darwin-amd64.tgz"),
        ("linux", "x86_64") => Ok("cloudflared-linux-amd64"),
        ("linux", "aarch64") => Ok("cloudflared-linux-arm64"),
        ("windows", "x86_64") => Ok("cloudflared-windows-amd64.exe"),
        _ => Err(InstallError::Failed(format!(
            "ยังไม่รองรับการติดตั้ง cloudflared อัตโนมัติบน {os}/{arch} — กรุณาติดตั้งเองจาก cloudflare.com/docs/cloudflared"
        ))),
    }
}

pub(super) async fn install(
    shared: &Shared,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let asset = cloudflared_asset()?;
    let temp = TempDir::create("cloudflared").await?;
    let downloaded = temp.join(asset);
    Download {
        tool: Tool::Cloudflared,
        label: "cloudflared",
        url: &format!("{RELEASE_BASE}/{asset}"),
        progress: 15..70,
    }
    .save_to(shared, &downloaded, cancel)
    .await?;

    set_progress(shared, Tool::Cloudflared, "กำลังเตรียมไฟล์ cloudflared...", 70);
    let binary = if asset.ends_with(".tgz") {
        let extracted = temp.join("extract");
        extract_archive(&downloaded, &extracted, "cloudflared", cancel).await?;
        find_file(&extracted, &exe("cloudflared")).ok_or_else(|| {
            InstallError::Failed("ไม่พบไฟล์ cloudflared ในแพ็กเกจที่ดาวน์โหลด".to_string())
        })?
    } else {
        downloaded
    };
    let target = managed_cloudflared_path();
    place_binary(&binary, &target).await?;

    set_progress(shared, Tool::Cloudflared, "กำลังตรวจสอบ cloudflared...", 90);
    run_check(&target, &["--version"], Duration::from_secs(20), cancel).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloudflared_asset_is_known() {
        let asset = cloudflared_asset();
        assert!(asset.is_ok(), "current platform should have an asset");
    }
}
