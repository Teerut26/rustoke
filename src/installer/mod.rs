//! Automatic installation of external tools: ffmpeg, Sherpa-ONNX + models,
//! Demucs and cloudflared.

mod cloudflared;
mod demucs;
mod ffmpeg;
mod paths;
mod process;
mod sherpa;

use std::sync::Arc;

use serde::Serialize;
use tokio_util::sync::CancellationToken;

use crate::config::{self, SherpaModel};
use crate::state::{Shared, refresh_dependencies};

pub use demucs::ensure_demucs_diffq;
pub use ffmpeg::ensure_ffmpeg_ready;
use paths::sherpa_model_ready;
pub use paths::{
    app_data_dir, managed_sherpa_program, model_needs_diffq, resolve_cloudflared, resolve_demucs,
    resolve_ffmpeg, sherpa_available, sherpa_ready_for, spleeter_accompaniment_path,
    spleeter_vocals_path, uvr_model_path,
};
use process::or_cancelled;
pub use sherpa::ensure_sherpa_ready;

/// Something the installer can set up.
#[derive(Clone, Copy, Debug)]
enum Tool {
    Cloudflared,
    Demucs,
    Ffmpeg,
    Sherpa,
    SherpaModel,
}

impl Tool {
    fn key(self) -> &'static str {
        match self {
            Tool::Cloudflared => "cloudflared",
            Tool::Demucs => "demucs",
            Tool::Ffmpeg => "ffmpeg",
            Tool::Sherpa => "sherpa-onnx",
            Tool::SherpaModel => "sherpa-model",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tool::Cloudflared => "cloudflared",
            Tool::Demucs => "Demucs",
            Tool::Ffmpeg => "ffmpeg",
            Tool::Sherpa => "Sherpa-ONNX",
            Tool::SherpaModel => "โมเดลแยกเสียง Sherpa-ONNX",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallStatus {
    #[default]
    Idle,
    Installing,
    Success,
    Failed,
}

#[derive(Default)]
pub struct InstallState {
    status: InstallStatus,
    tool: Option<&'static str>,
    message: String,
    detail: Option<String>,
    progress: u8,
    error: Option<String>,
    cancel: Option<CancellationToken>,
}

impl InstallState {
    pub fn to_dto(&self) -> InstallDto {
        InstallDto {
            status: self.status,
            tool: self.tool,
            message: self.message.clone(),
            detail: self.detail.clone(),
            progress: self.progress,
            error: self.error.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct InstallDto {
    pub status: InstallStatus,
    pub tool: Option<&'static str>,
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

impl From<InstallError> for String {
    fn from(e: InstallError) -> Self {
        match e {
            InstallError::Cancelled => "ยกเลิกแล้ว".to_string(),
            InstallError::Failed(msg) => msg,
        }
    }
}

pub fn start(shared: Arc<Shared>) -> Result<(), String> {
    let token = {
        let mut st = shared.install.lock().unwrap();
        if st.status == InstallStatus::Installing {
            return Err("กำลังติดตั้งอัตโนมัติอยู่แล้ว".to_string());
        }
        let token = CancellationToken::new();
        *st = InstallState {
            status: InstallStatus::Installing,
            message: "กำลังเตรียมการติดตั้ง...".to_string(),
            progress: 1,
            cancel: Some(token.clone()),
            ..InstallState::default()
        };
        token
    };
    shared.spawn_bg(run_install(shared.clone(), token));
    Ok(())
}

pub fn cancel(shared: &Shared) {
    let token = {
        let mut st = shared.install.lock().unwrap();
        if st.status != InstallStatus::Installing {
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
    if st.status != InstallStatus::Installing {
        return;
    }
    st.tool = Some(tool.key());
    st.message = message.to_string();
    st.detail = None;
    st.progress = progress.min(100);
    st.error = None;
}

fn set_detail(shared: &Shared, line: &str) {
    let mut st = shared.install.lock().unwrap();
    if st.status != InstallStatus::Installing {
        return;
    }
    let clean: String = line.chars().take(180).collect();
    if !clean.is_empty() {
        st.detail = Some(clean);
    }
}

fn finish_success(shared: &Shared, message: &str) {
    let mut st = shared.install.lock().unwrap();
    st.status = InstallStatus::Success;
    st.message = message.to_string();
    st.detail = None;
    st.progress = 100;
    st.error = None;
    st.cancel = None;
    st.tool = None;
}

fn finish_failed(shared: &Shared, error: &str) {
    let mut st = shared.install.lock().unwrap();
    st.status = InstallStatus::Failed;
    st.message = "ติดตั้งอัตโนมัติไม่สำเร็จ".to_string();
    st.detail = None;
    st.error = Some(error.to_string());
    st.cancel = None;
}

/// Tools the current settings need that are not usable yet.
fn missing_tools(shared: &Shared) -> Vec<Tool> {
    let deps = shared.deps.lock().unwrap().clone();
    let mut missing = Vec::new();
    if !deps.ffmpeg {
        missing.push(Tool::Ffmpeg);
    }
    if !deps.cloudflared && !shared.config.no_tunnel {
        missing.push(Tool::Cloudflared);
    }
    match config::sherpa_model(&shared.demucs_model()) {
        Some(model) => {
            if !sherpa_available() {
                missing.push(Tool::Sherpa);
            }
            if !sherpa_model_ready(model) {
                missing.push(Tool::SherpaModel);
            }
        }
        None if !deps.demucs => missing.push(Tool::Demucs),
        None => {}
    }
    missing
}

async fn run_install(shared: Arc<Shared>, cancel: CancellationToken) {
    match install_missing(&shared, &cancel).await {
        Ok(message) => {
            finish_success(&shared, message);
            eprintln!("[install] พร้อมใช้งานแล้ว");
        }
        Err(InstallError::Cancelled) => {
            finish_failed(&shared, "ยกเลิกการติดตั้งแล้ว — กดลองใหม่ได้");
        }
        Err(InstallError::Failed(error)) => {
            finish_failed(&shared, &error);
            eprintln!("[install] {}", error.replace('\n', " | "));
        }
    }
}

/// Install everything missing; one failed tool does not stop the others.
async fn install_missing(
    shared: &Arc<Shared>,
    cancel: &CancellationToken,
) -> Result<&'static str, InstallError> {
    let _guard = or_cancelled(cancel, shared.install_lock.lock()).await?;
    let tools = missing_tools(shared);
    if tools.is_empty() {
        return Ok("ทุกอย่างพร้อมใช้งานแล้ว");
    }
    // Keep installing the model that was selected when the work was planned.
    let model = config::sherpa_model(&shared.demucs_model());
    let mut problems: Vec<String> = Vec::new();
    for tool in tools {
        if cancel.is_cancelled() {
            return Err(InstallError::Cancelled);
        }
        match install_tool(shared, tool, model, cancel).await {
            Ok(()) => eprintln!("[install] {} ติดตั้งเรียบร้อย", tool.label()),
            Err(InstallError::Cancelled) => return Err(InstallError::Cancelled),
            Err(InstallError::Failed(msg)) => {
                eprintln!("[install] {} ล้มเหลว: {msg}", tool.label());
                problems.push(format!("{}: {msg}", tool.label()));
            }
        }
        refresh_dependencies(shared).await;
    }

    let still_missing = missing_tools(shared);
    if !still_missing.is_empty() {
        let names: Vec<&str> = still_missing.into_iter().map(Tool::label).collect();
        problems.push(format!("ตรวจไม่พบ {} หลังติดตั้ง", names.join(", ")));
    }
    if problems.is_empty() {
        Ok("ติดตั้งสำเร็จ — พร้อมใช้งานได้ทันที")
    } else {
        Err(InstallError::Failed(problems.join("\n")))
    }
}

async fn install_tool(
    shared: &Shared,
    tool: Tool,
    model: Option<SherpaModel>,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    match (tool, model) {
        (Tool::Cloudflared, _) => cloudflared::install(shared, cancel).await,
        (Tool::Ffmpeg, _) => ffmpeg::install(shared, cancel).await,
        (Tool::Demucs, _) => demucs::install(shared, cancel).await,
        (Tool::Sherpa, _) => sherpa::install_runtime(shared, cancel).await,
        (Tool::SherpaModel, Some(model)) => sherpa::install_model(shared, model, cancel).await,
        // The user switched to a Demucs model in the meantime.
        (Tool::SherpaModel, None) => Ok(()),
    }
}
