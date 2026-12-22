//! ffmpeg download (used to convert audio and decode video streams).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use super::paths::{exe, managed_ffmpeg_path, resolve_ffmpeg};
use super::process::{
    Download, TempDir, extract_archive, failed, or_cancelled, place_binary, run_check,
};
use super::{InstallError, Tool, set_progress};
use crate::state::Shared;
use crate::util::find_file;

/// Linux and Windows builds; the file names are stable across releases.
const BTBN_BASE: &str = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest";
/// macOS builds (a single gzipped executable), pinned to a known release.
const MACOS_BASE: &str = "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1";
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

fn ffmpeg_url() -> Result<String, InstallError> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let (base, asset) = match (os, arch) {
        ("macos", "aarch64") => (MACOS_BASE, "ffmpeg-darwin-arm64.gz"),
        ("macos", "x86_64") => (MACOS_BASE, "ffmpeg-darwin-x64.gz"),
        ("linux", "x86_64") => (BTBN_BASE, "ffmpeg-master-latest-linux64-gpl.tar.xz"),
        ("linux", "aarch64") => (BTBN_BASE, "ffmpeg-master-latest-linuxarm64-gpl.tar.xz"),
        ("windows", "x86_64") => (BTBN_BASE, "ffmpeg-master-latest-win64-gpl.zip"),
        _ => {
            return Err(InstallError::Failed(format!(
                "ยังไม่รองรับการติดตั้ง ffmpeg อัตโนมัติบน {os}/{arch} — กรุณาติดตั้งเองจาก ffmpeg.org"
            )));
        }
    };
    Ok(format!("{base}/{asset}"))
}

async fn gunzip(
    source: &Path,
    dest: &Path,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let (source, dest) = (source.to_path_buf(), dest.to_path_buf());
    let task = tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        let mut input = flate2::read::GzDecoder::new(std::fs::File::open(source)?);
        std::io::copy(&mut input, &mut std::fs::File::create(dest)?)?;
        Ok(())
    });
    or_cancelled(cancel, task)
        .await?
        .map_err(failed("แตกไฟล์ ffmpeg ไม่สำเร็จ"))?
        .map_err(failed("แตกไฟล์ ffmpeg ไม่สำเร็จ"))
}

pub(super) async fn install(
    shared: &Shared,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let url = ffmpeg_url()?;
    let asset = url.rsplit('/').next().unwrap_or("ffmpeg");
    let temp = TempDir::create("ffmpeg").await?;
    let downloaded = temp.join(asset);
    Download {
        tool: Tool::Ffmpeg,
        label: "ffmpeg",
        url: &url,
        progress: 5..80,
    }
    .save_to(shared, &downloaded, cancel)
    .await?;

    set_progress(shared, Tool::Ffmpeg, "กำลังเตรียมไฟล์ ffmpeg...", 80);
    let binary = if asset.ends_with(".gz") && !asset.ends_with(".tar.gz") {
        let unpacked = temp.join(&exe("ffmpeg"));
        gunzip(&downloaded, &unpacked, cancel).await?;
        unpacked
    } else {
        let extracted = temp.join("extract");
        extract_archive(&downloaded, &extracted, "ffmpeg", cancel).await?;
        find_file(&extracted, &exe("ffmpeg"))
            .ok_or_else(|| InstallError::Failed("ไม่พบไฟล์ ffmpeg ในแพ็กเกจที่ดาวน์โหลด".to_string()))?
    };
    let target = managed_ffmpeg_path();
    place_binary(&binary, &target).await?;

    set_progress(shared, Tool::Ffmpeg, "กำลังตรวจสอบ ffmpeg...", 95);
    run_check(&target, &["-version"], CHECK_TIMEOUT, cancel).await
}

/// Make sure ffmpeg runs before a song needs it, downloading it if necessary.
/// Shares the installer lock so concurrent downloads do not collide.
pub async fn ensure_ffmpeg_ready(
    shared: &Arc<Shared>,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let works = async || {
        let program = resolve_ffmpeg(&shared.config.ffmpeg);
        run_check(Path::new(&program), &["-version"], CHECK_TIMEOUT, cancel)
            .await
            .is_ok()
    };
    if works().await {
        return Ok(());
    }
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    // Someone else may have installed it while we waited for the lock.
    if !works().await {
        install(shared, cancel).await?;
        shared.deps.lock().unwrap().ffmpeg = true;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffmpeg_url_is_known() {
        assert!(ffmpeg_url().is_ok(), "current platform should have a build");
    }
}
