//! Where managed tools and models live, and how configured programs resolve.

use std::path::{Path, PathBuf};

use crate::config::{CLOUDFLARED_DEFAULT, FFMPEG_DEFAULT};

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

pub(super) fn managed_cloudflared_path() -> PathBuf {
    app_data_dir().join("bin").join(exe("cloudflared"))
}

pub(super) fn managed_ffmpeg_path() -> PathBuf {
    app_data_dir().join("bin").join(exe("ffmpeg"))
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

pub fn resolve_ffmpeg(configured: &str) -> String {
    resolve_tool(configured, FFMPEG_DEFAULT, &managed_ffmpeg_path())
}

pub fn resolve_cloudflared(configured: &str) -> String {
    resolve_tool(configured, CLOUDFLARED_DEFAULT, &managed_cloudflared_path())
}
