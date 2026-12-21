use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::config::{self, SherpaModel};
use crate::state::Shared;

pub const DEMUCS_DEFAULT: &str = "demucs";
pub const CLOUDFLARED_DEFAULT: &str = "cloudflared";

const PYTHON_MIN_MINOR: u32 = 9;
const PYTHON_PREFERRED_MAX_MINOR: u32 = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    Demucs,
    Cloudflared,
    Sherpa,
    SherpaModel,
}

impl Tool {
    fn key(self) -> &'static str {
        match self {
            Tool::Demucs => "demucs",
            Tool::Cloudflared => "cloudflared",
            Tool::Sherpa => "sherpa-onnx",
            Tool::SherpaModel => "sherpa-model",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tool::Demucs => "Demucs",
            Tool::Cloudflared => "cloudflared",
            Tool::Sherpa => "Sherpa-ONNX",
            Tool::SherpaModel => "โมเดลแยกเสียง Sherpa-ONNX",
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum InstallTask {
    Cloudflared,
    Demucs,
    SherpaRuntime,
    SherpaModel(SherpaModel),
}

impl InstallTask {
    fn label(self) -> &'static str {
        match self {
            InstallTask::Cloudflared => Tool::Cloudflared.label(),
            InstallTask::Demucs => Tool::Demucs.label(),
            InstallTask::SherpaRuntime => Tool::Sherpa.label(),
            InstallTask::SherpaModel(_) => Tool::SherpaModel.label(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct InstallState {
    pub status: String,
    pub tool: Option<String>,
    pub message: String,
    pub detail: Option<String>,
    pub progress: u8,
    pub error: Option<String>,
    pub cancel: Option<CancellationToken>,
}

impl Default for InstallState {
    fn default() -> Self {
        Self {
            status: "idle".to_string(),
            tool: None,
            message: String::new(),
            detail: None,
            progress: 0,
            error: None,
            cancel: None,
        }
    }
}

impl InstallState {
    pub fn to_dto(&self) -> InstallDto {
        InstallDto {
            status: self.status.clone(),
            tool: self.tool.clone(),
            message: self.message.clone(),
            detail: self.detail.clone(),
            progress: self.progress,
            error: self.error.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct InstallDto {
    pub status: String,
    pub tool: Option<String>,
    pub message: String,
    pub detail: Option<String>,
    pub progress: u8,
    pub error: Option<String>,
}

#[derive(Debug)]
enum InstallError {
    Cancelled,
    Failed(String),
}

// ---------------------------------------------------------------------
// Locations + resolved tool paths
// ---------------------------------------------------------------------

pub fn app_data_dir() -> PathBuf {
    if let Ok(v) = std::env::var("RUSTOKE_DATA_DIR") {
        if !v.trim().is_empty() {
            return PathBuf::from(v);
        }
    }
    let os = std::env::consts::OS;
    if os == "macos" {
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home).join("Library/Application Support/rustoke");
            }
        }
    } else if os == "windows" {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            if !local.trim().is_empty() {
                return PathBuf::from(local).join("rustoke");
            }
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("rustoke");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".local").join("share").join("rustoke");
        }
    }
    std::env::temp_dir().join("rustoke-data")
}

fn demucs_venv_dir() -> PathBuf {
    app_data_dir().join("demucs-venv")
}

pub fn managed_demucs_path() -> PathBuf {
    let venv = demucs_venv_dir();
    if cfg!(windows) {
        venv.join("Scripts").join("demucs.exe")
    } else {
        venv.join("bin").join("demucs")
    }
}

/// Path to the managed venv's Python interpreter, when a managed Demucs install exists.
pub fn managed_demucs_python() -> Option<PathBuf> {
    let venv = demucs_venv_dir();
    let python = if cfg!(windows) {
        venv.join("Scripts").join("python.exe")
    } else {
        venv.join("bin").join("python")
    };
    (python.is_file() && managed_demucs_path().is_file()).then_some(python)
}

/// Quantized Demucs models (e.g. `mdx_q`, `mdx_extra_q`) need the `diffq` package.
pub fn model_needs_diffq(model: &str) -> bool {
    model.trim().ends_with("_q")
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
    if venv_has_package(&venv, "diffq") {
        return Ok(());
    }
    eprintln!("[demucs] ไม่พบแพ็กเกจ diffq ใน venv — กำลังติดตั้ง (ครั้งแรกอาจใช้เวลาสักครู่)...");
    let mut cmd = Command::new(&python);
    cmd.args([
        "-m",
        "pip",
        "install",
        "--disable-pip-version-check",
        "diffq",
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .kill_on_drop(true);
    let res = tokio::select! {
        _ = cancel.cancelled() => return Err("ยกเลิกแล้ว".to_string()),
        res = tokio::time::timeout(Duration::from_secs(10 * 60), cmd.output()) => res,
    };
    let out = match res {
        Err(_) => return Err("ติดตั้งแพ็กเกจ diffq ใช้เวลานานเกินไป".to_string()),
        Ok(Err(e)) => return Err(format!("ติดตั้งแพ็กเกจ diffq ไม่สำเร็จ: {e}")),
        Ok(Ok(out)) => out,
    };
    if !out.status.success() {
        let detail = tail_output(&out.stderr, &out.stdout);
        eprintln!("[demucs] ติดตั้ง diffq ล้มเหลว: {detail}");
        return Err(format!("ติดตั้งแพ็กเกจ diffq ไม่สำเร็จ: {detail}"));
    }
    if !venv_has_package(&venv, "diffq") {
        return Err("ติดตั้งแพ็กเกจ diffq แล้วแต่ยังตรวจไม่พบใน venv".to_string());
    }
    eprintln!("[demucs] ติดตั้ง diffq เรียบร้อย");
    Ok(())
}

pub fn managed_cloudflared_path() -> PathBuf {
    app_data_dir()
        .join("bin")
        .join(if cfg!(windows) { "cloudflared.exe" } else { "cloudflared" })
}

// ---------------------------------------------------------------------
// Sherpa-ONNX source separation runtime + models
// ---------------------------------------------------------------------

const SHERPA_ONNX_VERSION: &str = "v2.0.4";
const SHERPA_RELEASE_BASE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download";
const SHERPA_MODEL_BASE: &str =
    "https://github.com/k2-fsa/sherpa-onnx/releases/download/source-separation-models";
const SPLEETER_2STEMS_ARCHIVE: &str = "sherpa-onnx-spleeter-2stems-fp16.tar.bz2";
const UVR_MDXNET_9482_FILE: &str = "UVR_MDXNET_9482.onnx";

fn sherpa_dir() -> PathBuf {
    app_data_dir().join("sherpa-onnx")
}

fn sherpa_bin_dir() -> PathBuf {
    sherpa_dir().join("bin")
}

pub fn managed_sherpa_program() -> PathBuf {
    sherpa_bin_dir().join(if cfg!(windows) {
        "sherpa-onnx-offline-source-separation.exe"
    } else {
        "sherpa-onnx-offline-source-separation"
    })
}

pub fn managed_sherpa_version_program() -> PathBuf {
    sherpa_bin_dir().join(if cfg!(windows) {
        "sherpa-onnx-version.exe"
    } else {
        "sherpa-onnx-version"
    })
}

fn sherpa_models_dir() -> PathBuf {
    app_data_dir().join("sherpa-onnx-models")
}

fn spleeter_model_dir() -> PathBuf {
    sherpa_models_dir().join("spleeter-2stems-fp16")
}

pub fn spleeter_vocals_path() -> PathBuf {
    spleeter_model_dir().join("vocals.fp16.onnx")
}

pub fn spleeter_accompaniment_path() -> PathBuf {
    spleeter_model_dir().join("accompaniment.fp16.onnx")
}

pub fn uvr_model_path() -> PathBuf {
    sherpa_models_dir().join(UVR_MDXNET_9482_FILE)
}

fn file_ready(path: &Path) -> bool {
    path.metadata()
        .map(|m| m.is_file() && m.len() > 0)
        .unwrap_or(false)
}

pub fn sherpa_available() -> bool {
    file_ready(&managed_sherpa_program())
}

pub fn sherpa_model_ready(model: SherpaModel) -> bool {
    match model {
        SherpaModel::Spleeter2Stems => {
            file_ready(&spleeter_vocals_path()) && file_ready(&spleeter_accompaniment_path())
        }
        SherpaModel::UvrMdxnet9482 => file_ready(&uvr_model_path()),
    }
}

pub fn sherpa_ready_for(model: SherpaModel) -> bool {
    sherpa_available() && sherpa_model_ready(model)
}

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
    Ok(format!("sherpa-onnx-{SHERPA_ONNX_VERSION}-{suffix}.tar.bz2"))
}

fn program_available(program: &str) -> bool {
    let p = Path::new(program);
    if p.components().count() > 1 || p.is_absolute() {
        return p.is_file();
    }
    let paths = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(program);
        if candidate.is_file() {
            return true;
        }
        if cfg!(windows) && dir.join(format!("{program}.exe")).is_file() {
            return true;
        }
    }
    false
}

fn resolve_tool(configured: &str, default_name: &str, managed: &Path) -> String {
    if configured != default_name && program_available(configured) {
        return configured.to_string();
    }
    if managed.is_file() {
        return managed.to_string_lossy().into_owned();
    }
    configured.to_string()
}

pub fn resolve_demucs(configured: &str) -> String {
    resolve_tool(configured, DEMUCS_DEFAULT, &managed_demucs_path())
}

pub fn resolve_cloudflared(configured: &str) -> String {
    resolve_tool(configured, CLOUDFLARED_DEFAULT, &managed_cloudflared_path())
}

// ---------------------------------------------------------------------
// Control API (used by dependency check, web API and GUI)
// ---------------------------------------------------------------------

pub fn start(shared: Arc<Shared>) -> Result<(), String> {
    let token = {
        let mut st = shared.install.lock().unwrap();
        if st.status == "installing" {
            return Err("กำลังติดตั้งอัตโนมัติอยู่แล้ว".to_string());
        }
        let token = CancellationToken::new();
        *st = InstallState {
            status: "installing".to_string(),
            tool: None,
            message: "กำลังเตรียมการติดตั้ง...".to_string(),
            detail: None,
            progress: 1,
            error: None,
            cancel: Some(token.clone()),
        };
        token
    };
    shared.spawn_bg(run_install(shared.clone(), token));
    Ok(())
}

pub fn cancel(shared: &Shared) {
    let token = {
        let mut st = shared.install.lock().unwrap();
        if st.status != "installing" {
            return;
        }
        st.message = "กำลังยกเลิกการติดตั้ง...".to_string();
        st.cancel.clone()
    };
    if let Some(t) = token {
        t.cancel();
    }
}

fn set_progress(shared: &Shared, tool: Tool, message: &str, progress: u8) {
    let mut st = shared.install.lock().unwrap();
    if st.status != "installing" {
        return;
    }
    st.tool = Some(tool.key().to_string());
    st.message = message.to_string();
    st.detail = None;
    st.progress = progress.min(100);
    st.error = None;
}

fn set_detail(shared: &Shared, line: &str) {
    let mut st = shared.install.lock().unwrap();
    if st.status != "installing" {
        return;
    }
    let clean: String = line.chars().take(180).collect();
    if !clean.is_empty() {
        st.detail = Some(clean);
    }
}

fn finish_success(shared: &Shared, message: &str) {
    let mut st = shared.install.lock().unwrap();
    st.status = "success".to_string();
    st.message = message.to_string();
    st.detail = None;
    st.progress = 100;
    st.error = None;
    st.cancel = None;
    st.tool = None;
}

fn finish_failed(shared: &Shared, error: &str) {
    let mut st = shared.install.lock().unwrap();
    st.status = "failed".to_string();
    st.message = "ติดตั้งอัตโนมัติไม่สำเร็จ".to_string();
    st.detail = None;
    st.error = Some(error.to_string());
    st.cancel = None;
}

// ---------------------------------------------------------------------
// Install orchestrator
// ---------------------------------------------------------------------

async fn run_install(shared: Arc<Shared>, cancel: CancellationToken) {
    if cancel.is_cancelled() {
        finish_failed(&shared, "ยกเลิกการติดตั้งแล้ว");
        return;
    }
    let _install_guard = tokio::select! {
        _ = cancel.cancelled() => {
            finish_failed(&shared, "ยกเลิกการติดตั้งแล้ว");
            return;
        }
        guard = shared.install_lock.lock() => guard,
    };

    let deps = shared.deps.lock().unwrap().clone();
    let mut tasks = Vec::new();
    if !deps.cloudflared && !shared.config.no_tunnel {
        tasks.push(InstallTask::Cloudflared);
    }
    let selected_model = shared.demucs_model();
    if let Some(model) = config::sherpa_model(&selected_model) {
        if !sherpa_available() {
            tasks.push(InstallTask::SherpaRuntime);
        }
        if !sherpa_model_ready(model) {
            tasks.push(InstallTask::SherpaModel(model));
        }
    } else if !deps.demucs {
        tasks.push(InstallTask::Demucs);
    }
    if tasks.is_empty() {
        finish_success(&shared, "ทุกอย่างพร้อมใช้งานแล้ว");
        return;
    }

    let mut failures: Vec<String> = Vec::new();
    for task in tasks {
        if cancel.is_cancelled() {
            finish_failed(&shared, "ยกเลิกการติดตั้งแล้ว");
            return;
        }
        let result = match task {
            InstallTask::Cloudflared => install_cloudflared(&shared, &cancel).await,
            InstallTask::Demucs => install_demucs(&shared, &cancel).await,
            InstallTask::SherpaRuntime => install_sherpa_runtime(&shared, &cancel).await,
            InstallTask::SherpaModel(model) => install_sherpa_model(&shared, model, &cancel).await,
        };
        match result {
            Ok(()) => {
                eprintln!("[install] {} ติดตั้งเรียบร้อย", task.label());
                crate::state::refresh_dependencies(&shared).await;
            }
            Err(InstallError::Cancelled) => {
                finish_failed(&shared, "ยกเลิกการติดตั้งแล้ว — กดลองใหม่ได้");
                return;
            }
            Err(InstallError::Failed(msg)) => {
                eprintln!("[install] {} ล้มเหลว: {msg}", task.label());
                failures.push(format!("{}: {}", task.label(), msg));
            }
        }
    }

    if cancel.is_cancelled() {
        finish_failed(&shared, "ยกเลิกการติดตั้งแล้ว — กดลองใหม่ได้");
        return;
    }

    crate::state::refresh_dependencies(&shared).await;
    let deps = shared.deps.lock().unwrap().clone();
    let mut still_missing = Vec::new();
    let selected_model = shared.demucs_model();
    if let Some(model) = config::sherpa_model(&selected_model) {
        if !sherpa_available() {
            still_missing.push("Sherpa-ONNX".to_string());
        }
        if !sherpa_model_ready(model) {
            still_missing.push(format!("โมเดล {}", model.label()));
        }
    } else if !deps.demucs {
        still_missing.push("Demucs".to_string());
    }
    if !deps.cloudflared && !shared.config.no_tunnel {
        still_missing.push("cloudflared".to_string());
    }

    if failures.is_empty() && still_missing.is_empty() {
        finish_success(&shared, "ติดตั้งสำเร็จ — พร้อมใช้งานได้ทันที");
        eprintln!("[install] พร้อมใช้งานแล้ว");
    } else {
        let mut parts = failures;
        if !still_missing.is_empty() {
            parts.push(format!("ตรวจไม่พบ {} หลังติดตั้ง", still_missing.join(", ")));
        }
        finish_failed(&shared, &parts.join("\n"));
        eprintln!("[install] {}", parts.join(" | "));
    }
}

// ---------------------------------------------------------------------
// cloudflared
// ---------------------------------------------------------------------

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

async fn install_cloudflared(
    shared: &Arc<Shared>,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let asset = cloudflared_asset()?;
    set_progress(shared, Tool::Cloudflared, "กำลังดาวน์โหลด cloudflared...", 15);
    let url = format!(
        "https://github.com/cloudflare/cloudflared/releases/latest/download/{asset}"
    );
    let resp = tokio::select! {
        _ = cancel.cancelled() => return Err(InstallError::Cancelled),
        res = shared.http.get(&url).send() => res.map_err(|e| InstallError::Failed(format!("ดาวน์โหลด cloudflared ไม่สำเร็จ: {e}")))?,
    };
    let resp = resp
        .error_for_status()
        .map_err(|e| InstallError::Failed(format!("ดาวน์โหลด cloudflared ไม่สำเร็จ: {e}")))?;
    let bytes = tokio::select! {
        _ = cancel.cancelled() => return Err(InstallError::Cancelled),
        res = resp.bytes() => res.map_err(|e| InstallError::Failed(format!("อ่านไฟล์ cloudflared ไม่สำเร็จ: {e}")))?,
    };
    if cancel.is_cancelled() {
        return Err(InstallError::Cancelled);
    }

    set_progress(shared, Tool::Cloudflared, "กำลังเตรียมไฟล์ cloudflared...", 70);
    let target = managed_cloudflared_path();
    let temp_dir = app_data_dir()
        .join("tmp")
        .join(format!("cloudflared-{}", uuid::Uuid::new_v4()));

    let staging_result: Result<(), InstallError> = async {
        if asset.ends_with(".tgz") {
            tokio::fs::create_dir_all(&temp_dir)
                .await
                .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}")))?;
            let archive = temp_dir.join("cloudflared.tgz");
            tokio::fs::write(&archive, &bytes)
                .await
                .map_err(|e| InstallError::Failed(format!("บันทึกไฟล์ cloudflared ไม่สำเร็จ: {e}")))?;
            extract_tgz(&archive, &temp_dir, cancel).await?;
            let wanted = if cfg!(windows) { "cloudflared.exe" } else { "cloudflared" };
            let extracted = find_file_named(&temp_dir, wanted).ok_or_else(|| {
                InstallError::Failed("ไม่พบไฟล์ cloudflared ในแพ็กเกจที่ดาวน์โหลด".to_string())
            })?;
            place_binary(&extracted, &target).await?;
        } else {
            if let Some(dir) = target.parent() {
                tokio::fs::create_dir_all(dir)
                    .await
                    .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์สำหรับ cloudflared ไม่สำเร็จ: {e}")))?;
            }
            let staged = target.with_file_name(format!(
                ".cloudflared-download-{}",
                uuid::Uuid::new_v4()
            ));
            tokio::fs::write(&staged, &bytes)
                .await
                .map_err(|e| InstallError::Failed(format!("บันทึกไฟล์ cloudflared ไม่สำเร็จ: {e}")))?;
            set_executable(&staged)?;
            if target.exists() {
                let _ = tokio::fs::remove_file(&target).await;
            }
            tokio::fs::rename(&staged, &target)
                .await
                .map_err(|e| InstallError::Failed(format!("วางไฟล์ cloudflared ไม่สำเร็จ: {e}")))?;
        }
        Ok(())
    }
    .await;
    let _ = tokio::fs::remove_dir_all(&temp_dir).await;
    staging_result?;

    set_progress(shared, Tool::Cloudflared, "กำลังตรวจสอบ cloudflared...", 90);
    run_check(&target, &["--version"], Duration::from_secs(20), cancel).await
}

async fn extract_tgz(
    archive: &Path,
    dest: &Path,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let mut cmd = Command::new("tar");
    cmd.arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(dest)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let res = tokio::select! {
        _ = cancel.cancelled() => return Err(InstallError::Cancelled),
        res = tokio::time::timeout(Duration::from_secs(60), cmd.output()) => res,
    };
    let out = match res {
        Err(_) => return Err(InstallError::Failed("แตกไฟล์ cloudflared ใช้เวลานานเกินไป".to_string())),
        Ok(Err(e)) => return Err(InstallError::Failed(format!("แตกไฟล์ cloudflared ไม่สำเร็จ: {e}"))),
        Ok(Ok(out)) => out,
    };
    if out.status.success() {
        Ok(())
    } else {
        Err(InstallError::Failed(format!(
            "แตกไฟล์ cloudflared ไม่สำเร็จ: {}",
            tail_output(&out.stderr, &out.stdout)
        )))
    }
}

fn find_file_named(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?.flatten().collect::<Vec<_>>();
    for e in &entries {
        let p = e.path();
        if p.is_file() && p.file_name().and_then(|n| n.to_str()) == Some(name) {
            return Some(p);
        }
    }
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            if let Some(found) = find_file_named(&p, name) {
                return Some(found);
            }
        }
    }
    None
}

fn set_executable(path: &Path) -> Result<(), InstallError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(path)
            .map_err(|e| InstallError::Failed(format!("อ่านสิทธิ์ไฟล์ไม่สำเร็จ: {e}")))?
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms)
            .map_err(|e| InstallError::Failed(format!("ตั้งสิทธิ์ไฟล์ไม่สำเร็จ: {e}")))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

async fn place_binary(src: &Path, target: &Path) -> Result<(), InstallError> {
    if let Some(dir) = target.parent() {
        tokio::fs::create_dir_all(dir)
            .await
            .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์สำหรับติดตั้งไม่สำเร็จ: {e}")))?;
    }
    let staged = target.with_file_name(format!(
        ".{}-download-{}",
        target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("tool"),
        uuid::Uuid::new_v4()
    ));
    tokio::fs::copy(src, &staged)
        .await
        .map_err(|e| InstallError::Failed(format!("คัดลอกไฟล์ไม่สำเร็จ: {e}")))?;
    set_executable(&staged)?;
    if target.exists() {
        let _ = tokio::fs::remove_file(target).await;
    }
    tokio::fs::rename(&staged, target)
        .await
        .map_err(|e| InstallError::Failed(format!("วางไฟล์ไม่สำเร็จ: {e}")))?;
    Ok(())
}

// ---------------------------------------------------------------------
// Demucs
// ---------------------------------------------------------------------

struct PythonCmd {
    program: String,
    pre_args: Vec<String>,
}

impl PythonCmd {
    fn with_args(&self, args: &[&str]) -> Vec<String> {
        let mut out = self.pre_args.clone();
        out.extend(args.iter().map(|s| s.to_string()));
        out
    }
}

fn python_candidates() -> Vec<PythonCmd> {
    if cfg!(windows) {
        vec![
            PythonCmd { program: "py".into(), pre_args: vec!["-3".into()] },
            PythonCmd { program: "python".into(), pre_args: vec![] },
            PythonCmd { program: "python3".into(), pre_args: vec![] },
        ]
    } else {
        vec![
            PythonCmd { program: "python3".into(), pre_args: vec![] },
            PythonCmd { program: "python".into(), pre_args: vec![] },
            PythonCmd { program: "python3.13".into(), pre_args: vec![] },
            PythonCmd { program: "python3.12".into(), pre_args: vec![] },
            PythonCmd { program: "python3.11".into(), pre_args: vec![] },
            PythonCmd { program: "python3.10".into(), pre_args: vec![] },
            PythonCmd { program: "python3.9".into(), pre_args: vec![] },
        ]
    }
}

async fn find_python(cancel: &CancellationToken) -> Result<PythonCmd, InstallError> {
    let mut fallback: Option<PythonCmd> = None;
    for cand in python_candidates() {
        let ver = probe_python(&cand, cancel).await?;
        let Some((major, minor)) = ver else { continue };
        if major == 3 && minor >= PYTHON_MIN_MINOR {
            let preferred = minor <= PYTHON_PREFERRED_MAX_MINOR;
            if preferred {
                return Ok(cand);
            }
            if fallback.is_none() {
                fallback = Some(cand);
            }
        }
    }
    fallback.ok_or_else(|| {
        InstallError::Failed(
            "ไม่พบ Python 3.9 ขึ้นไปในเครื่อง — กรุณาติดตั้ง Python 3.9–3.13 แล้วกดลองอีกครั้ง"
                .to_string(),
        )
    })
}

async fn probe_python(
    cand: &PythonCmd,
    cancel: &CancellationToken,
) -> Result<Option<(u32, u32)>, InstallError> {
    let args = cand.with_args(&[
        "-c",
        "import sys; print('%d.%d' % sys.version_info[:2])",
    ]);
    let mut cmd = Command::new(&cand.program);
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let res = tokio::select! {
        _ = cancel.cancelled() => return Err(InstallError::Cancelled),
        res = tokio::time::timeout(Duration::from_secs(8), cmd.output()) => res,
    };
    let Ok(Ok(out)) = res else { return Ok(None) };
    if !out.status.success() {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next().unwrap_or("").trim();
    let mut parts = line.split('.');
    let major: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    if major == 0 {
        Ok(None)
    } else {
        Ok(Some((major, minor)))
    }
}

async fn install_demucs(
    shared: &Arc<Shared>,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    set_progress(shared, Tool::Demucs, "กำลังค้นหา Python สำหรับติดตั้ง Demucs...", 4);
    let python = find_python(cancel).await?;
    let venv = demucs_venv_dir();
    if let Some(parent) = venv.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์ข้อมูลแอปไม่สำเร็จ: {e}")))?;
    }

    set_progress(
        shared,
        Tool::Demucs,
        "กำลังสร้างสภาพแวดล้อม Python สำหรับ Demucs...",
        10,
    );
    run_streaming(
        shared,
        &python.program,
        &python.with_args(&["-m", "venv", &venv.to_string_lossy()]),
        Duration::from_secs(300),
        cancel,
    )
    .await?;

    let venv_python = if cfg!(windows) {
        venv.join("Scripts").join("python.exe")
    } else {
        venv.join("bin").join("python")
    };
    if !venv_python.is_file() {
        return Err(InstallError::Failed(format!(
            "สร้าง virtual environment ไม่สำเร็จ (ไม่พบ {})",
            venv_python.display()
        )));
    }
    let venv_python_str = venv_python.to_string_lossy().into_owned();

    set_progress(shared, Tool::Demucs, "กำลังอัปเดต pip...", 15);
    let pip_upgrade = run_streaming(
        shared,
        &venv_python_str,
        &[
            "-m".to_string(),
            "pip".to_string(),
            "install".to_string(),
            "--upgrade".to_string(),
            "--disable-pip-version-check".to_string(),
            "pip".to_string(),
        ],
        Duration::from_secs(300),
        cancel,
    )
    .await;
    match pip_upgrade {
        Err(InstallError::Cancelled) => return Err(InstallError::Cancelled),
        _ => {}
    }

    set_progress(
        shared,
        Tool::Demucs,
        "กำลังติดตั้ง PyTorch (CPU) — ดาวน์โหลดครั้งแรกอาจใช้เวลาสักครู่...",
        25,
    );
    run_streaming(
        shared,
        &venv_python_str,
        &[
            "-m".to_string(),
            "pip".to_string(),
            "install".to_string(),
            "--upgrade".to_string(),
            "--disable-pip-version-check".to_string(),
            "torch".to_string(),
            "--index-url".to_string(),
            "https://download.pytorch.org/whl/cpu".to_string(),
        ],
        Duration::from_secs(30 * 60),
        cancel,
    )
    .await?;

    set_progress(shared, Tool::Demucs, "กำลังติดตั้ง Demucs, numpy และ diffq...", 80);
    run_streaming(
        shared,
        &venv_python_str,
        &[
            "-m".to_string(),
            "pip".to_string(),
            "install".to_string(),
            "--upgrade".to_string(),
            "--disable-pip-version-check".to_string(),
            "demucs".to_string(),
            "numpy".to_string(),
            "diffq".to_string(),
        ],
        Duration::from_secs(20 * 60),
        cancel,
    )
    .await?;

    set_progress(shared, Tool::Demucs, "กำลังตรวจสอบ Demucs...", 94);
    let demucs = managed_demucs_path();
    if !demucs.is_file() {
        return Err(InstallError::Failed(format!(
            "ติดตั้งแล้วแต่ไม่พบคำสั่ง demucs ({})",
            demucs.display()
        )));
    }
    run_check(&demucs, &["--help"], Duration::from_secs(90), cancel).await?;
    set_progress(shared, Tool::Demucs, "Demucs พร้อมใช้งาน", 99);
    Ok(())
}

// ---------------------------------------------------------------------
// Sherpa-ONNX runtime + model downloads
// ---------------------------------------------------------------------

fn format_mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

async fn download_file(
    shared: &Arc<Shared>,
    tool: Tool,
    label: &str,
    url: &str,
    dest: &Path,
    pct_start: u8,
    pct_end: u8,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let mut resp = tokio::select! {
        _ = cancel.cancelled() => return Err(InstallError::Cancelled),
        res = shared.http.get(url).send() => res
            .map_err(|e| InstallError::Failed(format!("ดาวน์โหลด{label}ไม่สำเร็จ: {e}")))?,
    };
    if !resp.status().is_success() {
        return Err(InstallError::Failed(format!(
            "ดาวน์โหลด{label}ไม่สำเร็จ: เซิร์ฟเวอร์ตอบ {}",
            resp.status()
        )));
    }
    let total = resp.content_length().unwrap_or(0);
    if let Some(dir) = dest.parent() {
        tokio::fs::create_dir_all(dir)
            .await
            .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์สำหรับ{label}ไม่สำเร็จ: {e}")))?;
    }
    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|e| InstallError::Failed(format!("สร้างไฟล์{label}ไม่สำเร็จ: {e}")))?;
    let span = pct_end.saturating_sub(pct_start) as f64;
    let mut downloaded: u64 = 0;
    let mut last_pct = 0u8;
    loop {
        let chunk = tokio::select! {
            _ = cancel.cancelled() => return Err(InstallError::Cancelled),
            res = resp.chunk() => res
                .map_err(|e| InstallError::Failed(format!("อ่านข้อมูล{label}ไม่สำเร็จ: {e}")))?,
        };
        let Some(bytes) = chunk else { break };
        if bytes.is_empty() {
            continue;
        }
        file.write_all(&bytes)
            .await
            .map_err(|e| InstallError::Failed(format!("บันทึกไฟล์{label}ไม่สำเร็จ: {e}")))?;
        downloaded += bytes.len() as u64;
        if total > 0 {
            let frac = (downloaded as f64 / total as f64).clamp(0.0, 1.0);
            let pct = pct_start + (span * frac).round() as u8;
            if pct != last_pct {
                last_pct = pct;
                set_progress(
                    shared,
                    tool,
                    &format!("กำลังดาวน์โหลด{label}... {} / {}", format_mb(downloaded), format_mb(total)),
                    pct,
                );
            }
        }
    }
    file.flush()
        .await
        .map_err(|e| InstallError::Failed(format!("บันทึกไฟล์{label}ไม่สำเร็จ: {e}")))?;
    if total > 0 && downloaded != total {
        return Err(InstallError::Failed(format!(
            "ดาวน์โหลด{label}ไม่ครบ ({}/{} bytes)",
            downloaded, total
        )));
    }
    Ok(())
}

async fn extract_bz2(
    archive: &Path,
    dest: &Path,
    label: &str,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let mut cmd = Command::new("tar");
    cmd.arg("-xjf")
        .arg(archive)
        .arg("-C")
        .arg(dest)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let res = tokio::select! {
        _ = cancel.cancelled() => return Err(InstallError::Cancelled),
        res = tokio::time::timeout(Duration::from_secs(180), cmd.output()) => res,
    };
    let out = match res {
        Err(_) => return Err(InstallError::Failed(format!("แตกไฟล์{label}ใช้เวลานานเกินไป"))),
        Ok(Err(e)) => return Err(InstallError::Failed(format!("แตกไฟล์{label}ไม่สำเร็จ: {e}"))),
        Ok(Ok(out)) => out,
    };
    if out.status.success() {
        Ok(())
    } else {
        Err(InstallError::Failed(format!(
            "แตกไฟล์{label}ไม่สำเร็จ: {}",
            tail_output(&out.stderr, &out.stdout)
        )))
    }
}

fn err_text(e: InstallError) -> Result<(), String> {
    match e {
        InstallError::Cancelled => Err("ยกเลิกแล้ว".to_string()),
        InstallError::Failed(msg) => Err(msg),
    }
}

/// Download and install the managed Sherpa-ONNX runtime if missing.
async fn install_sherpa_runtime(
    shared: &Arc<Shared>,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let asset = sherpa_asset()?;
    let url = format!("{SHERPA_RELEASE_BASE}/{SHERPA_ONNX_VERSION}/{asset}");
    let temp_dir = app_data_dir()
        .join("tmp")
        .join(format!("sherpa-{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}")))?;
    let archive = temp_dir.join(&asset);

    let staging: Result<(), InstallError> = async {
        set_progress(shared, Tool::Sherpa, "กำลังดาวน์โหลด Sherpa-ONNX...", 5);
        download_file(
            shared,
            Tool::Sherpa,
            " Sherpa-ONNX ",
            &url,
            &archive,
            5,
            55,
            cancel,
        )
        .await?;

        set_progress(shared, Tool::Sherpa, "กำลังแตกไฟล์ Sherpa-ONNX...", 60);
        let extract_dir = temp_dir.join("extract");
        tokio::fs::create_dir_all(&extract_dir)
            .await
            .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์แตกไฟล์ไม่สำเร็จ: {e}")))?;
        extract_bz2(&archive, &extract_dir, " Sherpa-ONNX ", cancel).await?;
        let wanted_exe = if cfg!(windows) {
            "sherpa-onnx-offline-source-separation.exe"
        } else {
            "sherpa-onnx-offline-source-separation"
        };
        let exe = find_file_named(&extract_dir, wanted_exe).ok_or_else(|| {
            InstallError::Failed("ไม่พบโปรแกรม source separation ในแพ็กเกจ Sherpa-ONNX".to_string())
        })?;
        let root = exe
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| InstallError::Failed("โครงสร้างแพ็กเกจ Sherpa-ONNX ไม่ถูกต้อง".to_string()))?;

        let target = sherpa_dir();
        if target.exists() {
            tokio::fs::remove_dir_all(&target)
                .await
                .map_err(|e| InstallError::Failed(format!("ลบไฟล์ Sherpa-ONNX เดิมไม่สำเร็จ: {e}")))?;
        }
        tokio::fs::rename(root, &target)
            .await
            .map_err(|e| InstallError::Failed(format!("วางไฟล์ Sherpa-ONNX ไม่สำเร็จ: {e}")))?;
        Ok(())
    }
    .await;
    let _ = tokio::fs::remove_dir_all(&temp_dir).await;
    staging?;

    if !sherpa_available() {
        return Err(InstallError::Failed(
            "ติดตั้ง Sherpa-ONNX แล้วแต่ยังไม่พบโปรแกรม".to_string(),
        ));
    }
    set_progress(shared, Tool::Sherpa, "กำลังตรวจสอบ Sherpa-ONNX...", 90);
    let check_program = managed_sherpa_version_program();
    if file_ready(&check_program) {
        run_check(&check_program, &[], Duration::from_secs(20), cancel).await?;
    } else {
        run_check(&managed_sherpa_program(), &["--help"], Duration::from_secs(20), cancel).await?;
    }
    set_progress(shared, Tool::Sherpa, "Sherpa-ONNX พร้อมใช้งาน", 99);
    eprintln!("[sherpa] ติดตั้ง Sherpa-ONNX {SHERPA_ONNX_VERSION} เรียบร้อย");
    Ok(())
}

/// Download the selected Sherpa-ONNX source-separation model if missing.
async fn install_sherpa_model(
    shared: &Arc<Shared>,
    model: SherpaModel,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let temp_dir = app_data_dir()
        .join("tmp")
        .join(format!("sherpa-model-{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .map_err(|e| InstallError::Failed(format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}")))?;

    let staging: Result<(), InstallError> = async {
        match model {
            SherpaModel::Spleeter2Stems => {
                let url = format!("{SHERPA_MODEL_BASE}/{SPLEETER_2STEMS_ARCHIVE}");
                let archive = temp_dir.join(SPLEETER_2STEMS_ARCHIVE);
                set_progress(
                    shared,
                    Tool::SherpaModel,
                    "กำลังดาวน์โหลดโมเดล Spleeter 2-stems...",
                    5,
                );
                download_file(
                    shared,
                    Tool::SherpaModel,
                    "โมเดล Spleeter 2-stems ",
                    &url,
                    &archive,
                    5,
                    75,
                    cancel,
                )
                .await?;
                set_progress(
                    shared,
                    Tool::SherpaModel,
                    "กำลังแตกไฟล์โมเดล Spleeter 2-stems...",
                    80,
                );
                let extract_dir = temp_dir.join("extract");
                tokio::fs::create_dir_all(&extract_dir).await.map_err(|e| {
                    InstallError::Failed(format!("สร้างโฟลเดอร์แตกไฟล์ไม่สำเร็จ: {e}"))
                })?;
                extract_bz2(&archive, &extract_dir, "โมเดล Spleeter 2-stems ", cancel).await?;
                let vocals = find_file_named(&extract_dir, "vocals.fp16.onnx").ok_or_else(|| {
                    InstallError::Failed("ไม่พบไฟล์ vocals.fp16.onnx ในโมเดล Spleeter".to_string())
                })?;
                let accompaniment =
                    find_file_named(&extract_dir, "accompaniment.fp16.onnx").ok_or_else(|| {
                        InstallError::Failed(
                            "ไม่พบไฟล์ accompaniment.fp16.onnx ในโมเดล Spleeter".to_string(),
                        )
                    })?;
                let dest_dir = spleeter_model_dir();
                if dest_dir.exists() {
                    tokio::fs::remove_dir_all(&dest_dir).await.map_err(|e| {
                        InstallError::Failed(format!("ลบโมเดล Spleeter เดิมไม่สำเร็จ: {e}"))
                    })?;
                }
                tokio::fs::create_dir_all(&dest_dir).await.map_err(|e| {
                    InstallError::Failed(format!("สร้างโฟลเดอร์โมเดล Spleeter ไม่สำเร็จ: {e}"))
                })?;
                tokio::fs::copy(&vocals, spleeter_vocals_path())
                    .await
                    .map_err(|e| InstallError::Failed(format!("วางไฟล์ vocals โมเดลไม่สำเร็จ: {e}")))?;
                tokio::fs::copy(&accompaniment, spleeter_accompaniment_path())
                    .await
                    .map_err(|e| {
                        InstallError::Failed(format!("วางไฟล์ accompaniment โมเดลไม่สำเร็จ: {e}"))
                    })?;
            }
            SherpaModel::UvrMdxnet9482 => {
                let url = format!("{SHERPA_MODEL_BASE}/{UVR_MDXNET_9482_FILE}");
                let temp_file = temp_dir.join(UVR_MDXNET_9482_FILE);
                set_progress(
                    shared,
                    Tool::SherpaModel,
                    "กำลังดาวน์โหลดโมเดล UVR_MDXNET_9482...",
                    5,
                );
                download_file(
                    shared,
                    Tool::SherpaModel,
                    "โมเดล UVR_MDXNET_9482 ",
                    &url,
                    &temp_file,
                    5,
                    95,
                    cancel,
                )
                .await?;
                let dest = uvr_model_path();
                if let Some(dir) = dest.parent() {
                    tokio::fs::create_dir_all(dir).await.map_err(|e| {
                        InstallError::Failed(format!("สร้างโฟลเดอร์โมเดล UVR ไม่สำเร็จ: {e}"))
                    })?;
                }
                if dest.exists() {
                    let _ = tokio::fs::remove_file(&dest).await;
                }
                if tokio::fs::rename(&temp_file, &dest).await.is_err() {
                    tokio::fs::copy(&temp_file, &dest).await.map_err(|e| {
                        InstallError::Failed(format!("วางไฟล์โมเดล UVR ไม่สำเร็จ: {e}"))
                    })?;
                }
            }
        }
        Ok(())
    }
    .await;
    let _ = tokio::fs::remove_dir_all(&temp_dir).await;
    staging?;

    if !sherpa_model_ready(model) {
        return Err(InstallError::Failed(format!(
            "ดาวน์โหลดโมเดล {} แล้วแต่ยังตรวจไม่พบไฟล์โมเดล",
            model.label()
        )));
    }
    set_progress(
        shared,
        Tool::SherpaModel,
        &format!("โมเดล {} พร้อมใช้งาน", model.label()),
        99,
    );
    eprintln!("[sherpa] โมเดล {} พร้อมใช้งาน", model.label());
    Ok(())
}

/// Make sure the runtime and selected model exist before separating a song.
/// Uses the same lock as the background installer so concurrent downloads do not collide.
pub async fn ensure_sherpa_ready(
    shared: &Arc<Shared>,
    model: SherpaModel,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let _guard = tokio::select! {
        _ = cancel.cancelled() => return Err("ยกเลิกแล้ว".to_string()),
        guard = shared.install_lock.lock() => guard,
    };
    if !sherpa_available() {
        install_sherpa_runtime(shared, cancel)
            .await
            .or_else(err_text)?;
    }
    if !sherpa_model_ready(model) {
        install_sherpa_model(shared, model, cancel)
            .await
            .or_else(err_text)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------
// Process helpers
// ---------------------------------------------------------------------

fn clean_line(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if ('@'..='~').contains(&nc) {
                        break;
                    }
                }
            }
        } else if c == '\r' || c == '\n' {
            // Drop line breaks inside streamed progress output.
        } else {
            out.push(c);
        }
    }
    out.trim().chars().take(240).collect()
}

fn tail_output(stderr: &[u8], stdout: &[u8]) -> String {
    let text = if stderr.is_empty() {
        String::from_utf8_lossy(stdout)
    } else {
        String::from_utf8_lossy(stderr)
    };
    let lines: Vec<String> = text
        .lines()
        .map(clean_line)
        .filter(|l| !l.is_empty())
        .collect();
    let start = lines.len().saturating_sub(4);
    let joined = lines[start..].join(" | ");
    joined.chars().take(420).collect()
}

fn spawn_reader<R: AsyncRead + Unpin + Send + 'static>(
    reader: R,
    tx: tokio::sync::mpsc::UnboundedSender<String>,
) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(reader).lines();
        loop {
            match lines.next_line().await {
                Ok(Some(line)) => {
                    if tx.send(line).is_err() {
                        break;
                    }
                }
                _ => break,
            }
        }
    });
}

async fn run_streaming(
    shared: &Arc<Shared>,
    program: &str,
    args: &[String],
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            InstallError::Failed(format!("ไม่พบคำสั่ง {program}"))
        } else {
            InstallError::Failed(format!("เริ่ม {program} ไม่สำเร็จ: {e}"))
        }
    })?;

    let some_stdout = child.stdout.take();
    let some_stderr = child.stderr.take();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let mut readers = 0usize;
    if let Some(stdout) = some_stdout {
        spawn_reader(stdout, tx.clone());
        readers += 1;
    }
    if let Some(stderr) = some_stderr {
        spawn_reader(stderr, tx.clone());
        readers += 1;
    }
    drop(tx);

    let recent: Arc<Mutex<VecDeque<String>>> = Arc::new(Mutex::new(VecDeque::new()));
    let pump_shared = shared.clone();
    let pump_recent = recent.clone();
    let pump = tokio::spawn(async move {
        while let Some(line) = rx.recv().await {
            let clean = clean_line(&line);
            if clean.is_empty() {
                continue;
            }
            set_detail(&pump_shared, &clean);
            let mut guard = pump_recent.lock().unwrap();
            guard.push_back(clean);
            while guard.len() > 6 {
                guard.pop_front();
            }
        }
    });

    let deadline = tokio::time::Instant::now() + timeout;
    let status = tokio::select! {
        _ = cancel.cancelled() => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            return Err(InstallError::Cancelled);
        }
        res = tokio::time::timeout_at(deadline, child.wait()) => {
            match res {
                Err(_) => {
                    let _ = child.kill().await;
                    let _ = child.wait().await;
                    return Err(InstallError::Failed("ใช้เวลานานเกินไป".to_string()));
                }
                Ok(Err(e)) => return Err(InstallError::Failed(format!("รอคำสั่งไม่สำเร็จ: {e}"))),
                Ok(Ok(status)) => status,
            }
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(2), pump).await;
    let _ = readers;

    if status.success() {
        Ok(())
    } else {
        let detail = {
            let guard = recent.lock().unwrap();
            guard.iter().cloned().collect::<Vec<_>>().join(" | ")
        };
        let detail = if detail.is_empty() {
            format!("ออกด้วยสถานะ {:?}", status.code())
        } else {
            detail
        };
        Err(InstallError::Failed(detail))
    }
}

async fn run_check(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let res = tokio::select! {
        _ = cancel.cancelled() => return Err(InstallError::Cancelled),
        res = tokio::time::timeout(timeout, cmd.output()) => res,
    };
    let out = match res {
        Err(_) => return Err(InstallError::Failed("ใช้เวลานานเกินไปตอนตรวจสอบ".to_string())),
        Ok(Err(e)) => return Err(InstallError::Failed(format!("เริ่มคำสั่งไม่สำเร็จ: {e}"))),
        Ok(Ok(out)) => out,
    };
    if out.status.success() {
        Ok(())
    } else {
        let detail = tail_output(&out.stderr, &out.stdout);
        Err(InstallError::Failed(if detail.is_empty() {
            format!("ออกด้วยสถานะ {:?}", out.status.code())
        } else {
            detail
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloudflared_asset_is_known() {
        let asset = cloudflared_asset();
        assert!(asset.is_ok(), "current platform should have an asset");
    }

    #[test]
    fn sherpa_asset_is_known() {
        let asset = sherpa_asset();
        assert!(asset.is_ok(), "current platform should have a Sherpa-ONNX asset");
        assert!(asset.unwrap().ends_with(".tar.bz2"));
    }

    #[test]
    fn clean_line_strips_ansi_and_control() {
        assert_eq!(clean_line("\u{1b}[31mDownloading\u{1b}[0m torch\r"), "Downloading torch");
    }
}
