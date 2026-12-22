//! YouTube login via the Smart TV device-code flow.
//!
//! The user opens the verification URL on a phone/computer and enters the short
//! code shown in the app. Google then issues OAuth2 tokens for the YouTube on TV
//! client (the same flow YouTube.js / Liner use). The tokens are used directly
//! with `innertube-rs` — no browser cookies are minted or exchanged.

mod oauth;
mod tokens;

use std::sync::Arc;
use std::time::Duration;

use innertube_rs::constants::clients;
use innertube_rs::{Innertube, OAuth2, OAuth2ClientID, Session, SessionOptions};
use tokio_util::sync::CancellationToken;

use crate::state::Shared;
use crate::youtube::map_innertube_error;
use oauth::{RefreshFailure, poll_device_token, refresh_access_token, request_device_code};
use tokens::{
    Tokens, legacy_cookies_path, load_tokens, now_unix, remove_auth_files, save_tokens, tokens_path,
};

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const DEVICE_GRANT: &str = "http://oauth.net/grant_type/device/1.0";
const HTTP_TIMEOUT: Duration = Duration::from_secs(20);
const REFRESH_MARGIN_SECS: i64 = 60;
const CANCELLED: &str = "__cancelled__";

// ---------------------------------------------------------------------
// Login state (shared with the desktop GUI)
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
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

#[derive(Default)]
pub struct State {
    pub phase: Phase,
    pub tokens: Option<Tokens>,
    pub cancel: Option<CancellationToken>,
    /// Guards against a cancelled/older login task writing into a newer state.
    pub generation: u64,
}

impl State {
    fn is_logged_in(&self) -> bool {
        matches!(self.phase, Phase::LoggedIn) && self.tokens.is_some()
    }

    /// Cancel any login in progress and invalidate its task.
    fn supersede(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            cancel.cancel();
        }
        self.generation = self.generation.wrapping_add(1);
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
        ..State::default()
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

    let refresh_token = token
        .refresh_token
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Google ไม่ได้ส่ง refresh token กลับมา — ลองล็อกอินใหม่อีกครั้ง".to_string())?;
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
        st.tokens = Some(tokens);
        st.phase = Phase::LoggedIn;
        st.cancel = None;
    }
    // Drop the cached account session so the next request uses the new tokens.
    *shared.yt_account_client.lock().await = None;
    Ok(())
}

impl Shared {
    pub fn youtube_phase(&self) -> Phase {
        self.youtube_auth.lock().unwrap().phase.clone()
    }

    pub fn youtube_is_logged_in(&self) -> bool {
        self.youtube_auth.lock().unwrap().is_logged_in()
    }

    /// Start the Smart TV device-code login in the background.
    pub fn start_youtube_login(self: &Arc<Self>) {
        let cancel = CancellationToken::new();
        let generation = {
            let mut st = self.youtube_auth.lock().unwrap();
            st.supersede();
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
        st.supersede();
        if !st.is_logged_in() {
            st.phase = Phase::LoggedOut;
        }
    }

    pub fn logout_youtube(self: &Arc<Self>) {
        self.clear_youtube_auth(Phase::LoggedOut);
        let shared = self.clone();
        self.spawn_bg(async move {
            *shared.yt_account_client.lock().await = None;
        });
    }

    fn clear_youtube_auth(&self, phase: Phase) {
        {
            let mut st = self.youtube_auth.lock().unwrap();
            st.supersede();
            st.tokens = None;
            st.phase = phase;
        }
        remove_auth_files();
    }

    fn saved_tokens(&self) -> Option<Tokens> {
        let st = self.youtube_auth.lock().unwrap();
        st.is_logged_in().then(|| st.tokens.clone()).flatten()
    }

    /// Saved tokens that are currently valid, refreshing them with the TV OAuth
    /// client when the access token is about to expire. `None` when logged out
    /// or when the refresh token is no longer valid.
    async fn fresh_saved_tokens(&self) -> Option<Tokens> {
        let is_fresh = |t: &Tokens| t.expires_at > now_unix() + REFRESH_MARGIN_SECS;
        let tokens = self.saved_tokens()?;
        if is_fresh(&tokens) {
            return Some(tokens);
        }

        // Another task may have refreshed them while this one waited.
        let _guard = self.youtube_refresh_lock.lock().await;
        let mut tokens = self.saved_tokens()?;
        if is_fresh(&tokens) {
            return Some(tokens);
        }

        let client = if tokens.client_id.trim().is_empty() || tokens.client_secret.trim().is_empty()
        {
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
                self.clear_youtube_auth(Phase::Error(
                    "เซสชัน YouTube หมดอายุหรือถูกยกเลิก — กรุณาล็อกอิน YouTube ใหม่อีกครั้ง".to_string(),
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
        let client = Arc::new(Innertube::new().await.map_err(map_innertube_error)?);
        *guard = Some(client.clone());
        Ok(client)
    }

    /// Replace the anonymous session after YouTube refused its streams. YouTube
    /// decides that per session, so asking again with the same one never helps.
    /// Returns the current client if another song already replaced `refused`.
    pub async fn renew_youtube_client(
        &self,
        refused: &Arc<Innertube>,
    ) -> Result<Arc<Innertube>, String> {
        let mut guard = self.yt_client.lock().await;
        if let Some(client) = guard.as_ref()
            && !Arc::ptr_eq(client, refused)
        {
            return Ok(client.clone());
        }
        let session = Session::create(SessionOptions::default())
            .await
            .map_err(map_innertube_error)?;
        // The player script is the same for every session.
        let client = Arc::new(Innertube {
            session: Arc::new(session),
            player: refused.player.clone(),
        });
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
            .map_err(map_innertube_error)?;
        client
            .session
            .sign_in_with_tokens(oauth)
            .await
            .map_err(map_innertube_error)?;
        self.sync_tokens_from_session(&client);
        let client = Arc::new(client);
        *guard = Some(client.clone());
        Ok(client)
    }
}

#[cfg(test)]
mod tests {
    use super::oauth::DeviceCode;
    use super::*;
    use axum::extract::State as AxumState;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum::routing::post;
    use axum::{Json, Router};
    use serde_json::Value;
    use std::sync::Mutex as StdMutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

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
    fn superseding_a_login_cancels_it() {
        let token = CancellationToken::new();
        let mut st = State {
            phase: Phase::LoggedIn,
            cancel: Some(token.clone()),
            ..State::default()
        };
        assert!(!st.is_logged_in(), "needs tokens as well");
        st.supersede();
        assert!(token.is_cancelled());
        assert!(st.cancel.is_none());
        assert_eq!(st.generation, 1);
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
        *mock.last_grant.lock().unwrap() = body
            .get("grant_type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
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
        assert!(
            poll_device_token(&http, &token_url, &client, &code, &cancel2)
                .await
                .is_err()
        );

        server.abort();
    }
}
