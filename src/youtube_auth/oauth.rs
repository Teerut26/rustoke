//! Google OAuth device-code flow for the YouTube on TV client.

use std::time::Duration;

use innertube_rs::{OAuth2, OAuth2ClientID};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::{CANCELLED, DEVICE_GRANT, HTTP_TIMEOUT};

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
        if status.is_success()
            && let Some(token) = token_from_json(&data)
        {
            return Ok(token);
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
    if status.is_success()
        && let Some(token) = token_from_json(&data)
    {
        return Ok(token);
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
