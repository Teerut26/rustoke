//! YouTube login via the Smart TV device-code flow.
//!
//! The user opens the verification URL on a phone/computer and enters the short
//! code shown in the app. Google then issues an OAuth token for the YouTube on TV
//! client. Since yt-dlp no longer accepts OAuth login for YouTube, the token is
//! exchanged for regular Google/YouTube web session cookies (OAuthLogin →
//! uberauth → MergeSession) and written as a Netscape `cookies.txt` that yt-dlp
//! reads with `--cookies`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::{HeaderMap, AUTHORIZATION, COOKIE, LOCATION, SET_COOKIE};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::installer::app_data_dir;
use crate::state::Shared;

/// YouTube TV (TVHTML5) OAuth client, the same one used by Smart TV apps.
pub const CLIENT_ID: &str =
    "861556708454-d6dlm3lh05idd8npek18k6be8ba3oc68.apps.googleusercontent.com";
pub const CLIENT_SECRET: &str = "SboVhoG9s0rNafixCSGGKXAT";
pub const SCOPE: &str = "http://gdata.youtube.com https://www.googleapis.com/auth/youtube";

const DEVICE_CODE_URL: &str = "https://oauth2.googleapis.com/device/code";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const OAUTH_LOGIN_URL: &str = "https://accounts.google.com/accounts/OAuthLogin";
const MERGE_SESSION_URL: &str = "https://accounts.google.com/MergeSession";
const YOUTUBE_HOME_URL: &str = "https://www.youtube.com/";

const USER_AGENT: &str = "Rustoke/0.1 (karaoke desktop app)";
const HTTP_TIMEOUT: Duration = Duration::from_secs(20);
const REDIRECT_LIMIT: usize = 8;
const CANCELLED: &str = "__cancelled__";

pub fn tokens_path() -> PathBuf {
    app_data_dir().join("youtube_oauth.json")
}

pub fn cookies_path() -> PathBuf {
    app_data_dir().join("youtube_cookies.txt")
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone, Debug)]
pub struct Endpoints {
    pub device_code: String,
    pub token: String,
    pub oauth_login: String,
    pub merge_session: String,
    pub youtube_home: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            device_code: DEVICE_CODE_URL.to_string(),
            token: TOKEN_URL.to_string(),
            oauth_login: OAUTH_LOGIN_URL.to_string(),
            merge_session: MERGE_SESSION_URL.to_string(),
            youtube_home: YOUTUBE_HOME_URL.to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    /// Unix seconds when `access_token` expires.
    pub expires_at: i64,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    /// `.google.com` / `.youtube.com` for domain cookies, bare host for host-only cookies.
    pub domain: String,
    pub include_subdomains: bool,
    pub path: String,
    pub secure: bool,
    /// Unix seconds; `0` means a session cookie.
    pub expires: i64,
}

// ---------------------------------------------------------------------
// Device-code login flow
// ---------------------------------------------------------------------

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

/// Step 1: ask Google for a device code and the short user code to show on screen.
pub async fn request_device_code(
    http: &reqwest::Client,
    ep: &Endpoints,
) -> Result<DeviceCode, String> {
    let res = http
        .post(&ep.device_code)
        .timeout(HTTP_TIMEOUT)
        .form(&[("client_id", CLIENT_ID), ("scope", SCOPE)])
        .send()
        .await
        .map_err(|e| format!("ขอรหัสล็อกอินจาก Google ไม่สำเร็จ: {e}"))?;
    let status = res.status();
    let body = res
        .text()
        .await
        .map_err(|e| format!("อ่านคำตอบจาก Google ไม่สำเร็จ: {e}"))?;
    let data: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(format!(
            "Google ปฏิเสธการขอรหัสล็อกอิน (HTTP {}){}",
            status.as_u16(),
            snippet(&describe_oauth_error(&data), 160)
        ));
    }
    let device_code = data
        .get("device_code")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Google ไม่ได้ส่งรหัสอุปกรณ์กลับมา".to_string())?;
    let user_code = data
        .get("user_code")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Google ไม่ได้ส่งรหัสล็อกอินกลับมา".to_string())?;
    let verification_url = data
        .get("verification_url")
        .or_else(|| data.get("verification_uri"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("https://www.google.com/device")
        .to_string();
    Ok(DeviceCode {
        device_code: device_code.to_string(),
        user_code: user_code.to_string(),
        verification_url,
        interval_secs: data.get("interval").and_then(Value::as_u64).unwrap_or(5).max(1),
        expires_in_secs: data
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(1800)
            .max(1),
    })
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
    ep: &Endpoints,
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

        let res = http
            .post(&ep.token)
            .timeout(HTTP_TIMEOUT)
            .form(&[
                ("client_id", CLIENT_ID),
                ("client_secret", CLIENT_SECRET),
                ("device_code", code.device_code.as_str()),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ])
            .send()
            .await
            .map_err(|e| format!("ตรวจสอบการยืนยันล็อกอินไม่สำเร็จ: {e}"))?;
        let status = res.status();
        let body = res
            .text()
            .await
            .map_err(|e| format!("อ่านคำตอบจาก Google ไม่สำเร็จ: {e}"))?;
        let data: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        if let Some(token) = token_from_json(&data) {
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
    ep: &Endpoints,
    refresh_token: &str,
) -> Result<TokenResponse, RefreshFailure> {
    let res = http
        .post(&ep.token)
        .timeout(HTTP_TIMEOUT)
        .form(&[
            ("client_id", CLIENT_ID),
            ("client_secret", CLIENT_SECRET),
            ("refresh_token", refresh_token),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| RefreshFailure::Other(format!("ต่ออายุโทเค็นไม่สำเร็จ: {e}")))?;
    let status = res.status();
    let body = res
        .text()
        .await
        .map_err(|e| RefreshFailure::Other(format!("อ่านคำตอบจาก Google ไม่สำเร็จ: {e}")))?;
    let data: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    if let Some(token) = token_from_json(&data) {
        return Ok(token);
    }
    if data.get("error").and_then(Value::as_str) == Some("invalid_grant") {
        return Err(RefreshFailure::InvalidGrant);
    }
    Err(RefreshFailure::Other(format!(
        "Google ต่ออายุเซสชันไม่ได้ (HTTP {}){}",
        status.as_u16(),
        snippet(&describe_oauth_error(&data), 160)
    )))
}

// ---------------------------------------------------------------------
// OAuth token -> web session cookies
// ---------------------------------------------------------------------

enum ParsedSetCookie {
    Store(Cookie),
    Delete {
        name: String,
        domain: String,
        path: String,
    },
}

fn default_cookie_path(url: &Url) -> String {
    let p = url.path();
    if p.is_empty() || !p.starts_with('/') {
        return "/".to_string();
    }
    match p.rfind('/') {
        Some(0) | None => "/".to_string(),
        Some(idx) => p[..idx].to_string(),
    }
}

/// Parse an RFC 1123 HTTP date (`Wed, 21 Oct 2026 07:28:00 GMT`) into Unix seconds.
fn parse_http_date(input: &str) -> Option<i64> {
    let s = input.trim();
    let rest = match s.split_once(',') {
        Some((_, r)) => r.trim(),
        None => s,
    };
    let mut it = rest.split_whitespace();
    let day: i64 = it.next()?.parse().ok()?;
    let month: i64 = match it.next()? {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    };
    let year: i64 = it.next()?.parse().ok()?;
    let time = it.next()?;
    let mut hm = time.split(':');
    let hour: i64 = hm.next()?.parse().ok()?;
    let min: i64 = hm.next()?.parse().ok()?;
    let sec: i64 = hm.next()?.parse().ok()?;
    if !(1..=31).contains(&day) || hour > 23 || min > 59 || sec > 60 {
        return None;
    }
    // Civil date -> days since Unix epoch (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + hour * 3600 + min * 60 + sec)
}

fn host_matches(cookie_domain: &str, host: &str) -> bool {
    let d = cookie_domain.trim_start_matches('.').to_ascii_lowercase();
    let host = host.to_ascii_lowercase();
    if cookie_domain.starts_with('.') {
        host == d || host.ends_with(&format!(".{d}"))
    } else {
        host == d
    }
}

fn parse_set_cookie(raw: &str, request_url: &Url, now: i64) -> Option<ParsedSetCookie> {
    let request_host = request_url.host_str()?.to_ascii_lowercase();
    let mut parts = raw.split(';');
    let first = parts.next()?.trim();
    let (name, value) = first.split_once('=')?;
    let name = name.trim();
    let value = value.trim();
    if name.is_empty() {
        return None;
    }
    let mut cookie = Cookie {
        name: name.to_string(),
        value: value.to_string(),
        domain: request_host.clone(),
        include_subdomains: false,
        path: default_cookie_path(request_url),
        secure: false,
        expires: 0,
    };
    let mut delete = false;
    for attr in parts {
        let attr = attr.trim();
        if attr.is_empty() {
            continue;
        }
        let (key, val) = match attr.split_once('=') {
            Some((k, v)) => (k.trim(), v.trim()),
            None => (attr, ""),
        };
        match key.to_ascii_lowercase().as_str() {
            "domain" => {
                if !val.is_empty() {
                    let d = val.trim_start_matches('.').to_ascii_lowercase();
                    if d.is_empty() {
                        continue;
                    }
                    let matches = request_host == d || request_host.ends_with(&format!(".{d}"));
                    if !matches {
                        // A cookie for an unrelated domain must never enter the jar.
                        return None;
                    }
                    cookie.domain = format!(".{d}");
                    cookie.include_subdomains = true;
                }
            }
            "path" => {
                if val.starts_with('/') {
                    cookie.path = val.to_string();
                }
            }
            "secure" => cookie.secure = true,
            "max-age" => {
                if let Ok(secs) = val.parse::<i64>() {
                    if secs <= 0 {
                        delete = true;
                    } else {
                        cookie.expires = now.saturating_add(secs);
                    }
                }
            }
            "expires" => {
                if let Some(ts) = parse_http_date(val) {
                    cookie.expires = ts;
                }
            }
            _ => {}
        }
    }
    if delete {
        return Some(ParsedSetCookie::Delete {
            name: cookie.name,
            domain: cookie.domain,
            path: cookie.path,
        });
    }
    Some(ParsedSetCookie::Store(cookie))
}

fn absorb_cookies(jar: &mut Vec<Cookie>, headers: &HeaderMap, url: &Url, now: i64) {
    for hv in headers.get_all(SET_COOKIE).iter() {
        let Ok(raw) = hv.to_str() else { continue };
        match parse_set_cookie(raw, url, now) {
            Some(ParsedSetCookie::Store(cookie)) => {
                jar.retain(|c| {
                    !(c.name == cookie.name && c.domain == cookie.domain && c.path == cookie.path)
                });
                jar.push(cookie);
            }
            Some(ParsedSetCookie::Delete {
                name,
                domain,
                path,
            }) => {
                jar.retain(|c| !(c.name == name && c.domain == domain && c.path == path));
            }
            None => {}
        }
    }
}

fn cookie_path_matches(cookie_path: &str, request_path: &str) -> bool {
    if cookie_path == "/" || cookie_path.is_empty() {
        return true;
    }
    if !request_path.starts_with(cookie_path) {
        return false;
    }
    request_path.len() == cookie_path.len()
        || cookie_path.ends_with('/')
        || request_path.as_bytes().get(cookie_path.len()) == Some(&b'/')
}

fn cookie_header_for(jar: &[Cookie], url: &Url) -> Option<String> {
    let host = url.host_str()?;
    let path = url.path();
    let https = url.scheme() == "https";
    let mut parts = Vec::new();
    for c in jar {
        if c.secure && !https {
            continue;
        }
        if !host_matches(&c.domain, host) {
            continue;
        }
        if !cookie_path_matches(&c.path, path) {
            continue;
        }
        if c.value.is_empty() {
            continue;
        }
        parts.push(format!("{}={}", c.name, c.value));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("; "))
    }
}

fn no_redirect_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(8))
        .timeout(HTTP_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| format!("เตรียมการเชื่อมต่อสำหรับแลกคุกกี้ไม่สำเร็จ: {e}"))
}

/// Exchange an OAuth access token for Google/YouTube web session cookies.
pub async fn exchange_cookies_for_token(access_token: &str) -> Result<Vec<Cookie>, String> {
    exchange_cookies_with(access_token, &Endpoints::default()).await
}

async fn exchange_cookies_with(
    access_token: &str,
    ep: &Endpoints,
) -> Result<Vec<Cookie>, String> {
    let client = no_redirect_client()?;
    let now = now_unix();
    let auth = format!("Bearer {access_token}");
    let mut jar: Vec<Cookie> = Vec::new();

    // 1) OAuthLogin → uberauth token.
    let res = client
        .get(&ep.oauth_login)
        .query(&[("source", "youtube"), ("issueuberauth", "1")])
        .header(AUTHORIZATION, &auth)
        .send()
        .await
        .map_err(|e| format!("แลกคุกกี้ YouTube ไม่สำเร็จ (OAuthLogin): {e}"))?;
    let status = res.status();
    absorb_cookies(&mut jar, res.headers(), res.url(), now);
    let body = res
        .text()
        .await
        .map_err(|e| format!("อ่านคำตอบ OAuthLogin ไม่สำเร็จ: {e}"))?;
    let uberauth = body.trim().to_string();
    let looks_like_token = !uberauth.is_empty()
        && uberauth.len() <= 8192
        && !uberauth.contains('<')
        && !uberauth.contains('\n')
        && !uberauth.contains('\r')
        && !uberauth.contains(' ');
    if !status.is_success() || !looks_like_token {
        return Err(format!(
            "Google ไม่ยอมแลกคุกกี้จากบัญชีที่ล็อกอิน (OAuthLogin HTTP {}){}",
            status.as_u16(),
            snippet(&uberauth, 160)
        ));
    }

    // 2) MergeSession: walk the redirect chain to collect the session cookies.
    let mut merge_url =
        Url::parse(&ep.merge_session).map_err(|e| format!("ที่อยู่ MergeSession ไม่ถูกต้อง: {e}"))?;
    merge_url
        .query_pairs_mut()
        .append_pair("service", "youtube")
        .append_pair("continue", "https://www.youtube.com")
        .append_pair("uberauth", &uberauth);

    let merge_host = Url::parse(&ep.merge_session)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string));

    let mut next: Option<Url> = Some(merge_url);
    let mut hops = 0usize;
    while let Some(url) = next.take() {
        if hops >= REDIRECT_LIMIT {
            break;
        }
        hops += 1;
        let mut req = client.get(url.clone());
        // Only Google's own login host gets the bearer token; it is dropped on
        // redirects to other hosts (e.g. www.youtube.com).
        if merge_host.as_deref().is_some() && url.host_str() == merge_host.as_deref() {
            req = req.header(AUTHORIZATION, &auth);
        }
        if let Some(cookie) = cookie_header_for(&jar, &url) {
            req = req.header(COOKIE, cookie);
        }
        let res = req
            .send()
            .await
            .map_err(|e| format!("แลกคุกกี้ YouTube ไม่สำเร็จ (MergeSession): {e}"))?;
        let status = res.status();
        absorb_cookies(&mut jar, res.headers(), res.url(), now);
        let location = res
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        if status.is_redirection() {
            if let Some(loc) = location {
                if let Ok(resolved) = url.join(&loc) {
                    next = Some(resolved);
                    continue;
                }
            }
        }
        break;
    }

    // 3) Visit YouTube with the new cookies so any final YouTube cookies get set.
    let Ok(mut home) = Url::parse(&ep.youtube_home) else {
        return Err("ที่อยู่ YouTube ไม่ถูกต้อง".to_string());
    };
    let mut home_hops = 0usize;
    loop {
        if home_hops >= REDIRECT_LIMIT {
            break;
        }
        home_hops += 1;
        let mut req = client.get(home.clone());
        if let Some(cookie) = cookie_header_for(&jar, &home) {
            req = req.header(COOKIE, cookie);
        }
        let res = req
            .send()
            .await
            .map_err(|e| format!("ขอคุกกี้ YouTube ไม่สำเร็จ: {e}"))?;
        let status = res.status();
        absorb_cookies(&mut jar, res.headers(), res.url(), now);
        let location = res
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        if status.is_redirection() {
            if let Some(loc) = location {
                if let Ok(resolved) = home.join(&loc) {
                    home = resolved;
                    continue;
                }
            }
        }
        break;
    }

    if !has_auth_cookies(&jar) {
        let names: Vec<&str> = jar.iter().take(16).map(|c| c.name.as_str()).collect();
        return Err(format!(
            "ล็อกอินสำเร็จแต่ไม่ได้รับคุกกี้ YouTube ที่จำเป็น (ได้: {})",
            if names.is_empty() {
                "ไม่พบคุกกี้ใด ๆ".to_string()
            } else {
                names.join(", ")
            }
        ));
    }
    Ok(jar)
}

/// Whether the cookie set has the SAPISID/SID credentials YouTube uses for web sessions.
pub fn has_auth_cookies(cookies: &[Cookie]) -> bool {
    let mut has_sapisid = false;
    let mut has_sid = false;
    for c in cookies {
        if c.value.is_empty() {
            continue;
        }
        match c.name.as_str() {
            "SAPISID" | "__Secure-3PAPISID" | "__Secure-1PAPISID" => has_sapisid = true,
            "SID" | "__Secure-3PSID" | "__Secure-1PSID" | "HSID" | "SSID" => has_sid = true,
            _ => {}
        }
    }
    has_sapisid && has_sid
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

fn clean_field(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect()
}

pub fn write_cookies_file(path: &Path, cookies: &[Cookie]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("สร้างโฟลเดอร์เก็บคุกกี้ไม่สำเร็จ: {e}"))?;
    }
    let mut out = String::from(
        "# Netscape HTTP Cookie File\n# สร้างโดย Rustoke (ล็อกอิน YouTube แบบ Smart TV) — ไฟล์นี้ให้สิทธิ์เข้าถึงบัญชี Google อย่าแชร์\n",
    );
    for c in cookies {
        let domain = clean_field(&c.domain);
        let name = clean_field(&c.name);
        let value = clean_field(&c.value);
        let cpath = clean_field(&c.path);
        if domain.is_empty() || name.is_empty() {
            continue;
        }
        let include_sub = c.include_subdomains || c.domain.starts_with('.');
        let cpath = if cpath.starts_with('/') {
            cpath
        } else {
            "/".to_string()
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            domain,
            if include_sub { "TRUE" } else { "FALSE" },
            cpath,
            if c.secure { "TRUE" } else { "FALSE" },
            c.expires,
            name,
            value
        ));
    }
    std::fs::write(path, out.as_bytes())
        .map_err(|e| format!("เขียนไฟล์คุกกี้ YouTube ไม่สำเร็จ: {e}"))?;
    restrict_permissions(path)
}

pub fn cookies_file_ok(path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    let now = now_unix();
    let mut has_sapisid = false;
    let mut has_sid = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 7 {
            continue;
        }
        let expires: i64 = parts[4].trim().parse().unwrap_or(0);
        if expires != 0 && expires < now {
            continue;
        }
        let name = parts[5].trim();
        let value = parts[6].trim();
        if value.is_empty() {
            continue;
        }
        match name {
            "SAPISID" | "__Secure-3PAPISID" | "__Secure-1PAPISID" => has_sapisid = true,
            "SID" | "__Secure-3PSID" | "__Secure-1PSID" | "HSID" | "SSID" => has_sid = true,
            _ => {}
        }
    }
    has_sapisid && has_sid
}

pub fn load_tokens(path: &Path) -> Option<Tokens> {
    let text = std::fs::read_to_string(path).ok()?;
    let tokens: Tokens = serde_json::from_str(&text).ok()?;
    if tokens.refresh_token.trim().is_empty() || tokens.access_token.trim().is_empty() {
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

pub fn remove_auth_files(tokens: &Path, cookies: &Path) {
    let _ = std::fs::remove_file(tokens);
    let _ = std::fs::remove_file(cookies);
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

/// Load the persisted login (if any) at startup.
pub fn load_initial_state() -> State {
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
    ep: &Endpoints,
    cancel: &CancellationToken,
    generation: u64,
) -> Result<(), String> {
    let code = request_device_code(http, ep).await?;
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

    let token = poll_device_token(http, ep, &code, cancel).await?;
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

    let cookies = exchange_cookies_for_token(&token.access_token).await?;
    if cancel.is_cancelled() {
        return Err(CANCELLED.to_string());
    }
    let refresh_token = token
        .refresh_token
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Google ไม่ได้ส่ง refresh token กลับมา — ลองล็อกอินใหม่อีกครั้ง".to_string())?;
    let now = now_unix();
    let tokens = Tokens {
        access_token: token.access_token,
        refresh_token,
        expires_at: now.saturating_add(token.expires_in.max(60)),
    };

    let tokens_file = tokens_path();
    let cookies_file = cookies_path();
    write_cookies_file(&cookies_file, &cookies)?;
    if let Err(e) = save_tokens(&tokens_file, &tokens) {
        let _ = std::fs::remove_file(&cookies_file);
        return Err(e);
    }

    let mut st = shared.youtube_auth.lock().unwrap();
    if st.generation != generation || cancel.is_cancelled() {
        // A newer login/logout took over while we were finishing.
        return Err(CANCELLED.to_string());
    }
    st.tokens = Some(tokens);
    st.phase = Phase::LoggedIn;
    st.cancel = None;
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
            let ep = Endpoints::default();
            if let Err(msg) = run_login(&shared, &http, &ep, &cancel, generation).await {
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

    pub fn logout_youtube(&self) {
        {
            let mut st = self.youtube_auth.lock().unwrap();
            if let Some(c) = st.cancel.take() {
                c.cancel();
            }
            st.generation = st.generation.wrapping_add(1);
            st.tokens = None;
            st.phase = Phase::LoggedOut;
        }
        remove_auth_files(&tokens_path(), &cookies_path());
    }

    fn youtube_login_tokens(&self) -> Option<Tokens> {
        let st = self.youtube_auth.lock().unwrap();
        if matches!(st.phase, Phase::LoggedIn) {
            st.tokens.clone()
        } else {
            None
        }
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
        remove_auth_files(&tokens_path(), &cookies_path());
    }

    /// Returns the cookies file to pass to yt-dlp, refreshing the token / re-minting
    /// cookies if needed. `None` means "not logged in" — yt-dlp runs anonymously.
    pub async fn youtube_cookie_file(&self) -> Option<PathBuf> {
        let cpath = cookies_path();
        let mut tokens = self.youtube_login_tokens()?;
        let now = now_unix();
        if tokens.expires_at > now + 60 && cookies_file_ok(&cpath) {
            return Some(cpath);
        }

        let _guard = self.youtube_refresh_lock.lock().await;
        tokens = self.youtube_login_tokens()?;
        let now = now_unix();
        let file_ok = cookies_file_ok(&cpath);
        if tokens.expires_at > now + 60 && file_ok {
            return Some(cpath);
        }

        if tokens.expires_at <= now + 60 {
            let ep = Endpoints::default();
            match refresh_access_token(&self.http, &ep, &tokens.refresh_token).await {
                Ok(refreshed) => {
                    tokens.access_token = refreshed.access_token;
                    if let Some(rt) = refreshed.refresh_token {
                        tokens.refresh_token = rt;
                    }
                    tokens.expires_at = now.saturating_add(refreshed.expires_in.max(60));
                    if let Err(e) = save_tokens(&tokens_path(), &tokens) {
                        eprintln!("[youtube-auth] บันทึกโทเค็นที่ต่ออายุแล้วไม่สำเร็จ: {e}");
                    }
                    let mut st = self.youtube_auth.lock().unwrap();
                    if matches!(st.phase, Phase::LoggedIn) {
                        st.tokens = Some(tokens.clone());
                    }
                }
                Err(RefreshFailure::InvalidGrant) => {
                    self.clear_youtube_auth(Some(
                        "เซสชัน YouTube หมดอายุหรือถูกยกเลิก — กรุณาล็อกอิน YouTube ใหม่อีกครั้ง"
                            .to_string(),
                    ));
                    return None;
                }
                Err(RefreshFailure::Other(e)) => {
                    eprintln!("[youtube-auth] ต่ออายุโทเค็นไม่สำเร็จ: {e}");
                    return if file_ok { Some(cpath) } else { None };
                }
            }
        }

        if file_ok {
            return Some(cpath);
        }

        match exchange_cookies_for_token(&tokens.access_token).await {
            Ok(cookies) => match write_cookies_file(&cpath, &cookies) {
                Ok(()) => Some(cpath),
                Err(e) => {
                    eprintln!("[youtube-auth] เขียนไฟล์คุกกี้ไม่สำเร็จ: {e}");
                    None
                }
            },
            Err(e) => {
                eprintln!("[youtube-auth] ขอคุกกี้ YouTube ไม่สำเร็จ: {e}");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::{Query, State};
    use axum::http::{HeaderMap as AxumHeaderMap, StatusCode};
    use axum::response::{IntoResponse, Redirect};
    use axum::routing::{get, post};
    use axum::{Form, Json, Router};
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex as StdMutex;

    #[test]
    fn http_date_parses_rfc1123() {
        assert_eq!(parse_http_date("Wed, 21 Oct 2026 07:28:00 GMT"), Some(1_792_567_680));
        assert_eq!(parse_http_date("Thu, 01 Jan 1970 00:00:00 GMT"), Some(0));
        assert_eq!(parse_http_date("not a date"), None);
    }

    #[test]
    fn set_cookie_parsing_and_domain_scope() {
        let url = Url::parse("https://accounts.google.com/MergeSession").unwrap();
        let now = 1_800_000_000;
        let parsed = parse_set_cookie(
            "SAPISID=abc123; Domain=.google.com; Path=/; Secure; HttpOnly; Expires=Wed, 21 Oct 2026 07:28:00 GMT",
            &url,
            now,
        )
        .unwrap();
        let ParsedSetCookie::Store(c) = parsed else {
            panic!("expected stored cookie");
        };
        assert_eq!(c.name, "SAPISID");
        assert_eq!(c.value, "abc123");
        assert_eq!(c.domain, ".google.com");
        assert!(c.include_subdomains);
        assert!(c.secure);
        assert_eq!(c.path, "/");
        assert_eq!(c.expires, 1_792_567_680);

        // A cookie for an unrelated domain is rejected.
        assert!(parse_set_cookie("SID=x; Domain=.evil.com", &url, now).is_none());

        // Host-only cookie stays scoped to the exact host.
        let ParsedSetCookie::Store(host) =
            parse_set_cookie("LOGIN_INFO=xyz; Path=/", &url, now).unwrap()
        else {
            panic!("expected stored cookie");
        };
        assert_eq!(host.domain, "accounts.google.com");
        assert!(!host.include_subdomains);

        let google_cookies = vec![c];
        let yt = Url::parse("https://www.youtube.com/watch?v=abc").unwrap();
        assert!(cookie_header_for(&google_cookies, &yt).is_none());
        assert!(cookie_header_for(&google_cookies, &url).is_some());
    }

    #[test]
    fn max_age_zero_deletes_cookie() {
        let url = Url::parse("https://www.youtube.com/").unwrap();
        let parsed = parse_set_cookie("SID=gone; Domain=.youtube.com; Path=/; Max-Age=0", &url, 0)
            .unwrap();
        assert!(matches!(parsed, ParsedSetCookie::Delete { .. }));
    }

    #[test]
    fn cookie_file_roundtrip_and_auth_check() {
        let dir = std::env::temp_dir().join(format!("rustoke-auth-test-{}", uuid::Uuid::new_v4()));
        let path = dir.join("cookies.txt");
        let cookies = vec![
            Cookie {
                name: "SAPISID".into(),
                value: "sapi".into(),
                domain: ".youtube.com".into(),
                include_subdomains: true,
                path: "/".into(),
                secure: true,
                expires: 0,
            },
            Cookie {
                name: "SID".into(),
                value: "sid".into(),
                domain: ".youtube.com".into(),
                include_subdomains: true,
                path: "/".into(),
                secure: true,
                expires: 0,
            },
            Cookie {
                name: "PREF".into(),
                value: "hl=th".into(),
                domain: ".youtube.com".into(),
                include_subdomains: true,
                path: "/".into(),
                secure: true,
                expires: 0,
            },
        ];
        write_cookies_file(&path, &cookies).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("# Netscape HTTP Cookie File"));
        assert!(text.contains(".youtube.com\tTRUE\t/\tTRUE\t0\tSAPISID\tsapi"));
        assert!(cookies_file_ok(&path));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tokens_roundtrip() {
        let dir = std::env::temp_dir().join(format!("rustoke-auth-test-{}", uuid::Uuid::new_v4()));
        let path = dir.join("youtube_oauth.json");
        let tokens = Tokens {
            access_token: "at".into(),
            refresh_token: "rt".into(),
            expires_at: 123,
        };
        save_tokens(&path, &tokens).unwrap();
        assert_eq!(load_tokens(&path), Some(tokens));
        remove_auth_files(&path, &dir.join("cookies.txt"));
        assert!(load_tokens(&path).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[derive(Clone, Default)]
    struct MockState {
        token_polls: Arc<AtomicUsize>,
        merged: Arc<StdMutex<bool>>,
    }

    async fn mock_device(State(mock): State<MockState>) -> Json<Value> {
        let _ = mock;
        Json(serde_json::json!({
            "device_code": "dev-code",
            "user_code": "ABCD-EFGH",
            "verification_url": "https://www.google.com/device",
            "interval": 5,
            "expires_in": 1800
        }))
    }

    async fn mock_token(
        State(mock): State<MockState>,
        Form(form): Form<HashMap<String, String>>,
    ) -> impl IntoResponse {
        if form.get("grant_type").map(String::as_str) == Some("refresh_token") {
            if form.get("refresh_token").map(String::as_str) == Some("rt-good") {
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

    async fn mock_oauth_login(headers: AxumHeaderMap) -> impl IntoResponse {
        let auth = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if auth != "Bearer access-1" {
            return (StatusCode::UNAUTHORIZED, "badauth".to_string());
        }
        (StatusCode::OK, "APh-uberauth-123".to_string())
    }

    #[derive(serde::Deserialize)]
    struct MergeQuery {
        uberauth: Option<String>,
    }

    async fn mock_merge(
        Query(q): Query<MergeQuery>,
        headers: AxumHeaderMap,
    ) -> impl IntoResponse {
        let auth = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if q.uberauth.as_deref() != Some("APh-uberauth-123") || auth != "Bearer access-1" {
            return (StatusCode::BAD_REQUEST, "bad merge").into_response();
        }
        let mut resp = Redirect::to("/mock/redirect2").into_response();
        resp.headers_mut().append(
            "set-cookie",
            "SID=sid-value; Path=/; Secure; HttpOnly".parse().unwrap(),
        );
        resp
    }

    async fn mock_redirect2(State(mock): State<MockState>) -> impl IntoResponse {
        *mock.merged.lock().unwrap() = true;
        let mut resp = Redirect::to("/mock/youtube") .into_response();
        resp.headers_mut().append(
            "set-cookie",
            "__Secure-3PAPISID=sapi-value; Path=/; Secure; HttpOnly".parse().unwrap(),
        );
        resp
    }

    #[tokio::test]
    async fn device_login_and_cookie_exchange_against_mock() {
        let mock = MockState::default();
        let app = Router::new()
            .route("/mock/device", post(mock_device))
            .route("/mock/token", post(mock_token))
            .route("/mock/oauth_login", get(mock_oauth_login))
            .route("/mock/merge", get(mock_merge))
            .route("/mock/redirect2", get(mock_redirect2))
            .route(
                "/mock/youtube",
                get(|State(mock): State<MockState>| async move {
                    let _ = mock;
                    let mut resp = StatusCode::OK.into_response();
                    resp.headers_mut().append(
                        "set-cookie",
                        "LOGIN_INFO=login; Path=/; Secure".parse().unwrap(),
                    );
                    resp
                }),
            )
            .with_state(mock.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let base = format!("http://{addr}");
        let ep = Endpoints {
            device_code: format!("{base}/mock/device"),
            token: format!("{base}/mock/token"),
            oauth_login: format!("{base}/mock/oauth_login"),
            merge_session: format!("{base}/mock/merge"),
            youtube_home: format!("{base}/mock/youtube"),
        };
        let http = reqwest::Client::new();

        let code = request_device_code(&http, &ep).await.unwrap();
        assert_eq!(code.user_code, "ABCD-EFGH");
        assert_eq!(code.verification_url, "https://www.google.com/device");

        // Skip the sleep in tests; production uses the server-provided interval.
        let fast_code = DeviceCode {
            interval_secs: 0,
            ..code
        };
        let cancel = CancellationToken::new();
        let token = poll_device_token(&http, &ep, &fast_code, &cancel).await.unwrap();
        assert_eq!(token.access_token, "access-1");
        assert_eq!(token.refresh_token.as_deref(), Some("rt-good"));
        assert_eq!(mock.token_polls.load(Ordering::SeqCst), 2);

        let cookies = exchange_cookies_with("access-1", &ep).await.unwrap();
        assert!(has_auth_cookies(&cookies));
        assert!(cookies
            .iter()
            .any(|c| c.name == "__Secure-3PAPISID" && c.value == "sapi-value"));
        assert!(cookies.iter().any(|c| c.name == "LOGIN_INFO"));
        assert!(*mock.merged.lock().unwrap());

        // Refresh success / invalid_grant.
        let ok = refresh_access_token(&http, &ep, "rt-good").await.unwrap();
        assert_eq!(ok.access_token, "refreshed-access");
        assert!(matches!(
            refresh_access_token(&http, &ep, "rt-bad").await,
            Err(RefreshFailure::InvalidGrant)
        ));

        // Wrong token is rejected by OAuthLogin.
        assert!(exchange_cookies_with("wrong", &ep).await.is_err());

        server.abort();
    }
}
