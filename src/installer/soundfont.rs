//! The SoundFont MIDI songs are played with unless the host picks another:
//! GeneralUser GS by S. Christian Collins, free to use in software.

use std::path::PathBuf;

use tokio::fs;
use tokio_util::sync::CancellationToken;

use super::process::{Download, TempDir, failed, or_cancelled};
use super::sing::hash;
use super::{InstallError, Tool, app_data_dir};
use crate::state::Shared;

const FILE: &str = "GeneralUser-GS.sf2";
/// Pinned to one version, whose hash is known.
const URL: &str = "https://raw.githubusercontent.com/mrbumpy409/GeneralUser-GS/684543d5e5efaef08d02be50dcda8d552478fa60/GeneralUser-GS.sf2";
const SHA256: &str = "9575028c7a1f589f5770fccc8cff2734566af40cd26ed836944e9a5152688cfe";

/// Download it unless it is there. Returns where it is.
pub(super) async fn install(
    shared: &Shared,
    cancel: &CancellationToken,
) -> Result<PathBuf, InstallError> {
    let path = app_data_dir().join("soundfont").join(FILE);
    // Only ever put in place whole.
    if path.is_file() {
        return Ok(path);
    }
    let temp = TempDir::create("soundfont").await?;
    let part = temp.join(FILE);
    let download = Download {
        tool: Tool::SoundFont,
        label: Tool::SoundFont.label(),
        url: URL,
        progress: 5..95,
    };
    download.save_to(shared, &part, cancel).await?;
    if hash(part.clone()).await? != SHA256 {
        return Err(InstallError::Failed("ชุดเสียงที่ดาวน์โหลดมาไม่ถูกต้อง".to_string()));
    }
    if let Some(dir) = path.parent() {
        let made = fs::create_dir_all(dir).await;
        made.map_err(failed("สร้างโฟลเดอร์ชุดเสียงไม่สำเร็จ"))?;
    }
    let placed = fs::rename(&part, &path).await;
    placed.map_err(failed("วางไฟล์ชุดเสียงไม่สำเร็จ"))?;
    eprintln!("[midi] ชุดเสียง {FILE} พร้อมใช้งาน");
    Ok(path)
}

/// Make sure MIDI songs can be played. Uses the same lock as the background
/// installer so concurrent downloads do not collide.
pub async fn ensure_soundfont_ready(
    shared: &Shared,
    cancel: &CancellationToken,
) -> Result<PathBuf, String> {
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    Ok(install(shared, cancel).await?)
}
