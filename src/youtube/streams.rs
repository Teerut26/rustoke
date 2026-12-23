//! Direct stream URL selection for audio downloads and in-app video playback.

use std::time::Duration;

use innertube_rs::constants::{DEFAULT_USER_AGENT, clients};
use innertube_rs::endpoints::player::{resolve_stream_url_full, select_format};
use innertube_rs::models::video::PlayerResponse;
use innertube_rs::{FormatFilter, FormatType, Innertube, QualityPreference, StreamingFormat};

use crate::video::VideoQuality;

use super::{STREAM_CLIENTS, fetch_player_response, map_innertube_error};

/// Resolve a playable audio stream URL + container extension from a player response.
pub(super) fn resolve_audio_stream(
    client: &Innertube,
    info: &PlayerResponse,
) -> Result<String, String> {
    let filter = FormatFilter {
        format_type: FormatType::AudioOnly,
        quality: QualityPreference::Highest,
        container: None,
    };
    let format =
        select_format(info, &filter).map_err(|e| format!("ไม่พบฟอร์แมตเสียงจาก YouTube: {e}"))?;
    stream_url(client, format)
}

fn stream_url(client: &Innertube, format: &StreamingFormat) -> Result<String, String> {
    resolve_stream_url_full(
        format,
        &client.player.decipherer,
        client.session.po_token.as_deref(),
        None,
    )
    .map_err(map_innertube_error)
}

/// Like `resolve_audio_stream`, but only what the app decodes by itself: Opus or
/// AAC-LC in stereo. Some videos also have surround sound.
pub(super) fn resolve_song_stream(
    client: &Innertube,
    info: &PlayerResponse,
) -> Result<String, String> {
    let mut info = info.clone();
    if let Some(data) = &mut info.streaming_data {
        data.adaptive_formats.retain(is_decodable);
    }
    resolve_audio_stream(client, &info)
}

fn is_decodable(format: &StreamingFormat) -> bool {
    let codec = |name| format.mime_type.contains(name);
    (codec("opus") || codec("mp4a.40.2")) && format.audio_channels.is_none_or(|n| n <= 2)
}

/// Direct stream URLs for video playback (never written to disk).
#[derive(Clone, Debug)]
pub struct VideoStreams {
    pub audio_url: String,
    pub video_url: String,
    pub quality: VideoQuality,
    /// User-Agent of the InnerTube client that issued the stream URLs.
    pub user_agent: String,
}

/// InnerTube puts the issuing client into the `c=` query parameter. Signed
/// googlevideo URLs can be bound to that client/UA, so ffmpeg should identify
/// itself the same way.
fn user_agent_for_stream_url(url: &str) -> &'static str {
    let issuer = reqwest::Url::parse(url).ok().and_then(|url| {
        url.query_pairs()
            .find(|(key, _)| key == "c")
            .map(|(_, value)| value.to_ascii_uppercase())
    });
    match issuer.as_deref() {
        Some("VISIONOS") => clients::VISIONOS_USER_AGENT,
        Some("ANDROID_VR") => clients::ANDROID_VR_USER_AGENT,
        Some("IOS") => clients::IOS_USER_AGENT,
        Some("ANDROID") => clients::ANDROID_USER_AGENT,
        Some("MWEB") => clients::MWEB_USER_AGENT,
        Some("WEB") => clients::WEB_USER_AGENT,
        Some("TVHTML5") => clients::TV_USER_AGENT,
        _ => DEFAULT_USER_AGENT,
    }
}

/// Pick a video-only stream suitable for in-app playback (MP4, no
/// larger than the chosen quality when possible).
fn select_video_format(
    info: &PlayerResponse,
    quality: VideoQuality,
) -> Result<&StreamingFormat, String> {
    let streaming_data = info
        .streaming_data
        .as_ref()
        .ok_or_else(|| "ไม่พบข้อมูลสตรีมวิดีโอจาก YouTube".to_string())?;
    let adaptive = &streaming_data.adaptive_formats;
    let muxed = &streaming_data.formats;
    let is_any_video = |f: &&StreamingFormat| f.mime_type.starts_with("video/");

    // Most suitable group first; the first non-empty one wins.
    let groups: [Vec<&StreamingFormat>; 4] = [
        adaptive
            .iter()
            .filter(|f| f.is_video_only() && f.mime_type.contains("video/mp4"))
            .collect(),
        adaptive.iter().filter(|f| f.is_video_only()).collect(),
        adaptive.iter().filter(is_any_video).collect(),
        muxed.iter().filter(is_any_video).collect(),
    ];
    let candidates = groups
        .into_iter()
        .find(|group| !group.is_empty())
        .ok_or_else(|| "ไม่พบฟอร์แมตวิดีโอจาก YouTube".to_string())?;
    // Prefer the highest available up to the chosen quality, otherwise the
    // smallest one above it. Nearly every machine decodes H.264 in hardware.
    let is_h264 = |f: &StreamingFormat| f.mime_type.contains("avc1");
    let capped = candidates
        .iter()
        .filter(|f| f.height.unwrap_or(0) <= quality.height())
        .max_by_key(|f| (f.height.unwrap_or(0), is_h264(f), f.bitrate));
    capped
        .or_else(|| {
            candidates
                .iter()
                .min_by_key(|f| (f.height.unwrap_or(u32::MAX), !is_h264(f), f.bitrate))
        })
        .copied()
        .ok_or_else(|| "ไม่พบฟอร์แมตวิดีโอจาก YouTube".to_string())
}

fn resolve_video_streams_from_response(
    client: &Innertube,
    info: &PlayerResponse,
    quality: VideoQuality,
) -> Result<VideoStreams, String> {
    let audio_url = resolve_audio_stream(client, info)?;
    let video_format = select_video_format(info, quality)?;
    let video_url = stream_url(client, video_format)?;
    let user_agent = user_agent_for_stream_url(&audio_url).to_string();
    Ok(VideoStreams {
        audio_url,
        video_url,
        quality,
        user_agent,
    })
}

/// Check whether a googlevideo URL accepts ffmpeg's default open-ended stream
/// request (`Range: bytes=0-`). YouTube now serves some client URLs only for
/// bounded ranges (e.g. ~1 MiB chunks) and rejects plain/open-ended requests
/// with HTTP 403, which breaks ffmpeg's HTTP input. Such URLs are skipped in
/// favour of the next client. A 403 does not change on a retry.
async fn probe_open_range(http: &reqwest::Client, url: &str) -> bool {
    for attempt in 0..2 {
        let result = tokio::time::timeout(
            Duration::from_secs(8),
            http.get(url).header("Range", "bytes=0-").send(),
        )
        .await;
        if let Ok(Ok(resp)) = result {
            match resp.status().as_u16() {
                200 | 206 => return true,
                429 | 500.. => {}
                _ => return false,
            }
        }
        if attempt == 0 {
            tokio::time::sleep(Duration::from_millis(700)).await;
        }
    }
    false
}

/// Resolve fresh direct audio + video stream URLs for a video ID, trying each
/// InnerTube client in turn. Candidates that are range-gated (rejected when
/// opened without a bounded Range, as ffmpeg does) are skipped. URLs listed in
/// `skip_urls` are ignored so callers can retry with a fresh client after a
/// playback error. When any client was refused, the error says so
/// (`is_download_blocked_error`): a new session may be accepted.
pub async fn resolve_video_streams_skipping(
    client: &Innertube,
    video_id: &str,
    quality: VideoQuality,
    skip_urls: &[String],
) -> Result<VideoStreams, String> {
    let http = &client.session.http_client;
    let mut last_err = String::new();
    let mut refused = false;
    for client_name in STREAM_CLIENTS {
        let result = fetch_player_response(client, video_id, client_name)
            .await
            .and_then(|info| resolve_video_streams_from_response(client, &info, quality));
        let streams = match result {
            Ok(streams) => streams,
            Err(e) => {
                eprintln!("[youtube] ดึงลิงก์สตรีมวิดีโอไม่สำเร็จ ({client_name}): {e}");
                last_err = e;
                continue;
            }
        };
        if skip_urls.contains(&streams.audio_url) || skip_urls.contains(&streams.video_url) {
            last_err = "ลิงก์สตรีมที่ได้ถูกใช้ไปแล้ว".to_string();
            continue;
        }
        let (audio_ok, video_ok) = tokio::join!(
            probe_open_range(http, &streams.audio_url),
            probe_open_range(http, &streams.video_url),
        );
        if audio_ok && video_ok {
            return Ok(streams);
        }
        eprintln!(
            "[youtube] ลิงก์สตรีมจากไคลเอนต์ {client_name} ไม่รับการเปิดแบบสตรีมต่อเนื่อง — ลองไคลเอนต์ถัดไป"
        );
        refused = true;
    }
    if refused {
        last_err = "YouTube ปฏิเสธการเปิดลิงก์สตรีม (HTTP 403)".to_string();
    }
    Err(last_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_come_only_in_formats_the_app_decodes() {
        let decodable = |mime: &str, channels: u32| {
            let format = serde_json::json!({
                "itag": 1, "mimeType": mime, "bitrate": 1, "audioChannels": channels,
            });
            is_decodable(&serde_json::from_value(format).unwrap())
        };
        assert!(decodable("audio/webm; codecs=\"opus\"", 2));
        assert!(decodable("audio/mp4; codecs=\"mp4a.40.2\"", 2));
        assert!(!decodable("audio/mp4; codecs=\"mp4a.40.5\"", 2));
        assert!(!decodable("audio/mp4; codecs=\"ec-3\"", 6));
        assert!(!decodable("audio/webm; codecs=\"opus\"", 6));
    }

    #[test]
    fn maps_stream_url_client_to_user_agent() {
        assert_eq!(
            user_agent_for_stream_url(
                "https://rr1---sn.googlevideo.com/videoplayback?c=VISIONOS&itag=251"
            ),
            clients::VISIONOS_USER_AGENT
        );
        assert_eq!(
            user_agent_for_stream_url(
                "https://rr1---sn.googlevideo.com/videoplayback?c=IOS&itag=140"
            ),
            clients::IOS_USER_AGENT
        );
        assert_eq!(
            user_agent_for_stream_url("https://rr1---sn.googlevideo.com/videoplayback?itag=140"),
            DEFAULT_USER_AGENT
        );
    }
}
