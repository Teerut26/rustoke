//! Demucs inside an app-managed Python virtual environment.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use super::paths::{demucs_venv_dir, managed_demucs_path, managed_demucs_python, venv_python_path};
use super::process::{failed, or_cancelled, run_captured, run_check, run_streaming};
use super::{InstallError, Tool, set_progress};
use crate::state::Shared;

const PYTHON_MIN_MINOR: u32 = 9;
const PYTHON_PREFERRED_MAX_MINOR: u32 = 13;
const PIP_INSTALL: [&str; 4] = ["-m", "pip", "install", "--disable-pip-version-check"];

const fn minutes(n: u64) -> Duration {
    Duration::from_secs(n * 60)
}

fn venv_site_packages(venv: &Path) -> Vec<PathBuf> {
    if cfg!(windows) {
        return vec![venv.join("Lib").join("site-packages")];
    }
    let mut dirs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(venv.join("lib")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("python"))
            {
                dirs.push(path.join("site-packages"));
            }
        }
    }
    dirs
}

fn venv_has_package(venv: &Path, package: &str) -> bool {
    venv_site_packages(venv).iter().any(|sp| {
        if sp.join(package).is_dir() || sp.join(format!("{package}.py")).is_file() {
            return true;
        }
        let prefix = format!("{package}-");
        std::fs::read_dir(sp).ok().is_some_and(|entries| {
            entries.flatten().any(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".dist-info"))
            })
        })
    })
}

/// Make sure the managed Demucs venv has `diffq` installed (needed for quantized
/// models). Older installs only had `demucs` + `numpy`; install it on demand,
/// once, instead of failing with Demucs' opaque message.
pub async fn ensure_demucs_diffq(cancel: &CancellationToken) -> Result<(), String> {
    let Some(python) = managed_demucs_python() else {
        return Ok(());
    };
    let venv = demucs_venv_dir();
    // Several songs can reach separation together; only one may run pip.
    static DIFFQ_LOCK: Mutex<()> = Mutex::const_new(());
    let _guard = or_cancelled(cancel, DIFFQ_LOCK.lock()).await?;
    if venv_has_package(&venv, "diffq") {
        return Ok(());
    }
    eprintln!("[demucs] ไม่พบแพ็กเกจ diffq ใน venv — กำลังติดตั้ง (ครั้งแรกอาจใช้เวลาสักครู่)...");
    let mut cmd = Command::new(&python);
    cmd.args(PIP_INSTALL).arg("diffq");
    match run_captured(cmd, minutes(10), cancel).await {
        Ok(()) => {}
        Err(InstallError::Failed(detail)) => {
            eprintln!("[demucs] ติดตั้ง diffq ล้มเหลว: {detail}");
            return Err(format!("ติดตั้งแพ็กเกจ diffq ไม่สำเร็จ: {detail}"));
        }
        Err(cancelled) => return Err(cancelled.into()),
    }
    if !venv_has_package(&venv, "diffq") {
        return Err("ติดตั้งแพ็กเกจ diffq แล้วแต่ยังตรวจไม่พบใน venv".to_string());
    }
    eprintln!("[demucs] ติดตั้ง diffq เรียบร้อย");
    Ok(())
}

/// A Python launcher: program plus leading arguments.
type PythonCmd = &'static [&'static str];

const PYTHON_CANDIDATES: &[PythonCmd] = if cfg!(windows) {
    &[&["py", "-3"], &["python"], &["python3"]]
} else {
    &[
        &["python3"],
        &["python"],
        &["python3.13"],
        &["python3.12"],
        &["python3.11"],
        &["python3.10"],
        &["python3.9"],
    ]
};

/// First Python in the preferred version range, else any newer one.
async fn find_python(cancel: &CancellationToken) -> Result<PythonCmd, InstallError> {
    let mut fallback = None;
    for &candidate in PYTHON_CANDIDATES {
        match probe_python(candidate, cancel).await? {
            Some((3, PYTHON_MIN_MINOR..=PYTHON_PREFERRED_MAX_MINOR)) => return Ok(candidate),
            Some((3, minor)) if minor > PYTHON_PREFERRED_MAX_MINOR => {
                fallback.get_or_insert(candidate);
            }
            _ => {}
        }
    }
    fallback.ok_or_else(|| {
        InstallError::Failed(
            "ไม่พบ Python 3.9 ขึ้นไปในเครื่อง — กรุณาติดตั้ง Python 3.9–3.13 แล้วกดลองอีกครั้ง".to_string(),
        )
    })
}

/// `(major, minor)` of a Python launcher, or `None` when it does not work.
async fn probe_python(
    python: PythonCmd,
    cancel: &CancellationToken,
) -> Result<Option<(u32, u32)>, InstallError> {
    let mut cmd = Command::new(python[0]);
    cmd.args(&python[1..])
        .args(["-c", "import sys; print('%d.%d' % sys.version_info[:2])"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let run = tokio::time::timeout(Duration::from_secs(8), cmd.output());
    let Ok(Ok(out)) = or_cancelled(cancel, run).await? else {
        return Ok(None);
    };
    if !out.status.success() {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text
        .trim()
        .split_once('.')
        .and_then(|(major, minor)| Some((major.parse().ok()?, minor.parse().ok()?))))
}

pub(super) async fn install(
    shared: &Shared,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let progress = |message: &str, pct: u8| set_progress(shared, Tool::Demucs, message, pct);

    progress("กำลังค้นหา Python สำหรับติดตั้ง Demucs...", 4);
    let python = find_python(cancel).await?;
    let venv = demucs_venv_dir();
    if let Some(parent) = venv.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(failed("สร้างโฟลเดอร์ข้อมูลแอปไม่สำเร็จ"))?;
    }

    progress("กำลังสร้างสภาพแวดล้อม Python สำหรับ Demucs...", 10);
    let venv_arg = venv.to_string_lossy();
    let args = [&python[1..], &["-m", "venv", &venv_arg]].concat();
    run_streaming(shared, python[0], &args, minutes(5), cancel).await?;
    let venv_python = venv_python_path();
    if !venv_python.is_file() {
        return Err(InstallError::Failed(format!(
            "สร้าง virtual environment ไม่สำเร็จ (ไม่พบ {})",
            venv_python.display()
        )));
    }

    let venv_python = venv_python.to_string_lossy();
    let pip_upgrade = async |packages: &[&str], timeout: Duration| {
        let args = [&PIP_INSTALL, &["--upgrade"][..], packages].concat();
        run_streaming(shared, &venv_python, &args, timeout, cancel).await
    };
    progress("กำลังอัปเดต pip...", 15);
    // An outdated pip usually still works, so only cancellation stops here.
    if let Err(InstallError::Cancelled) = pip_upgrade(&["pip"], minutes(5)).await {
        return Err(InstallError::Cancelled);
    }
    progress(
        "กำลังติดตั้ง PyTorch (CPU) — ดาวน์โหลดครั้งแรกอาจใช้เวลาสักครู่...",
        25,
    );
    let torch = [
        "torch",
        "--index-url",
        "https://download.pytorch.org/whl/cpu",
    ];
    pip_upgrade(&torch, minutes(30)).await?;
    progress("กำลังติดตั้ง Demucs, numpy และ diffq...", 80);
    pip_upgrade(&["demucs", "numpy", "diffq"], minutes(20)).await?;

    progress("กำลังตรวจสอบ Demucs...", 94);
    let demucs = managed_demucs_path();
    if !demucs.is_file() {
        return Err(InstallError::Failed(format!(
            "ติดตั้งแล้วแต่ไม่พบคำสั่ง demucs ({})",
            demucs.display()
        )));
    }
    run_check(&demucs, &["--help"], Duration::from_secs(90), cancel).await?;
    progress("Demucs พร้อมใช้งาน", 99);
    Ok(())
}
