//! Requests to YouTube Music's own InnerTube API, as music.youtube.com sends
//! them signed out (the `WEB_REMIX` client).

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::sync::Mutex;

const ORIGIN: &str = "https://music.youtube.com";
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";
/// Used until the live version is read from music.youtube.com.
const FALLBACK_VERSION: &str = "1.20261006.10.00";
/// Accepts YouTube's cookie consent, so requests get content, not a consent page.
const CONSENT: &str = "SOCS=CAISAiAD";
/// How long a client version and visitor id are trusted.
const REFRESH: Duration = Duration::from_secs(24 * 3600);
/// How soon the page is read again after it could not be.
const PAGE_RETRY: Duration = Duration::from_secs(10 * 60);
/// Requests refused together share one fresh read of the page.
const FRESH_FOR: Duration = Duration::from_secs(10);
/// YouTube refuses the odd request at random and takes it a moment later.
const RETRY_WAITS: [u64; 3] = [500, 1_500, 3_000];
/// What pages are asked for in, because the parser tells kinds of rows apart by
/// a few words. Many Thai songs are then named in Latin letters.
const ENGLISH: &str = "en";

#[derive(Clone)]
struct Web {
    version: String,
    visitor_data: String,
    read_at: Instant,
    expires: Instant,
}

pub struct Ytm {
    pub(super) http: reqwest::Client,
    web: Mutex<Option<Web>>,
}

struct CallError {
    retry: bool,
    /// The request itself looks out of date.
    stale: bool,
    message: String,
}

pub(super) fn client(user_agent: &str) -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(user_agent)
        .connect_timeout(Duration::from_secs(8))
        .build()
        .unwrap_or_default()
}

pub(super) fn network_error(e: reqwest::Error) -> String {
    format!("เชื่อมต่อ YouTube Music ไม่สำเร็จ: {}", e.without_url())
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let rest = &text[text.find(start)? + start.len()..];
    Some(&rest[..rest.find(end)?])
}

impl Ytm {
    pub fn new() -> Self {
        Self {
            http: client(UA),
            web: Mutex::new(None),
        }
    }

    /// The client version and visitor id, read from music.youtube.com when
    /// missing, old, or `fresh` (a request was refused with the current ones).
    async fn web(&self, fresh: bool) -> Web {
        let mut slot = self.web.lock().await;
        if let Some(web) = slot.as_ref()
            && Instant::now() < web.expires
            && !(fresh && web.read_at.elapsed() > FRESH_FOR)
        {
            return web.clone();
        }
        let now = Instant::now();
        let web = match self.read_page().await {
            Ok((version, visitor_data)) => Web {
                version,
                visitor_data,
                read_at: now,
                expires: now + REFRESH,
            },
            Err(e) => {
                eprintln!("[ytm] อ่านหน้า music.youtube.com ไม่สำเร็จ: {e}");
                let old = slot.take();
                Web {
                    version: old
                        .as_ref()
                        .map_or_else(|| FALLBACK_VERSION.to_string(), |w| w.version.clone()),
                    // A refused id is not worth keeping: an answer brings a new one.
                    visitor_data: old
                        .filter(|_| !fresh)
                        .map(|w| w.visitor_data)
                        .unwrap_or_default(),
                    read_at: now,
                    expires: now + PAGE_RETRY,
                }
            }
        };
        slot.insert(web).clone()
    }

    async fn read_page(&self) -> Result<(String, String), String> {
        let html = self
            .http
            .get(ORIGIN)
            .header("Cookie", CONSENT)
            .header("Accept-Language", "en")
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(network_error)?
            .text()
            .await
            .map_err(network_error)?;
        let visitor = between(&html, "\"VISITOR_DATA\":\"", "\"")
            .ok_or_else(|| "ไม่พบข้อมูลผู้เข้าชมในหน้าเว็บ".to_string())?;
        let version =
            between(&html, "\"INNERTUBE_CLIENT_VERSION\":\"", "\"").unwrap_or(FALLBACK_VERSION);
        Ok((version.to_string(), visitor.to_string()))
    }

    /// An anonymous visitor id, which the player needs too.
    pub(super) async fn visitor_data(&self, fresh: bool) -> Result<String, String> {
        let web = self.web(fresh).await;
        if !web.visitor_data.is_empty() {
            return Ok(web.visitor_data);
        }
        // The page gave none, but any answer brings one, and this one is small.
        self.call("music/get_search_suggestions", json!({ "input": "" }))
            .await?;
        let visitor = self.web(false).await.visitor_data;
        if visitor.is_empty() {
            return Err("เริ่มเซสชัน YouTube Music ไม่สำเร็จ".to_string());
        }
        Ok(visitor)
    }

    /// POST `body` to `/youtubei/v1/<endpoint>`.
    pub(super) async fn call(&self, endpoint: &str, body: Value) -> Result<Value, String> {
        let mut last = match self.call_once(endpoint, &body, ENGLISH, false).await {
            Ok(answer) => return Ok(answer),
            Err(e) => e,
        };
        for (attempt, wait) in RETRY_WAITS.into_iter().enumerate() {
            if !last.retry {
                break;
            }
            tokio::time::sleep(Duration::from_millis(wait)).await;
            let fresh = last.stale || attempt + 1 == RETRY_WAITS.len();
            last = match self.call_once(endpoint, &body, ENGLISH, fresh).await {
                Ok(answer) => return Ok(answer),
                Err(e) => e,
            };
        }
        Err(last.message)
    }

    /// Like `call`, but for answers not worth waiting for: tried only once.
    pub(super) async fn call_briefly(&self, endpoint: &str, body: Value) -> Result<Value, String> {
        let answer = self.call_once(endpoint, &body, ENGLISH, false).await;
        answer.map_err(|e| e.message)
    }

    /// Like `call_briefly`, with names in Thai where YouTube Music knows them.
    pub(super) async fn call_in_thai(&self, endpoint: &str, body: Value) -> Result<Value, String> {
        let answer = self.call_once(endpoint, &body, "th", false).await;
        answer.map_err(|e| e.message)
    }

    async fn call_once(
        &self,
        endpoint: &str,
        body: &Value,
        language: &str,
        fresh: bool,
    ) -> Result<Value, CallError> {
        let web = self.web(fresh).await;
        let mut payload = body.clone();
        payload["context"] = json!({
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": web.version,
                "platform": "DESKTOP",
                "originalUrl": ORIGIN,
                "visitorData": web.visitor_data,
                "hl": language,
                "gl": "US",
            },
            "request": { "useSsl": true },
            "user": { "lockedSafetyMode": false },
        });
        let mut request = self
            .http
            .post(format!("{ORIGIN}/youtubei/v1/{endpoint}?prettyPrint=false"))
            .header("Origin", ORIGIN)
            .header("X-Origin", ORIGIN)
            .header("Referer", ORIGIN)
            .header("Cookie", CONSENT)
            .header("X-YouTube-Client-Name", "67")
            .header("X-YouTube-Client-Version", &web.version)
            .timeout(Duration::from_secs(15));
        if !web.visitor_data.is_empty() {
            request = request.header("X-Goog-Visitor-Id", &web.visitor_data);
        }
        let failed = |e: reqwest::Error| CallError {
            // Offline, every try fails the same way.
            retry: e.is_timeout(),
            stale: false,
            message: network_error(e),
        };
        let response = request.json(&payload).send().await.map_err(failed)?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(CallError {
                retry: matches!(status, 400 | 403 | 429 | 500..),
                stale: status == 400,
                message: format!("YouTube Music ไม่ตอบคำขอนี้ (HTTP {status})"),
            });
        }
        let answer: Value = response.json().await.map_err(failed)?;
        if web.visitor_data.is_empty()
            && let Some(visitor) = answer["responseContext"]["visitorData"].as_str()
            && let Some(slot) = self.web.lock().await.as_mut()
            && slot.visitor_data.is_empty()
        {
            slot.visitor_data = visitor.to_string();
        }
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn between_finds_page_values() {
        let html =
            r#"ytcfg.set({"INNERTUBE_CLIENT_VERSION":"1.2026.10","VISITOR_DATA":"Cgt4%3D"});"#;
        let find = |key| between(html, key, "\"");
        assert_eq!(find("\"VISITOR_DATA\":\""), Some("Cgt4%3D"));
        assert_eq!(find("\"INNERTUBE_CLIENT_VERSION\":\""), Some("1.2026.10"));
        assert_eq!(find("\"MISSING\":\""), None);
    }
}
