//! Sherpa-ONNX source-separation runtime and models.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::fs;
use tokio_util::sync::CancellationToken;

use super::paths::{
    SHERPA_PROGRAM, UVR_MDXNET_9482_FILE, exe, file_ready, managed_sherpa_program,
    managed_sherpa_version_program, sherpa_available, sherpa_dir, sherpa_model_ready,
    spleeter_accompaniment_path, spleeter_model_dir, spleeter_vocals_path, uvr_model_path,
};
use super::process::{Download, TempDir, extract_archive, failed, or_cancelled, run_check};
use super::{InstallError, Tool, set_progress};
use crate::config::SherpaModel;
use crate::state::Shared;
use crate::util::find_file;

const SHERPA_ONNX_VERSION: &str = "v2.0.4";
const RELEASE_BASE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download";
const MODEL_RELEASE: &str = "source-separation-models";
const SPLEETER_2STEMS_ARCHIVE: &str = "sherpa-onnx-spleeter-2stems-fp16.tar.bz2";

fn sherpa_asset() -> Result<String, InstallError> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let suffix = match (os, arch) {
        ("macos", "aarch64") => "osx-arm64-shared",
        ("macos", "x86_64") => "osx-x64-shared",
        ("linux", "x86_64") => "linux-x64-shared",
        ("linux", "aarch64") => "linux-aarch64-shared-cpu",
        ("windows", "x86_64") => "win-x64-shared-MD-Release-no-tts",
        _ => {
            return Err(InstallError::Failed(format!(
                "ยังไม่รองรับการติดตั้ง Sherpa-ONNX อัตโนมัติบน {os}/{arch}"
            )));
        }
    };
    Ok(format!(
        "sherpa-onnx-{SHERPA_ONNX_VERSION}-{suffix}.tar.bz2"
    ))
}

/// Download and install the managed Sherpa-ONNX runtime.
pub(super) async fn install_runtime(
    shared: &Shared,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    const LABEL: &str = "Sherpa-ONNX";
    let asset = sherpa_asset()?;
    let temp = TempDir::create("sherpa").await?;
    let archive = temp.join(&asset);
    Download {
        tool: Tool::Sherpa,
        label: LABEL,
        url: &format!("{RELEASE_BASE}/{SHERPA_ONNX_VERSION}/{asset}"),
        progress: 5..55,
    }
    .save_to(shared, &archive, cancel)
    .await?;

    set_progress(shared, Tool::Sherpa, "กำลังแตกไฟล์ Sherpa-ONNX...", 60);
    let extracted = temp.join("extract");
    extract_archive(&archive, &extracted, LABEL, cancel).await?;
    let program = find_file(&extracted, &exe(SHERPA_PROGRAM)).ok_or_else(|| {
        InstallError::Failed("ไม่พบโปรแกรม source separation ในแพ็กเกจ Sherpa-ONNX".to_string())
    })?;
    // <root>/bin/<program>
    let root = program
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| InstallError::Failed("โครงสร้างแพ็กเกจ Sherpa-ONNX ไม่ถูกต้อง".to_string()))?;
    let target = sherpa_dir();
    if target.exists() {
        fs::remove_dir_all(&target)
            .await
            .map_err(failed("ลบไฟล์ Sherpa-ONNX เดิมไม่สำเร็จ"))?;
    }
    fs::rename(root, &target)
        .await
        .map_err(failed("วางไฟล์ Sherpa-ONNX ไม่สำเร็จ"))?;
    if !sherpa_available() {
        return Err(InstallError::Failed(
            "ติดตั้ง Sherpa-ONNX แล้วแต่ยังไม่พบโปรแกรม".to_string(),
        ));
    }

    set_progress(shared, Tool::Sherpa, "กำลังตรวจสอบ Sherpa-ONNX...", 90);
    let version_program = managed_sherpa_version_program();
    let (program, args): (_, &[&str]) = if file_ready(&version_program) {
        (version_program, &[])
    } else {
        (managed_sherpa_program(), &["--help"])
    };
    run_check(&program, args, Duration::from_secs(20), cancel).await?;
    set_progress(shared, Tool::Sherpa, "Sherpa-ONNX พร้อมใช้งาน", 99);
    eprintln!("[sherpa] ติดตั้ง Sherpa-ONNX {SHERPA_ONNX_VERSION} เรียบร้อย");
    Ok(())
}

/// Download the selected Sherpa-ONNX source-separation model.
pub(super) async fn install_model(
    shared: &Shared,
    model: SherpaModel,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let temp = TempDir::create("sherpa-model").await?;
    let label = format!("โมเดล {}", model.label());
    let (file, progress) = match model {
        SherpaModel::Spleeter2Stems => (SPLEETER_2STEMS_ARCHIVE, 5..75),
        SherpaModel::UvrMdxnet9482 => (UVR_MDXNET_9482_FILE, 5..95),
    };
    let downloaded = temp.join(file);
    Download {
        tool: Tool::SherpaModel,
        label: &label,
        url: &format!("{RELEASE_BASE}/{MODEL_RELEASE}/{file}"),
        progress,
    }
    .save_to(shared, &downloaded, cancel)
    .await?;

    match model {
        SherpaModel::Spleeter2Stems => {
            set_progress(
                shared,
                Tool::SherpaModel,
                &format!("กำลังแตกไฟล์{label}..."),
                80,
            );
            let extracted = temp.join("extract");
            extract_archive(&downloaded, &extracted, &label, cancel).await?;
            let dir = spleeter_model_dir();
            if dir.exists() {
                fs::remove_dir_all(&dir)
                    .await
                    .map_err(failed("ลบโมเดล Spleeter เดิมไม่สำเร็จ"))?;
            }
            for dest in [spleeter_vocals_path(), spleeter_accompaniment_path()] {
                let name = dest.file_name().unwrap_or_default().to_string_lossy();
                let src = find_file(&extracted, &name).ok_or_else(|| {
                    InstallError::Failed(format!("ไม่พบไฟล์ {name} ในโมเดล Spleeter"))
                })?;
                place_model(&src, &dest).await?;
            }
        }
        SherpaModel::UvrMdxnet9482 => place_model(&downloaded, &uvr_model_path()).await?,
    }

    if !sherpa_model_ready(model) {
        return Err(InstallError::Failed(format!(
            "ดาวน์โหลด{label} แล้วแต่ยังตรวจไม่พบไฟล์โมเดล"
        )));
    }
    set_progress(shared, Tool::SherpaModel, &format!("{label} พร้อมใช้งาน"), 99);
    eprintln!("[sherpa] {label} พร้อมใช้งาน");
    Ok(())
}

async fn place_model(src: &Path, dest: &Path) -> Result<(), InstallError> {
    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir)
            .await
            .map_err(failed("สร้างโฟลเดอร์โมเดลไม่สำเร็จ"))?;
    }
    fs::copy(src, dest)
        .await
        .map(|_| ())
        .map_err(failed("วางไฟล์โมเดลไม่สำเร็จ"))
}

/// Make sure the runtime and selected model exist before separating a song.
/// Uses the same lock as the background installer so concurrent downloads do not collide.
pub async fn ensure_sherpa_ready(
    shared: &Arc<Shared>,
    model: SherpaModel,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    if !sherpa_available() {
        install_runtime(shared, cancel).await?;
        shared.deps.lock().unwrap().sherpa = true;
    }
    if !sherpa_model_ready(model) {
        install_model(shared, model, cancel).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sherpa_asset_is_known() {
        let asset = sherpa_asset();
        assert!(
            asset.is_ok(),
            "current platform should have a Sherpa-ONNX asset"
        );
        assert!(asset.unwrap().ends_with(".tar.bz2"));
    }
}
