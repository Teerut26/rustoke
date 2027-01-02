//! ONNX Runtime and the vocal separation models. Adapted from ytm-rs
//! (GPL-3.0-only).
//!
//! ONNX Runtime comes in large NuGet packages for all platforms at once, so only
//! the one library's bytes are fetched: the zip's directory from its end, then
//! the file itself, by HTTP range.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use reqwest::StatusCode;
use reqwest::header::RANGE;
use sha2::{Digest, Sha256};
use tokio::fs;
use tokio_util::sync::CancellationToken;

use super::process::{Download, TempDir, failed, or_cancelled};
use super::{InstallError, Tool, set_progress};
use crate::lyric_sync::files::openthai_plan;
use crate::sing::Model;
use crate::sing::files::{self, Asset};
use crate::state::Shared;

const TAIL_BYTES: u64 = 65_536;
const MAX_DIRECTORY_BYTES: u64 = 4 << 20;

/// Download what `model` needs and is not there yet.
pub(super) async fn install(
    shared: &Shared,
    model: &'static Model,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    fetch(shared, Tool::Separation, files::plan(model), cancel).await
}

async fn fetch(
    shared: &Shared,
    tool: Tool,
    mut missing: Vec<(PathBuf, Asset)>,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    if !files::supported() {
        return Err(InstallError::Failed("เครื่องรุ่นนี้ยังตัดเสียงร้องไม่ได้".to_string()));
    }
    missing.retain(|(path, asset)| !files::in_place(path, asset));
    if missing.is_empty() {
        return Ok(());
    }
    let temp = TempDir::create("sing").await?;
    let share = 90 / missing.len() as u8;
    for (i, (path, asset)) in (0u8..).zip(missing) {
        let part = temp.join(asset.file);
        let from = 5 + share * i;
        match asset.entry {
            Some(entry) => {
                let message = format!("กำลังดาวน์โหลด {}...", asset.file);
                set_progress(shared, tool, &message, from);
                let bytes = fetch_entry(&shared.http, &asset, entry, cancel).await?;
                fs::write(&part, bytes)
                    .await
                    .map_err(failed("บันทึกไฟล์ไม่สำเร็จ"))?;
            }
            None => {
                Download {
                    tool,
                    label: asset.file,
                    url: asset.url,
                    progress: from..from + share,
                }
                .save_to(shared, &part, cancel)
                .await?;
            }
        }
        let sha = hash(part.clone()).await?;
        if sha != asset.sha256 {
            return Err(InstallError::Failed(format!(
                "ไฟล์ {} ที่ดาวน์โหลดมาไม่ถูกต้อง",
                asset.file
            )));
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)
                .await
                .map_err(failed("สร้างโฟลเดอร์โมเดลไม่สำเร็จ"))?;
        }
        fs::rename(&part, &path)
            .await
            .map_err(failed("วางไฟล์โมเดลไม่สำเร็จ"))?;
        eprintln!("[sing] {} พร้อมใช้งาน", asset.file);
    }
    Ok(())
}

/// Make sure separation can start, downloading what it needs. Uses the same lock
/// as the background installer so concurrent downloads do not collide.
pub async fn ensure_separation_ready(
    shared: &Arc<Shared>,
    model: &'static Model,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    install(shared, model, cancel).await?;
    shared.deps.lock().unwrap().separation = true;
    Ok(())
}

/// The same for the beat counter.
pub async fn ensure_beat_ready(shared: &Shared, cancel: &CancellationToken) -> Result<(), String> {
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    Ok(fetch(shared, Tool::Separation, files::beat_plan(), cancel).await?)
}

/// The same for writing lyrics with OpenThai.
pub async fn ensure_openthai_ready(
    shared: &Shared,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    Ok(fetch(shared, Tool::LyricSync, openthai_plan(), cancel).await?)
}

/// Delete files that are not what they should be, so that they are downloaded
/// again. Returns whether there were any.
pub fn remove_damaged(plan: Vec<(PathBuf, Asset)>) -> bool {
    let mut any = false;
    for (path, asset) in plan {
        if sha256(&path).is_ok_and(|sha| sha != asset.sha256) {
            eprintln!("[sing] ไฟล์ {} เสียหาย จะดาวน์โหลดใหม่", asset.file);
            any |= std::fs::remove_file(&path).is_ok();
        }
    }
    any
}

fn sha256(path: &Path) -> std::io::Result<String> {
    let mut sha = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut sha)?;
    Ok(format!("{:x}", sha.finalize()))
}

pub(super) async fn hash(path: PathBuf) -> Result<String, InstallError> {
    tokio::task::spawn_blocking(move || sha256(&path))
        .await
        .map_err(failed("ตรวจไฟล์ไม่สำเร็จ"))?
        .map_err(failed("ตรวจไฟล์ไม่สำเร็จ"))
}

/// The file `entry` out of the zip at `asset.url`.
async fn fetch_entry(
    http: &reqwest::Client,
    asset: &Asset,
    entry: &str,
    cancel: &CancellationToken,
) -> Result<Vec<u8>, InstallError> {
    let range = async |range: String, limit: u64| {
        or_cancelled(cancel, fetch_range(http, asset.url, &range, limit))
            .await?
            .map_err(failed(format!("ดาวน์โหลด {} ไม่สำเร็จ", asset.file)))
    };
    let bad_zip = || InstallError::Failed(format!("แพ็กเกจของ {} อ่านไม่ได้", asset.file));
    let tail = range(format!("-{TAIL_BYTES}"), TAIL_BYTES).await?;
    let (offset, size) = find_directory(&tail).ok_or_else(bad_zip)?;
    if size > MAX_DIRECTORY_BYTES {
        return Err(bad_zip());
    }
    let directory = range(format!("{offset}-{}", offset + size - 1), size).await?;
    let entry = find_entry(&directory, entry).ok_or_else(bad_zip)?;
    if entry.packed != asset.download {
        return Err(bad_zip());
    }
    let header = range(format!("{}-{}", entry.local, entry.local + 29), 30).await?;
    let start = entry.local + data_offset(&header).ok_or_else(bad_zip)?;
    let packed = range(
        format!("{start}-{}", start + entry.packed - 1),
        entry.packed,
    )
    .await?;
    inflate(entry.method, &packed, asset.size).ok_or_else(bad_zip)
}

/// Part of a file, of at most `limit` bytes.
async fn fetch_range(
    http: &reqwest::Client,
    url: &str,
    range: &str,
    limit: u64,
) -> Result<Vec<u8>, String> {
    let request = http.get(url).header(RANGE, format!("bytes={range}"));
    let mut resp = request.send().await.map_err(|e| e.to_string())?;
    if resp.status() != StatusCode::PARTIAL_CONTENT {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    let mut out = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        if (out.len() + chunk.len()) as u64 > limit {
            return Err("ได้ข้อมูลเกินที่ขอ".to_string());
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u64> {
    let value = u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?);
    // The largest value means the real one is in a zip64 record.
    (value != u32::MAX).then_some(u64::from(value))
}

/// Offset and size of the zip's directory, from the end of the file.
fn find_directory(tail: &[u8]) -> Option<(u64, u64)> {
    let end = tail.windows(4).rposition(|w| w == b"PK\x05\x06")?;
    let (size, offset) = (u32_at(tail, end + 12)?, u32_at(tail, end + 16)?);
    (size > 0).then_some((offset, size))
}

#[derive(Debug)]
struct Entry {
    method: u16,
    packed: u64,
    /// Offset of its local header.
    local: u64,
}

fn find_entry(directory: &[u8], name: &str) -> Option<Entry> {
    let mut at = 0;
    while directory.get(at..at + 4)? == b"PK\x01\x02" {
        let length = |field| Some(usize::from(u16_at(directory, at + field)?));
        let name_length = length(28)?;
        if directory.get(at + 46..at + 46 + name_length)? == name.as_bytes() {
            return Some(Entry {
                method: u16_at(directory, at + 10)?,
                packed: u32_at(directory, at + 20)?,
                local: u32_at(directory, at + 42)?,
            });
        }
        at += 46 + name_length + length(30)? + length(32)?;
    }
    None
}

/// Where an entry's data starts, counted from its local header.
fn data_offset(local: &[u8]) -> Option<u64> {
    let header = local.starts_with(b"PK\x03\x04");
    let extra = u64::from(u16_at(local, 26)?) + u64::from(u16_at(local, 28)?);
    header.then_some(30 + extra)
}

fn inflate(method: u16, packed: &[u8], size: u64) -> Option<Vec<u8>> {
    match method {
        0 => Some(packed.to_vec()),
        8 => {
            let mut out = Vec::new();
            flate2::read::DeflateDecoder::new(packed)
                .take(size + 1)
                .read_to_end(&mut out)
                .ok()?;
            Some(out)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// A zip with the given files, deflated.
    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let (mut zip, mut directory) = (Vec::new(), Vec::new());
        for (name, data) in files {
            let mut packer =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
            packer.write_all(data).unwrap();
            let packed = packer.finish().unwrap();
            let local = zip.len() as u32;
            zip.extend(b"PK\x03\x04");
            zip.extend([0; 22]);
            zip.extend((name.len() as u16).to_le_bytes());
            zip.extend(3u16.to_le_bytes());
            zip.extend(name.as_bytes());
            zip.extend([7; 3]);
            zip.extend(&packed);
            directory.extend(b"PK\x01\x02");
            directory.extend([0; 6]);
            directory.extend(8u16.to_le_bytes());
            directory.extend([0; 8]);
            directory.extend((packed.len() as u32).to_le_bytes());
            directory.extend((data.len() as u32).to_le_bytes());
            directory.extend((name.len() as u16).to_le_bytes());
            directory.extend([0; 12]);
            directory.extend(local.to_le_bytes());
            directory.extend(name.as_bytes());
        }
        let offset = zip.len() as u32;
        zip.extend(&directory);
        zip.extend(b"PK\x05\x06");
        zip.extend([0; 8]);
        zip.extend((directory.len() as u32).to_le_bytes());
        zip.extend(offset.to_le_bytes());
        zip.extend([0; 2]);
        zip
    }

    #[test]
    fn a_file_is_read_out_of_a_zip_by_its_ranges() {
        let big: Vec<u8> = (0..200_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let zip = zip_of(&[("readme", b"hello"), ("lib/ort.dll", &big)]);
        let (offset, size) = find_directory(&zip).unwrap();
        let directory = &zip[offset as usize..(offset + size) as usize];
        for (name, want) in [("lib/ort.dll", &big[..]), ("readme", b"hello")] {
            let entry = find_entry(directory, name).unwrap();
            let start = entry.local + data_offset(&zip[entry.local as usize..]).unwrap();
            let packed = &zip[start as usize..(start + entry.packed) as usize];
            let got = inflate(entry.method, packed, want.len() as u64).unwrap();
            assert_eq!(got, want);
        }
        assert!(find_entry(directory, "missing").is_none());
        assert!(find_directory(b"not a zip at all").is_none());
    }
}
