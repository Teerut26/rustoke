//! Downloads what times and writes lyrics by the vocal.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

use flate2::read::GzDecoder;
use tokio::fs;
use tokio_util::sync::CancellationToken;

use super::process::{Download, TempDir, failed, or_cancelled};
use super::sing::hash;
use super::{InstallError, Tool};
use crate::lyric_sync::{Tongue, files};
use crate::state::Shared;

/// Make sure singing in `tongue` is understood, or with `None`, that its language can be told.
/// Uses the same lock as the background
/// installer so concurrent downloads do not collide.
pub async fn ensure_lyric_sync_ready(
    shared: &Shared,
    tongue: Option<Tongue>,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    for asset in files::plan(tongue) {
        if !asset.in_place() {
            fetch(shared, asset, cancel).await?;
        }
    }
    Ok(())
}

async fn fetch(
    shared: &Shared,
    asset: &'static files::Asset,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let temp = TempDir::create("lyric-sync").await?;
    let packed = temp.join("packed.gz");
    let download = Download {
        tool: Tool::LyricSync,
        label: asset.file,
        url: asset.url,
        progress: 5..95,
    };
    download.save_to(shared, &packed, cancel).await?;
    if hash(packed.clone()).await? != asset.sha256 {
        return Err(InstallError::Failed(format!(
            "ไฟล์ {} ที่ดาวน์โหลดมาไม่ถูกต้อง",
            asset.file
        )));
    }
    let part = temp.join(asset.file);
    let size = {
        let part = part.clone();
        tokio::task::spawn_blocking(move || unpack(&packed, &part, asset.size))
            .await
            .map_err(failed("แตกไฟล์โมเดลไม่สำเร็จ"))?
            .map_err(failed("แตกไฟล์โมเดลไม่สำเร็จ"))?
    };
    if size != asset.size {
        return Err(InstallError::Failed(format!(
            "ไฟล์ {} มีขนาดไม่ถูกต้อง",
            asset.file
        )));
    }
    let path = asset.path();
    if let Some(dir) = path.parent() {
        let made = fs::create_dir_all(dir).await;
        made.map_err(failed("สร้างโฟลเดอร์โมเดลไม่สำเร็จ"))?;
    }
    let placed = fs::rename(&part, &path).await;
    placed.map_err(failed("วางไฟล์โมเดลไม่สำเร็จ"))?;
    eprintln!("[lyric-sync] {} พร้อมใช้งาน", asset.file);
    Ok(())
}

/// Returns the size unpacked, which stops just past `limit`.
fn unpack(packed: &Path, to: &Path, limit: u64) -> io::Result<u64> {
    let unpacked = GzDecoder::new(BufReader::new(File::open(packed)?));
    io::copy(&mut unpacked.take(limit + 1), &mut File::create(to)?)
}
