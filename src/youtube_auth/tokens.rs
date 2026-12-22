//! Persisted OAuth tokens.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use innertube_rs::OAuth2Tokens;
use serde::{Deserialize, Serialize};

use crate::installer::app_data_dir;

pub fn tokens_path() -> PathBuf {
    app_data_dir().join("youtube_oauth.json")
}

/// Old cookie-exchange file from previous versions; deleted when cleaning up.
pub fn legacy_cookies_path() -> PathBuf {
    app_data_dir().join("youtube_cookies.txt")
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    /// Unix seconds when `access_token` expires.
    pub expires_at: i64,
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
}

impl Tokens {
    pub fn to_oauth_tokens(&self) -> Option<OAuth2Tokens> {
        if self.access_token.trim().is_empty() || self.refresh_token.trim().is_empty() {
            return None;
        }
        Some(OAuth2Tokens {
            access_token: self.access_token.clone(),
            refresh_token: self.refresh_token.clone(),
            expiry_date: self.expires_at.to_string(),
            token_type: Some("Bearer".to_string()),
            scope: None,
        })
    }
}

fn restrict_permissions(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("ตั้งสิทธิ์ไฟล์ {} ไม่สำเร็จ: {e}", path.display()))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

pub fn load_tokens(path: &Path) -> Option<Tokens> {
    let text = std::fs::read_to_string(path).ok()?;
    let tokens: Tokens = serde_json::from_str(&text).ok()?;
    if tokens.refresh_token.trim().is_empty() {
        return None;
    }
    Some(tokens)
}

pub fn save_tokens(path: &Path, tokens: &Tokens) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("สร้างโฟลเดอร์เก็บข้อมูลล็อกอินไม่สำเร็จ: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(tokens).map_err(|e| format!("แปลงข้อมูลล็อกอินไม่สำเร็จ: {e}"))?;
    std::fs::write(path, json.as_bytes())
        .map_err(|e| format!("บันทึกข้อมูลล็อกอิน YouTube ไม่สำเร็จ: {e}"))?;
    restrict_permissions(path)
}

pub fn remove_auth_files() {
    let _ = std::fs::remove_file(tokens_path());
    let _ = std::fs::remove_file(legacy_cookies_path());
}
