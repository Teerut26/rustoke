//! YouTube login via the Smart TV device-code flow.
//!
//! The user opens the verification URL on a phone/computer and enters the short
//! code shown in the app. Google then issues OAuth2 tokens for the YouTube on TV
//! client (the same flow YouTube.js / Liner use). The tokens are used directly
//! with `innertube-rs` — no browser cookies are minted or exchanged.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use innertube_rs::constants::clients;
use innertube_rs::{Innertube, OAuth2, OAuth2ClientID, OAuth2Tokens, SessionOptions};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::installer::app_data_dir;
use crate::state::Shared;

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const DEVICE_GRANT: &str = "http://oauth.net/grant_type/device/1.0";
const HTTP_TIMEOUT: Duration = Duration::from_secs(20);
const REFRESH_MARGIN_SECS: i64 = 60;
const CANCELLED: &str = "__cancelled__";

pub fn tokens_path() -> PathBuf {
    app_data_dir().join("youtube_oauth.json")
}

/// Old cookie-exchange file from previous versions; deleted when cleaning up.
fn legacy_cookies_path() -> PathBuf {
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
    fn to_oauth_tokens(&self) -> Option<OAuth2Tokens> {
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

#[derive(Clone, Debug)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_url: String,
    pub interval_secs: u64,
    pub expires_in_secs: u64,
}

#[derive(Clone, Debug)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: i64,
}

#[derive(Debug)]
pub enum RefreshFailure {
    /// Refresh token revoked/expired — the user has to log in again.
    InvalidGrant,
    Other(String),
}

fn describe_oauth_error(data: &Value) -> String {
    let code = data.get("error").and_then(Value::as_str).unwrap_or("");
    let desc = data
        .get("error_description")
        .and_then(Value::as_str)
        .unwrap_or("");
    match (code.is_empty(), desc.is_empty()) {
        (false, false) => format!("{code}: {desc}"),
        (false, true) => code.to_string(),
        (true, false) => desc.to_string(),
        (true, true) => "ไม่ทราบสาเหตุ".to_string(),
    }
}

fn snippet(body: &str, max_chars: usize) -> String {
    let cleaned: String = body
        .chars()
        .filter(|c| !c.is_control())
        .take(max_chars)
        .collect();
    if cleaned.is_empty() {
        String::new()
    } else {
        format!(" — {cleaned}")
    }
}

/// Step 1: scrape the current TV OAuth client from youtube.com/tv and ask
/// Google for a device code + user code to show on screen.
pub async fn request_device_code(
    http: &reqwest::Client,
) -> Result<(OAuth2ClientID, DeviceCode), String> {
    let client = OAuth2::get_client_id(http)
        .await
        .map_err(|e| format!("ขอข้อมูล OAuth client ของ YouTube TV ไม่สำเร็จ: {e}"))?;
    let code = OAuth2::get_device_and_user_code(http, &client.client_id)
        .await
        .map_err(|e| format!("ขอรหัสล็อกอินจาก Google ไม่สำเร็จ: {e}"))?;
    let verification_url = if code.verification_url.trim().is_empty() {
        "https://www.google.com/device".to_string()
    } else {
        code.verification_url.trim().to_string()
    };
    Ok((
        client,
        DeviceCode {
            device_code: code.device_code,
            user_code: code.user_code,
            verification_url,
            interval_secs: code.interval.max(1),
            expires_in_secs: code.expires_in.max(1),
        },
    ))
}

fn token_from_json(data: &Value) -> Option<TokenResponse> {
    let access_token = data
        .get("access_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
    let expires_in = data
        .get("expires_in")
        .and_then(Value::as_i64)
        .unwrap_or(3600)
        .max(60);
    let refresh_token = data
        .get("refresh_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Some(TokenResponse {
        access_token: access_token.to_string(),
        refresh_token,
        expires_in,
    })
}

/// Step 2: poll Google until the user approves the code on another device.
pub async fn poll_device_token(
    http: &reqwest::Client,
    token_url: &str,
    client: &OAuth2ClientID,
    code: &DeviceCode,
    cancel: &CancellationToken,
) -> Result<TokenResponse, String> {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(code.expires_in_secs);
    let mut interval = code.interval_secs;
    loop {
        if cancel.is_cancelled() {
            return Err(CANCELLED.to_string());
        }
        if interval > 0 {
            tokio::select! {
                _ = cancel.cancelled() => return Err(CANCELLED.to_string()),
                _ = tokio::time::sleep(Duration::from_secs(interval)) => {}
            }
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("รหัสล็อกอินหมดอายุแล้ว — กดล็อกอินใหม่อีกครั้ง".to_string());
        }

        let payload = serde_json::json!({
            "client_id": client.client_id,
            "client_secret": client.client_secret,
            "code": code.device_code,
            "grant_type": DEVICE_GRANT,
        });
        let res = http
            .post(token_url)
            .timeout(HTTP_TIMEOUT)
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("ตรวจสอบการยืนยันล็อกอินไม่สำเร็จ: {e}"))?;
        let status = res.status();
        let body = res
            .text()
            .await
            .map_err(|e| format!("อ่านคำตอบจาก Google ไม่สำเร็จ: {e}"))?;
        let data: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        if status.is_success() {
            if let Some(token) = token_from_json(&data) {
                return Ok(token);
            }
        }
        match data.get("error").and_then(Value::as_str).unwrap_or("") {
            "authorization_pending" => continue,
            "slow_down" => {
                interval = interval.saturating_add(5);
                continue;
            }
            "expired_token" => {
                return Err("รหัสล็อกอินหมดอายุแล้ว — กดล็อกอินใหม่อีกครั้ง".to_string());
            }
            "access_denied" => {
                return Err("ยกเลิกการอนุญาตในหน้าจอ Google แล้ว — กดล็อกอินใหม่อีกครั้ง".to_string());
            }
            other if !other.is_empty() => {
                return Err(format!(
                    "Google ปฏิเสธการล็อกอิน: {}",
                    describe_oauth_error(&data)
                ));
            }
            _ => {
                return Err(format!(
                    "Google ตอบกลับไม่ถูกต้อง (HTTP {}){}",
                    status.as_u16(),
                    snippet(&body, 160)
                ));
            }
        }
    }
}

pub async fn refresh_access_token(
    http: &reqwest::Client,
    token_url: &str,
    client: &OAuth2ClientID,
    refresh_token: &str,
) -> Result<TokenResponse, RefreshFailure> {
    let payload = serde_json::json!({
        "client_id": client.client_id,
        "client_secret": client.client_secret,
        "refresh_token": refresh_token,
        "grant_type": "refresh_token",
    });
    let res = http
        .post(token_url)
        .timeout(HTTP_TIMEOUT)
        .json(&payload)
        .send()
        .await
        .map_err(|e| RefreshFailure::Other(format!("ต่ออายุโทเค็นไม่สำเร็จ: {e}")))?;
    let status = res.status();
    let body = res
        .text()
        .await
        .map_err(|e| RefreshFailure::Other(format!("อ่านคำตอบจาก Google ไม่สำเร็จ: {e}")))?;
    let data: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    if status.is_success() {
        if let Some(token) = token_from_json(&data) {
            return Ok(token);
        }
    }
    match data.get("error").and_then(Value::as_str).unwrap_or("") {
        "invalid_grant" | "unauthorized_client" => Err(RefreshFailure::InvalidGrant),
        _ => Err(RefreshFailure::Other(format!(
            "Google ต่ออายุเซสชันไม่ได้ (HTTP {}){}",
            status.as_u16(),
            snippet(&describe_oauth_error(&data), 160)
        ))),
    }
}

// ---------------------------------------------------------------------
// Persistence
// ---------------------------------------------------------------------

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
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("สร้างโฟลเดอร์เก็บข้อมูลล็อกอินไม่สำเร็จ: {e}"))?;
    }
    let json = serde_json::to_string_pretty(tokens)
        .map_err(|e| format!("แปลงข้อมูลล็อกอินไม่สำเร็จ: {e}"))?;
    std::fs::write(path, json.as_bytes())
        .map_err(|e| format!("บันทึกข้อมูลล็อกอิน YouTube ไม่สำเร็จ: {e}"))?;
    restrict_permissions(path)
}

pub fn remove_auth_files() {
    let _ = std::fs::remove_file(tokens_path());
    let _ = std::fs::remove_file(legacy_cookies_path());
}

// ---------------------------------------------------------------------
// Login state (shared with the desktop GUI)
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    LoggedOut,
    Starting,
    WaitingCode {
        user_code: String,
        verification_url: String,
    },
    Finishing,
    LoggedIn,
    Error(String),
}

impl Default for Phase {
    fn default() -> Self {
        Phase::LoggedOut
    }
}

pub struct State {
    pub phase: Phase,
    pub tokens: Option<Tokens>,
    pub cancel: Option<CancellationToken>,
    /// Guards against a cancelled/older login task writing into a newer state.
    pub generation: u64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            phase: Phase::LoggedOut,
            tokens: None,
            cancel: None,
            generation: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct YoutubeAuthDto {
    pub logged_in: bool,
    pub phase: String,
    pub user_code: Option<String>,
    pub verification_url: Option<String>,
    pub error: Option<String>,
    pub expires_at: Option<i64>,
}

impl State {
    pub fn is_logged_in(&self) -> bool {
        matches!(self.phase, Phase::LoggedIn) && self.tokens.is_some()
    }

    pub fn dto(&self) -> YoutubeAuthDto {
        let mut dto = YoutubeAuthDto {
            logged_in: self.is_logged_in(),
            phase: "logged_out".to_string(),
            user_code: None,
            verification_url: None,
            error: None,
            expires_at: self.tokens.as_ref().map(|t| t.expires_at),
        };
        match &self.phase {
            Phase::LoggedOut => dto.phase = "logged_out".to_string(),
            Phase::Starting => dto.phase = "starting".to_string(),
            Phase::WaitingCode {
                user_code,
                verification_url,
            } => {
                dto.phase = "waiting_code".to_string();
                dto.user_code = Some(user_code.clone());
                dto.verification_url = Some(verification_url.clone());
            }
            Phase::Finishing => dto.phase = "finishing".to_string(),
            Phase::LoggedIn => dto.phase = "logged_in".to_string(),
            Phase::Error(msg) => {
                dto.phase = "error".to_string();
                dto.error = Some(msg.clone());
            }
        }
        dto
    }
}

/// Session options matching the YouTube on TV (`TVHTML5`) InnerTube client.
/// OAuth tokens from the Smart TV device flow are only accepted by this client;
/// other clients (WEB, TVHTML5_SIMPLY, ...) answer `400 INVALID_ARGUMENT`.
fn tv_session_options() -> SessionOptions {
    SessionOptions {
        client_name: Some(clients::TV_NAME.to_string()),
        client_version: Some(clients::TV_VERSION.to_string()),
        user_agent: Some(
            "Mozilla/5.0 (ChromiumStylePlatform) Cobalt/25.lts.30.1034943-gold (unlike Gecko), Unknown_TV_Unknown_0/Unknown (Unknown, Unknown)"
                .to_string(),
        ),
        device_category: Some("TV".to_string()),
        ..Default::default()
    }
}

/// Load the persisted login (if any) at startup.
pub fn load_initial_state() -> State {
    // Clean up the obsolete cookie-exchange file from older builds.
    let _ = std::fs::remove_file(legacy_cookies_path());
    let tokens = load_tokens(&tokens_path());
    let phase = if tokens.is_some() {
        Phase::LoggedIn
    } else {
        Phase::LoggedOut
    };
    State {
        phase,
        tokens,
        cancel: None,
        generation: 0,
    }
}

async fn run_login(
    shared: &Arc<Shared>,
    http: &reqwest::Client,
    cancel: &CancellationToken,
    generation: u64,
) -> Result<(), String> {
    let (client, code) = request_device_code(http).await?;
    if cancel.is_cancelled() {
        return Err(CANCELLED.to_string());
    }
    {
        let mut st = shared.youtube_auth.lock().unwrap();
        if st.generation != generation {
            return Err(CANCELLED.to_string());
        }
        st.phase = Phase::WaitingCode {
            user_code: code.user_code.clone(),
            verification_url: code.verification_url.clone(),
        };
    }

    let token = poll_device_token(http, TOKEN_URL, &client, &code, cancel).await?;
    if cancel.is_cancelled() {
        return Err(CANCELLED.to_string());
    }
    {
        let mut st = shared.youtube_auth.lock().unwrap();
        if st.generation != generation {
            return Err(CANCELLED.to_string());
        }
        st.phase = Phase::Finishing;
    }

    let refresh_token = token.refresh_token.filter(|s| !s.is_empty()).ok_or_else(|| {
        "Google ไม่ได้ส่ง refresh token กลับมา — ลองล็อกอินใหม่อีกครั้ง".to_string()
    })?;
    let tokens = Tokens {
        access_token: token.access_token,
        refresh_token,
        expires_at: now_unix().saturating_add(token.expires_in.max(60)),
        client_id: client.client_id,
        client_secret: client.client_secret,
    };
    save_tokens(&tokens_path(), &tokens)?;

    {
        let mut st = shared.youtube_auth.lock().unwrap();
        if st.generation != generation || cancel.is_cancelled() {
            // A newer login/logout took over while we were finishing.
            return Err(CANCELLED.to_string());
        }
        st.tokens = Some(tokens.clone());
        st.phase = Phase::LoggedIn;
        st.cancel = None;
    }
    shared.apply_tokens_to_cached_client(&tokens).await;
    Ok(())
}

impl Shared {
    pub fn youtube_auth_dto(&self) -> YoutubeAuthDto {
        self.youtube_auth.lock().unwrap().dto()
    }

    pub fn youtube_is_logged_in(&self) -> bool {
        self.youtube_auth.lock().unwrap().is_logged_in()
    }

    /// Start the Smart TV device-code login in the background.
    pub fn start_youtube_login(self: &Arc<Self>) {
        let cancel = CancellationToken::new();
        let generation = {
            let mut st = self.youtube_auth.lock().unwrap();
            if let Some(old) = st.cancel.take() {
                old.cancel();
            }
            st.generation = st.generation.wrapping_add(1);
            st.phase = Phase::Starting;
            st.cancel = Some(cancel.clone());
            st.generation
        };
        let shared = self.clone();
        self.spawn_bg(async move {
            let http = shared.http.clone();
            if let Err(msg) = run_login(&shared, &http, &cancel, generation).await {
                let mut st = shared.youtube_auth.lock().unwrap();
                if st.generation != generation {
                    return;
                }
                st.cancel = None;
                if cancel.is_cancelled() || msg == CANCELLED {
                    if !st.is_logged_in() {
                        st.phase = Phase::LoggedOut;
                    }
                } else {
                    st.phase = Phase::Error(msg);
                }
            }
        });
    }

    /// Abort an in-progress login (keeps an existing login intact).
    pub fn cancel_youtube_login(&self) {
        let mut st = self.youtube_auth.lock().unwrap();
        if let Some(c) = st.cancel.take() {
            c.cancel();
        }
        st.generation = st.generation.wrapping_add(1);
        if !st.is_logged_in() {
            st.phase = Phase::LoggedOut;
        }
    }

    pub fn logout_youtube(self: &Arc<Self>) {
        {
            let mut st = self.youtube_auth.lock().unwrap();
            if let Some(c) = st.cancel.take() {
                c.cancel();
            }
            st.generation = st.generation.wrapping_add(1);
            st.tokens = None;
            st.phase = Phase::LoggedOut;
        }
        remove_auth_files();
        let shared = self.clone();
        self.spawn_bg(async move {
            *shared.yt_account_client.lock().await = None;
        });
    }

    fn clear_youtube_auth(&self, message: Option<String>) {
        {
            let mut st = self.youtube_auth.lock().unwrap();
            if let Some(c) = st.cancel.take() {
                c.cancel();
            }
            st.generation = st.generation.wrapping_add(1);
            st.tokens = None;
            st.phase = match message {
                Some(msg) => Phase::Error(msg),
                None => Phase::LoggedOut,
            };
        }
        remove_auth_files();
    }

    /// Apply freshly obtained tokens: drop the cached account session so the
    /// next account request rebuilds it with the new tokens.
    pub(crate) async fn apply_tokens_to_cached_client(&self, _tokens: &Tokens) {
        *self.yt_account_client.lock().await = None;
    }

    /// Saved tokens that are currently valid, refreshing them with the TV OAuth
    /// client when the access token is about to expire. `None` when logged out
    /// or when the refresh token is no longer valid.
    async fn fresh_saved_tokens(&self) -> Option<Tokens> {
        let tokens = {
            let st = self.youtube_auth.lock().unwrap();
            if !matches!(st.phase, Phase::LoggedIn) {
                return None;
            }
            st.tokens.clone()?
        };
        if tokens.expires_at > now_unix() + REFRESH_MARGIN_SECS {
            return Some(tokens);
        }

        let _guard = self.youtube_refresh_lock.lock().await;
        let mut tokens = {
            let st = self.youtube_auth.lock().unwrap();
            if !matches!(st.phase, Phase::LoggedIn) {
                return None;
            }
            st.tokens.clone()?
        };
        if tokens.expires_at > now_unix() + REFRESH_MARGIN_SECS {
            return Some(tokens);
        }

        let client = if tokens.client_id.trim().is_empty() || tokens.client_secret.trim().is_empty() {
            match OAuth2::get_client_id(&self.http).await {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("[youtube-auth] ขอ OAuth client ของ YouTube TV ไม่สำเร็จ: {e}");
                    return None;
                }
            }
        } else {
            OAuth2ClientID {
                client_id: tokens.client_id.clone(),
                client_secret: tokens.client_secret.clone(),
            }
        };
        match refresh_access_token(&self.http, TOKEN_URL, &client, &tokens.refresh_token).await {
            Ok(refreshed) => {
                tokens.access_token = refreshed.access_token;
                if let Some(rt) = refreshed.refresh_token {
                    tokens.refresh_token = rt;
                }
                tokens.expires_at = now_unix().saturating_add(refreshed.expires_in.max(60));
                tokens.client_id = client.client_id.clone();
                tokens.client_secret = client.client_secret.clone();
                if let Err(e) = save_tokens(&tokens_path(), &tokens) {
                    eprintln!("[youtube-auth] บันทึกโทเค็นที่ต่ออายุแล้วไม่สำเร็จ: {e}");
                }
                let mut st = self.youtube_auth.lock().unwrap();
                if matches!(st.phase, Phase::LoggedIn) {
                    st.tokens = Some(tokens.clone());
                }
                Some(tokens)
            }
            Err(RefreshFailure::InvalidGrant) => {
                self.clear_youtube_auth(Some(
                    "เซสชัน YouTube หมดอายุหรือถูกยกเลิก — กรุณาล็อกอิน YouTube ใหม่อีกครั้ง"
                        .to_string(),
                ));
                None
            }
            Err(RefreshFailure::Other(e)) => {
                eprintln!("[youtube-auth] ต่ออายุโทเค็นไม่สำเร็จ: {e}");
                None
            }
        }
    }

    /// Persist tokens that `innertube-rs` refreshed in memory.
    fn sync_tokens_from_session(&self, client: &Innertube) {
        let Some(oa) = client.session.oauth_tokens() else {
            return;
        };
        if oa.access_token.is_empty() {
            return;
        }
        let mut st = self.youtube_auth.lock().unwrap();
        if !matches!(st.phase, Phase::LoggedIn) {
            return;
        }
        let Some(tokens) = st.tokens.as_mut() else {
            return;
        };
        let new_expiry = oa
            .expiry_date
            .parse::<i64>()
            .ok()
            .unwrap_or(tokens.expires_at);
        let changed = oa.access_token != tokens.access_token
            || (!oa.refresh_token.is_empty() && oa.refresh_token != tokens.refresh_token)
            || new_expiry != tokens.expires_at;
        if changed {
            tokens.access_token = oa.access_token;
            if !oa.refresh_token.is_empty() {
                tokens.refresh_token = oa.refresh_token;
            }
            tokens.expires_at = new_expiry;
            let snapshot = tokens.clone();
            let _ = save_tokens(&tokens_path(), &snapshot);
        }
    }

    /// Anonymous default InnerTube client. Works without an account and is tried
    /// first for public videos (search, metadata, playback/download); OAuth TV
    /// tokens cannot be used with the default clients — only `TVHTML5` accepts
    /// them, and that client serves SABR-only streams.
    pub async fn youtube_client(self: &Arc<Self>) -> Result<Arc<Innertube>, String> {
        let mut guard = self.yt_client.lock().await;
        if let Some(client) = guard.as_ref() {
            return Ok(client.clone());
        }
        let client = Arc::new(
            Innertube::new()
                .await
                .map_err(crate::youtube::map_innertube_error)?,
        );
        *guard = Some(client.clone());
        Ok(client)
    }

    /// Signed-in `TVHTML5` InnerTube client (the only client family that accepts
    /// the Smart TV OAuth token). Used only as a fallback for requests
    /// that need an account.
    pub async fn youtube_account_client(self: &Arc<Self>) -> Result<Arc<Innertube>, String> {
        let mut guard = self.yt_account_client.lock().await;
        if let Some(client) = guard.as_ref() {
            self.sync_tokens_from_session(client);
            return Ok(client.clone());
        }
        let oauth = self
            .fresh_saved_tokens()
            .await
            .and_then(|tokens| tokens.to_oauth_tokens())
            .ok_or_else(|| "ยังไม่ได้ล็อกอิน YouTube".to_string())?;
        let client = Innertube::with_options(tv_session_options())
            .await
            .map_err(crate::youtube::map_innertube_error)?;
        client
            .session
            .sign_in_with_tokens(oauth)
            .await
            .map_err(crate::youtube::map_innertube_error)?;
        self.sync_tokens_from_session(&client);
        let client = Arc::new(client);
        *guard = Some(client.clone());
        Ok(client)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::State as AxumState;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum::routing::post;
    use axum::{Json, Router};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex as StdMutex;

    #[test]
    fn tokens_roundtrip() {
        let dir = std::env::temp_dir().join(format!("rustoke-auth-test-{}", uuid::Uuid::new_v4()));
        let path = dir.join("youtube_oauth.json");
        let tokens = Tokens {
            access_token: "at".into(),
            refresh_token: "rt".into(),
            expires_at: 123,
            client_id: "cid".into(),
            client_secret: "csec".into(),
        };
        save_tokens(&path, &tokens).unwrap();
        assert_eq!(load_tokens(&path), Some(tokens));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        let _ = std::fs::remove_file(&path);
        assert!(load_tokens(&path).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_tokens_file_without_client_fields_still_loads() {
        let dir = std::env::temp_dir().join(format!("rustoke-auth-test-{}", uuid::Uuid::new_v4()));
        let path = dir.join("youtube_oauth.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            &path,
            r#"{"access_token":"a","refresh_token":"r","expires_at":1}"#,
        )
        .unwrap();
        let loaded = load_tokens(&path).unwrap();
        assert_eq!(loaded.refresh_token, "r");
        assert!(loaded.client_id.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tv_session_uses_tvhtml5_client() {
        let opts = tv_session_options();
        assert_eq!(opts.client_name.as_deref(), Some("TVHTML5"));
        assert_eq!(opts.client_version.as_deref(), Some(clients::TV_VERSION));
        assert_eq!(opts.device_category.as_deref(), Some("TV"));
        let ctx = innertube_rs::Session::build_default_context(&opts);
        assert_eq!(ctx.client.client_name, "TVHTML5");
        assert_eq!(ctx.client.client_version, clients::TV_VERSION);
    }

    #[test]
    fn dto_maps_phases() {
        let mut st = State::default();
        assert_eq!(st.dto().phase, "logged_out");
        assert!(!st.dto().logged_in);

        st.phase = Phase::WaitingCode {
            user_code: "ABCD-EFGH".into(),
            verification_url: "https://www.google.com/device".into(),
        };
        let dto = st.dto();
        assert_eq!(dto.phase, "waiting_code");
        assert_eq!(dto.user_code.as_deref(), Some("ABCD-EFGH"));

        st.phase = Phase::LoggedIn;
        st.tokens = Some(Tokens {
            access_token: "a".into(),
            refresh_token: "r".into(),
            expires_at: 99,
            client_id: "c".into(),
            client_secret: "s".into(),
        });
        let dto = st.dto();
        assert!(dto.logged_in);
        assert_eq!(dto.expires_at, Some(99));

        st.phase = Phase::Error("boom".into());
        let dto = st.dto();
        assert!(!dto.logged_in);
        assert_eq!(dto.error.as_deref(), Some("boom"));
    }

    #[derive(Clone, Default)]
    struct MockState {
        token_polls: Arc<AtomicUsize>,
        last_grant: Arc<StdMutex<String>>,
    }

    async fn mock_token(
        AxumState(mock): AxumState<MockState>,
        Json(body): Json<Value>,
    ) -> impl IntoResponse {
        *mock.last_grant.lock().unwrap() =
            body.get("grant_type").and_then(Value::as_str).unwrap_or("").to_string();
        if body.get("grant_type").and_then(Value::as_str) == Some("refresh_token") {
            if body.get("refresh_token").and_then(Value::as_str) == Some("rt-good") {
                return (
                    StatusCode::OK,
                    Json(serde_json::json!({
                        "access_token": "refreshed-access",
                        "expires_in": 3600,
                        "token_type": "Bearer"
                    })),
                );
            }
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "invalid_grant"})),
            );
        }
        let n = mock.token_polls.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "authorization_pending"})),
            );
        }
        if n == 1 {
            return (
                StatusCode::OK,
                Json(serde_json::json!({"error": "slow_down"})),
            );
        }
        (
            StatusCode::OK,
            Json(serde_json::json!({
                "access_token": "access-1",
                "refresh_token": "rt-good",
                "expires_in": 3600,
                "token_type": "Bearer"
            })),
        )
    }

    #[tokio::test]
    #[ignore = "hits live YouTube/Google OAuth endpoints"]
    async fn live_request_device_code() {
        let http = reqwest::Client::new();
        let (client, code) = request_device_code(&http).await.expect("device code");
        assert!(!client.client_id.is_empty());
        assert!(!client.client_secret.is_empty());
        assert!(!code.user_code.is_empty());
        assert!(code.verification_url.starts_with("https://"));
        assert!(code.expires_in_secs >= 60);
        eprintln!(
            "device code ok: client={} user_code={} url={}",
            client.client_id, code.user_code, code.verification_url
        );
    }

    #[tokio::test]
    async fn device_poll_and_refresh_against_mock() {
        let mock = MockState::default();
        let app = Router::new()
            .route("/token", post(mock_token))
            .with_state(mock.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        let token_url = format!("http://{addr}/token");
        let http = reqwest::Client::new();
        let client = OAuth2ClientID {
            client_id: "cid".into(),
            client_secret: "csec".into(),
        };
        let code = DeviceCode {
            device_code: "dev-code".into(),
            user_code: "ABCD-EFGH".into(),
            verification_url: "https://www.google.com/device".into(),
            interval_secs: 0,
            expires_in_secs: 1800,
        };
        let cancel = CancellationToken::new();
        let token = poll_device_token(&http, &token_url, &client, &code, &cancel)
            .await
            .unwrap();
        assert_eq!(token.access_token, "access-1");
        assert_eq!(token.refresh_token.as_deref(), Some("rt-good"));
        assert_eq!(token.expires_in, 3600);
        // pending + slow_down + success
        assert_eq!(mock.token_polls.load(Ordering::SeqCst), 3);

        let ok = refresh_access_token(&http, &token_url, &client, "rt-good")
            .await
            .unwrap();
        assert_eq!(ok.access_token, "refreshed-access");
        assert!(matches!(
            refresh_access_token(&http, &token_url, &client, "rt-bad").await,
            Err(RefreshFailure::InvalidGrant)
        ));
        assert_eq!(*mock.last_grant.lock().unwrap(), "refresh_token");

        // Cancellation stops polling immediately.
        let cancel2 = CancellationToken::new();
        cancel2.cancel();
        assert!(poll_device_token(&http, &token_url, &client, &code, &cancel2)
            .await
            .is_err());

        server.abort();
    }
}
