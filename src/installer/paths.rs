//! Where managed tools and models live, and how configured programs resolve.

use std::path::{Path, PathBuf};

use crate::config::{CLOUDFLARED_DEFAULT, DEMUCS_DEFAULT, FFMPEG_DEFAULT, SherpaModel};

/// Non-blank environment variable as a path.
fn env_dir(name: &str) -> Option<PathBuf> {
    let value = std::env::var(name).ok()?;
    (!value.trim().is_empty()).then(|| PathBuf::from(value))
}

pub fn app_data_dir() -> PathBuf {
    let platform_dir = || {
        if cfg!(target_os = "macos") {
            env_dir("HOME").map(|home| home.join("Library/Application Support/rustoke"))
        } else if cfg!(windows) {
            env_dir("LOCALAPPDATA").map(|dir| dir.join("rustoke"))
        } else {
            None
        }
    };
    env_dir("RUSTOKE_DATA_DIR")
        .or_else(platform_dir)
        .or_else(|| env_dir("XDG_DATA_HOME").map(|dir| dir.join("rustoke")))
        .or_else(|| env_dir("HOME").map(|home| home.join(".local/share/rustoke")))
        .unwrap_or_else(|| std::env::temp_dir().join("rustoke-data"))
}

/// `name` with the platform's executable suffix.
pub(super) fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

pub(super) fn demucs_venv_dir() -> PathBuf {
    app_data_dir().join("demucs-venv")
}

fn venv_program(name: &str) -> PathBuf {
    let bin = if cfg!(windows) { "Scripts" } else { "bin" };
    demucs_venv_dir().join(bin).join(exe(name))
}

pub(super) fn managed_demucs_path() -> PathBuf {
    venv_program("demucs")
}

pub(super) fn venv_python_path() -> PathBuf {
    venv_program("python")
}

/// The managed venv's Python interpreter, when a managed Demucs install exists.
pub(super) fn managed_demucs_python() -> Option<PathBuf> {
    let python = venv_python_path();
    (python.is_file() && managed_demucs_path().is_file()).then_some(python)
}

/// Quantized Demucs models (e.g. `mdx_q`, `mdx_extra_q`) need the `diffq` package.
pub fn model_needs_diffq(model: &str) -> bool {
    model.trim().ends_with("_q")
}

pub(super) fn managed_cloudflared_path() -> PathBuf {
    app_data_dir().join("bin").join(exe("cloudflared"))
}

pub(super) fn managed_ffmpeg_path() -> PathBuf {
    app_data_dir().join("bin").join(exe("ffmpeg"))
}

pub(super) const SHERPA_PROGRAM: &str = "sherpa-onnx-offline-source-separation";
pub(super) const UVR_MDXNET_9482_FILE: &str = "UVR_MDXNET_9482.onnx";

pub(super) fn sherpa_dir() -> PathBuf {
    app_data_dir().join("sherpa-onnx")
}

pub fn managed_sherpa_program() -> PathBuf {
    sherpa_dir().join("bin").join(exe(SHERPA_PROGRAM))
}

pub(super) fn managed_sherpa_version_program() -> PathBuf {
    sherpa_dir().join("bin").join(exe("sherpa-onnx-version"))
}

fn sherpa_models_dir() -> PathBuf {
    app_data_dir().join("sherpa-onnx-models")
}

pub(super) fn spleeter_model_dir() -> PathBuf {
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

pub(super) fn file_ready(path: &Path) -> bool {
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

fn program_available(program: &str) -> bool {
    let path = Path::new(program);
    if path.components().count() > 1 {
        return path.is_file();
    }
    let dirs = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&dirs)
        .any(|dir| dir.join(program).is_file() || dir.join(exe(program)).is_file())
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

pub fn resolve_ffmpeg(configured: &str) -> String {
    resolve_tool(configured, FFMPEG_DEFAULT, &managed_ffmpeg_path())
}

pub fn resolve_cloudflared(configured: &str) -> String {
    resolve_tool(configured, CLOUDFLARED_DEFAULT, &managed_cloudflared_path())
}
