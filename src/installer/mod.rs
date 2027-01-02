//! Automatic installation of external tools: ffmpeg, vocal separation (ONNX
//! Runtime + models) and cloudflared.

mod cloudflared;
mod ffmpeg;
mod lyric_sync;
mod paths;
mod process;
mod sing;
mod soundfont;

use std::sync::Arc;

use serde::Serialize;
use tokio_util::sync::CancellationToken;

use crate::sing::{Model, files};
use crate::state::{Shared, refresh_dependencies};

pub use ffmpeg::ensure_ffmpeg_ready;
pub use lyric_sync::ensure_lyric_sync_ready;
pub use paths::{app_data_dir, resolve_cloudflared, resolve_ffmpeg};
use process::or_cancelled;
pub use sing::{ensure_beat_ready, ensure_openthai_ready, ensure_separation_ready, remove_damaged};
pub use soundfont::ensure_soundfont_ready;

/// Something the installer can set up.
#[derive(Clone, Copy, Debug)]
enum Tool {
    Cloudflared,
    Ffmpeg,
    LyricSync,
    Separation,
    SoundFont,
}

impl Tool {
    fn key(self) -> &'static str {
        match self {
            Tool::Cloudflared => "cloudflared",
            Tool::Ffmpeg => "ffmpeg",
            Tool::LyricSync => "lyric_sync",
            Tool::Separation => "separation",
            Tool::SoundFont => "soundfont",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tool::Cloudflared => "cloudflared",
            Tool::Ffmpeg => "ffmpeg",
            Tool::LyricSync => "ตัวฟังเสียงร้อง",
            Tool::Separation => "ตัวตัดเสียงร้อง",
            Tool::SoundFont => "ชุดเสียงดนตรี",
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
    st.progress = progress.min(100);
    st.error = None;
}

fn finish_success(shared: &Shared, message: &str) {
    let mut st = shared.install.lock().unwrap();
    st.status = InstallStatus::Success;
    st.message = message.to_string();
    st.progress = 100;
    st.error = None;
    st.cancel = None;
    st.tool = None;
}

fn finish_failed(shared: &Shared, error: &str) {
    let mut st = shared.install.lock().unwrap();
    st.status = InstallStatus::Failed;
    st.message = "ติดตั้งอัตโนมัติไม่สำเร็จ".to_string();
    st.error = Some(error.to_string());
    st.cancel = None;
}

/// Tools the current settings need that are not usable yet.
fn missing_tools(shared: &Shared) -> Vec<Tool> {
    let deps = shared.deps.lock().unwrap().clone();
    let mut missing = Vec::new();
    if !deps.cloudflared && !shared.config.no_tunnel {
        missing.push(Tool::Cloudflared);
    }
    if !files::installed(shared.separation_model()) {
        missing.push(Tool::Separation);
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
    let model = shared.separation_model();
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
    model: &'static Model,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    match tool {
        Tool::Cloudflared => cloudflared::install(shared, cancel).await,
        Tool::Ffmpeg => ffmpeg::install(shared, cancel).await,
        // Only downloaded once a song needs it, in that song's language.
        Tool::LyricSync => Ok(()),
        Tool::Separation => sing::install(shared, model, cancel).await,
        Tool::SoundFont => soundfont::install(shared, cancel).await.map(drop),
    }
}
