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
) -> Result<(String, &'static str), String> {
    let filter = FormatFilter {
        format_type: FormatType::AudioOnly,
        quality: QualityPreference::Highest,
        container: None,
    };
    let format =
        select_format(info, &filter).map_err(|e| format!("ไม่พบฟอร์แมตเสียงจาก YouTube: {e}"))?;
    let ext = audio_ext_for_mime(&format.mime_type);
    Ok((stream_url(client, format)?, ext))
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

fn audio_ext_for_mime(mime: &str) -> &'static str {
    let mime = mime.to_ascii_lowercase();
    [
        ("webm", "webm"),
        ("mp4", "m4a"),
        ("3gpp", "3gp"),
        ("mpeg", "mp3"),
    ]
    .into_iter()
    .find(|(kind, _)| mime.contains(kind))
    .map_or("bin", |(_, ext)| ext)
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
    let (audio_url, _ext) = resolve_audio_stream(client, info)?;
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
/// favour of the next client.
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
                403 | 429 | 500.. => {}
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
/// playback error.
pub async fn resolve_video_streams_skipping(
    client: &Innertube,
    video_id: &str,
    quality: VideoQuality,
    skip_urls: &[String],
) -> Result<VideoStreams, String> {
    let http = &client.session.http_client;
    let mut last_err = String::new();
    let mut gated_fallback: Option<VideoStreams> = None;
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
        last_err = "YouTube ปฏิเสธการเปิดลิงก์สตรีม (HTTP 403)".to_string();
        gated_fallback.get_or_insert(streams);
    }
    // No candidate passed the probe (e.g. probe was transiently blocked). Return
    // the first resolved candidate so the caller can still try and recover.
    gated_fallback.ok_or(last_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_audio_extension() {
        assert_eq!(audio_ext_for_mime("audio/webm; codecs=\"opus\""), "webm");
        assert_eq!(audio_ext_for_mime("audio/mp4; codecs=\"mp4a.40.2\""), "m4a");
        assert_eq!(audio_ext_for_mime("audio/mpeg"), "mp3");
        assert_eq!(audio_ext_for_mime("application/octet-stream"), "bin");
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
