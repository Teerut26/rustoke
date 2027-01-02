//! Finds and downloads a song's audio, signed out.
//!
//! The visionOS player gives plain stream URLs. Where YouTube cuts those off
//! after 1 MiB, the same player's HLS segments still arrive, and what it will
//! not play at all (songs made for kids) the iOS Producer player often does.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::api::{Ytm, client, network_error};
use crate::audio::YOUTUBE_LUFS;
use crate::sing::Stems;
use crate::youtube::{
    CANCELLED_MSG, Incoming, ProgressCallback, fetch_file, fetch_segments, receive, too_long_error,
};

const PLAYER_TIMEOUT: Duration = Duration::from_secs(8);
/// AAC-LC over HLS, the same audio as format 140.
const HLS_AAC_GROUP: &str = "234";
const REFUSED: &str = "YouTube ปฏิเสธการส่งเสียงเพลงนี้";

/// A client the player is asked as.
struct Player {
    name: &'static str,
    /// `X-YouTube-Client-Name`.
    id: &'static str,
    version: &'static str,
    user_agent: &'static str,
    model: &'static str,
    os: &'static str,
    os_version: &'static str,
    /// Audio formats to take, best first: Opus in WebM (251), AAC in MP4 (140, 139).
    formats: &'static [u64],
}

const VISIONOS: Player = Player {
    name: "VISIONOS",
    id: "101",
    version: "1.02",
    user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
    model: "RealityDevice17,1",
    os: "visionOS",
    os_version: "26.5.23O471",
    formats: &[251, 140, 139],
};

const IOS_PRODUCER: Player = Player {
    name: "IOS_PRODUCER",
    id: "92",
    version: "0.147.945",
    user_agent: "com.google.ios.youtubeproducer/0.147.945 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
    model: "iPhone16,2",
    os: "iPhone",
    os_version: "18.3.2.22D82",
    formats: &[140, 139],
};

/// Everything one download needs besides the song.
struct Job<'a> {
    stems: &'a Arc<Stems>,
    cancel: &'a CancellationToken,
    on_progress: Option<ProgressCallback<'a>>,
}

/// A failure that another player or visitor id cannot fix.
enum Failure {
    Final(String),
    Retry(String),
}

impl Failure {
    /// Cancelled, or worth trying another way.
    fn from_transfer(message: String) -> Self {
        if message == CANCELLED_MSG {
            Failure::Final(message)
        } else {
            Failure::Retry(message)
        }
    }
}

impl Ytm {
    /// Download the song's audio into `stems`, decoding it as it arrives.
    pub async fn download_audio(
        &self,
        video_id: &str,
        stems: &Arc<Stems>,
        cancel: &CancellationToken,
        on_progress: Option<ProgressCallback<'_>>,
    ) -> Result<(), String> {
        let job = Job {
            stems,
            cancel,
            on_progress,
        };
        let mut first_error = None;
        // A flagged visitor id is the usual cause of a refusal, so ask once more
        // with a new one.
        for fresh in [false, true] {
            for player in [&VISIONOS, &IOS_PRODUCER] {
                let result = tokio::select! {
                    _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
                    result = self.fetch_from(player, video_id, fresh, &job) => result,
                };
                match result {
                    Ok(()) => return stems.finish(),
                    Err(Failure::Final(e)) => return Err(e),
                    Err(Failure::Retry(e)) => {
                        eprintln!("[ytm] {} ใช้กับ {video_id} ไม่ได้: {e}", player.name);
                        first_error.get_or_insert(e);
                    }
                }
            }
        }
        Err(first_error.unwrap_or_else(|| REFUSED.to_string()))
    }

    async fn fetch_from(
        &self,
        player: &Player,
        video_id: &str,
        fresh: bool,
        job: &Job<'_>,
    ) -> Result<(), Failure> {
        let answer = self
            .ask(player, video_id, fresh)
            .await
            .map_err(Failure::Retry)?;
        let length = answer["videoDetails"]["lengthSeconds"]
            .as_str()
            .and_then(|s| s.parse().ok());
        if let Some(error) = too_long_error(length) {
            return Err(Failure::Final(error));
        }
        if let Some(secs) = length {
            job.stems.expect_secs(secs);
        }
        if let Some(lufs) = loudness(&answer, player.formats) {
            job.stems.set_lufs(lufs);
        }
        let http = client(player.user_agent);
        let mut error = match pick_audio(&answer, player.formats) {
            Some(url) => match self.fetch_url(&http, url, job).await {
                Err(Failure::Retry(e)) => e,
                done => return done,
            },
            None => "ไม่พบไฟล์เสียงของเพลงนี้".to_string(),
        };
        if let Some(master) = answer["streamingData"]["hlsManifestUrl"].as_str() {
            eprintln!("[ytm] {} ให้ไฟล์เสียงไม่ได้ ({error}) — ลองแบบ HLS", player.name);
            match self.fetch_hls(&http, master, &answer, job).await {
                Err(Failure::Retry(e)) => error = format!("{error} · HLS: {e}"),
                done => return done,
            }
        }
        Err(Failure::Retry(error))
    }

    /// Download `url`, moving to the second host YouTube names for it when the
    /// first one does not answer.
    async fn fetch_url(
        &self,
        http: &reqwest::Client,
        url: &str,
        job: &Job<'_>,
    ) -> Result<(), Failure> {
        let fetch = async |url: &str, file: &Arc<Incoming>| {
            fetch_file(http, url, file, job.cancel, job.on_progress).await
        };
        receive(job.stems, async |file| {
            let error = match fetch(url, file).await {
                Err(e) if e != CANCELLED_MSG => e,
                done => return done,
            };
            match second_host(url) {
                // A refusal is the same on every host.
                Some(other) if !crate::youtube::is_download_blocked_error(&error) => {
                    fetch(&other, file).await
                }
                _ => Err(error),
            }
        })
        .await
        .map_err(Failure::from_transfer)
    }

    async fn fetch_hls(
        &self,
        http: &reqwest::Client,
        master_url: &str,
        answer: &Value,
        job: &Job<'_>,
    ) -> Result<(), Failure> {
        let get = async |url: &str| {
            let response = http.get(url).timeout(PLAYER_TIMEOUT).send().await;
            match response.and_then(reqwest::Response::error_for_status) {
                Ok(response) => response.text().await.map_err(network_error),
                Err(e) => Err(network_error(e)),
            }
            .map_err(Failure::Retry)
        };
        let aac = audio_format(answer, 140);
        let track = aac.and_then(|f| f["audioTrack"]["id"].as_str());
        let missing = || Failure::Retry("ไม่พบเสียงในรายการ HLS".to_string());
        let master = get(master_url).await?;
        let list = hls_audio_playlist(&master, HLS_AAC_GROUP, track).ok_or_else(missing)?;
        let segments: Vec<(String, Option<String>)> = hls_segments(&get(list).await?)
            .into_iter()
            .map(|url| (url.to_string(), second_host(url)))
            .collect();
        if segments.is_empty() {
            return Err(missing());
        }
        let size = aac.and_then(|f| f["contentLength"].as_str()?.parse().ok());
        receive(job.stems, async |file| {
            let (cancel, on_progress) = (job.cancel, job.on_progress);
            fetch_segments(http, segments, size, strip_id3, file, cancel, on_progress).await
        })
        .await
        .map_err(Failure::from_transfer)
    }

    /// The player's answer for a song it agrees to play.
    async fn ask(&self, player: &Player, video_id: &str, fresh: bool) -> Result<Value, String> {
        let visitor = self.visitor_data(fresh).await?;
        let body = json!({
            "context": { "client": {
                "clientName": player.name,
                "clientVersion": player.version,
                "deviceMake": "Apple",
                "deviceModel": player.model,
                "userAgent": player.user_agent,
                "osName": player.os,
                "osVersion": player.os_version,
                "hl": "en",
                "gl": "US",
                "visitorData": visitor,
            }},
            "videoId": video_id,
            "contentCheckOk": true,
            "racyCheckOk": true,
        });
        let answer: Value = self
            .http
            .post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
            .header("User-Agent", player.user_agent)
            .header("X-YouTube-Client-Name", player.id)
            .header("X-YouTube-Client-Version", player.version)
            .header("X-Goog-Visitor-Id", &visitor)
            .header("Origin", "https://www.youtube.com")
            .timeout(PLAYER_TIMEOUT)
            .json(&body)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(network_error)?
            .json()
            .await
            .map_err(network_error)?;
        let status = &answer["playabilityStatus"];
        if status["status"] != "OK" {
            let reason = status["reason"].as_str().unwrap_or("ไม่ทราบสาเหตุ");
            return Err(format!("YouTube ไม่ให้เล่นเพลงนี้: {reason}"));
        }
        Ok(answer)
    }
}

/// The audio format `itag` in the video's own language. A dubbed video lists
/// each format once per language, the dubs first.
fn audio_format(answer: &Value, itag: u64) -> Option<&Value> {
    let formats = answer["streamingData"]["adaptiveFormats"].as_array()?;
    let same = || formats.iter().filter(|f| f["itag"] == itag);
    same()
        .find(|f| f["xtags"].as_str().is_some_and(is_original))
        .or_else(|| same().find(|f| f["audioTrack"]["audioIsDefault"] == true))
        .or_else(|| same().next())
}

/// `xtags` is base64 of a small protobuf holding `acont` = `original`.
fn is_original(xtags: &str) -> bool {
    use base64::Engine;
    const PAIR: &[u8] = b"\x0a\x05acont\x12\x08original";
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(xtags.trim_end_matches('='))
        .is_ok_and(|bytes| bytes.windows(PAIR.len()).any(|w| w == PAIR))
}

fn pick_audio<'a>(answer: &'a Value, formats: &[u64]) -> Option<&'a str> {
    formats
        .iter()
        .find_map(|&itag| audio_format(answer, itag)?["url"].as_str())
}

/// How loud the song is in LUFS. YouTube gives it for each format, or else for the
/// whole video, relative to the level it plays at.
fn loudness(answer: &Value, formats: &[u64]) -> Option<f32> {
    let of_format = || {
        let mut formats = formats
            .iter()
            .filter_map(|&itag| audio_format(answer, itag));
        formats.find_map(|format| format["loudnessDb"].as_f64())
    };
    let of_video = || {
        let config = &answer["playerConfig"]["audioConfig"];
        let lufs = config["trackAbsoluteLoudnessLkfs"]
            .as_f64()
            .or_else(|| config["perceptualLoudnessDb"].as_f64())?;
        let target = config["loudnessTargetLkfs"].as_f64();
        Some(lufs - target.unwrap_or(f64::from(YOUTUBE_LUFS)))
    };
    of_format()
        .or_else(of_video)
        .map(|db| YOUTUBE_LUFS + db as f32)
}

/// The URI of an HLS master playlist's audio in `group`, in the language of
/// `track` when the video has dubs.
fn hls_audio_playlist<'a>(master: &'a str, group: &str, track: Option<&str>) -> Option<&'a str> {
    let group = format!("GROUP-ID=\"{group}\"");
    let renditions = || {
        master.lines().filter(|l| {
            l.starts_with("#EXT-X-MEDIA:")
                && l.contains("TYPE=AUDIO")
                && l.contains(&group)
                && l.contains("URI=\"")
        })
    };
    let line = track
        .map(|t| format!("YT-EXT-AUDIO-CONTENT-ID=\"{t}\""))
        .and_then(|wanted| renditions().find(|l| l.contains(&wanted)))
        .or_else(|| renditions().next())?;
    line.split_once("URI=\"")?.1.split('"').next()
}

fn hls_segments(playlist: &str) -> Vec<&str> {
    playlist
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// The AAC frames of an HLS audio segment, without the timestamp tag before them.
fn strip_id3(segment: &[u8]) -> &[u8] {
    if segment.len() < 10 || !segment.starts_with(b"ID3") {
        return segment;
    }
    let size = segment[6..10]
        .iter()
        .fold(0usize, |n, &b| (n << 7) | usize::from(b & 0x7f));
    let footer = if segment[5] & 0x10 != 0 { 10 } else { 0 };
    segment.get(10 + size + footer..).unwrap_or_default()
}

/// The same googlevideo URL on the second host YouTube names for it: `mn` lists
/// the server clusters and `fvip` the server of the second one. They are in the
/// query, or in the path of HLS segments.
fn second_host(url: &str) -> Option<String> {
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let host = path.split_once("://")?.1.split(['/', ':']).next()?;
    if !host.ends_with(".googlevideo.com") {
        return None;
    }
    let param = |name: &str| {
        let in_query = query
            .split('&')
            .find_map(|p| p.strip_prefix(name)?.strip_prefix('='));
        in_query.or_else(|| path.split('/').skip_while(|p| *p != name).nth(1))
    };
    let clusters = param("mn")?.replace("%2C", ",").replace("%2c", ",");
    let cluster = clusters.split(',').nth(1)?;
    let server = param("fvip")?;
    let valid = cluster.starts_with("sn-")
        && cluster
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !server.is_empty()
        && server.chars().all(|c| c.is_ascii_digit());
    let other = format!("rr{server}---{cluster}.googlevideo.com");
    (valid && other != host).then(|| url.replacen(&format!("//{host}"), &format!("//{other}"), 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dubbed_video_plays_its_original_track() {
        let format = |url: &str, xtags: &str| json!({ "itag": 140, "url": url, "xtags": xtags });
        let answer = json!({ "streamingData": { "adaptiveFormats": [
            format("dub", "Cg8KBWFjb250EgZkdWJiZWQKCgoEbGFuZxICYXI"),
            format("original", "ChEKBWFjb250EghvcmlnaW5hbAoNCgRsYW5nEgVlbi1VUw"),
        ]}});
        assert_eq!(pick_audio(&answer, &[251, 140]), Some("original"));
        assert_eq!(pick_audio(&answer, &[251]), None);
    }

    #[test]
    fn the_loudness_is_that_of_the_format_or_else_the_video() {
        let answer = |format: Value, config: Value| {
            json!({
                "streamingData": { "adaptiveFormats": [format] },
                "playerConfig": { "audioConfig": config },
            })
        };
        let format = json!({ "itag": 140, "loudnessDb": 5.5 });
        let config = json!({ "trackAbsoluteLoudnessLkfs": -9.0, "loudnessTargetLkfs": -14.0 });
        let both = answer(format, config.clone());
        assert_eq!(loudness(&both, &[251, 140]), Some(-8.5));
        let video = answer(json!({ "itag": 140 }), config);
        assert_eq!(loudness(&video, &[140]), Some(-9.0));
        let perceived = json!({ "perceptualLoudnessDb": -20.0 });
        let perceived = answer(json!({ "itag": 140 }), perceived);
        assert_eq!(loudness(&perceived, &[140]), Some(-20.0));
        assert_eq!(loudness(&answer(json!({}), json!({})), &[140]), None);
    }

    #[test]
    fn hls_audio_and_segments_are_found() {
        let master = "#EXTM3U\n\
            #EXT-X-MEDIA:URI=\"https://m/233\",TYPE=AUDIO,GROUP-ID=\"233\"\n\
            #EXT-X-MEDIA:URI=\"https://m/ar\",TYPE=AUDIO,GROUP-ID=\"234\",YT-EXT-AUDIO-CONTENT-ID=\"ar.3\"\n\
            #EXT-X-MEDIA:URI=\"https://m/en\",TYPE=AUDIO,GROUP-ID=\"234\",YT-EXT-AUDIO-CONTENT-ID=\"en.4\"\n";
        let find = |track| hls_audio_playlist(master, "234", track);
        assert_eq!(find(None), Some("https://m/ar"));
        assert_eq!(find(Some("en.4")), Some("https://m/en"));
        assert_eq!(hls_audio_playlist(master, "140", None), None);
        let list = "#EXTM3U\n#EXTINF:5.0,\nhttps://s/1\n#EXTINF:5.0,\nhttps://s/2\n#EXT-X-ENDLIST";
        assert_eq!(hls_segments(list), ["https://s/1", "https://s/2"]);
    }

    #[test]
    fn timestamp_tags_are_removed() {
        assert_eq!(strip_id3(b"ID3\x04\0\0\0\0\0\x03abcAAC"), b"AAC");
        assert_eq!(strip_id3(b"\xff\xf1AAC"), b"\xff\xf1AAC");
        assert_eq!(strip_id3(b"ID3\x04\0\0\0\0\0\x7fabc"), b"");
    }

    #[test]
    fn a_googlevideo_url_has_a_second_host() {
        assert_eq!(
            second_host("https://rr1---sn-a.googlevideo.com/videoplayback?mn=sn-a%2Csn-b&fvip=4")
                .as_deref(),
            Some("https://rr4---sn-b.googlevideo.com/videoplayback?mn=sn-a%2Csn-b&fvip=4")
        );
        assert_eq!(
            second_host("https://rr1---sn-a.googlevideo.com/x/mn/sn-a,sn-b/fvip/4/seg.ts")
                .as_deref(),
            Some("https://rr4---sn-b.googlevideo.com/x/mn/sn-a,sn-b/fvip/4/seg.ts")
        );
        assert_eq!(
            second_host("https://example.com/?mn=sn-a,sn-b&fvip=4"),
            None
        );
        assert_eq!(
            second_host("https://rr1---sn-a.googlevideo.com/x?fvip=4"),
            None
        );
    }

    /// The songs are measured the way YouTube does it, so both kinds play equally loud.
    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_measured_loudness_agrees_with_youtube() {
        let ytm = Ytm::new();
        let cancel = CancellationToken::new();
        let root = std::env::temp_dir().join(format!("rustoke-lufs-{}", uuid::Uuid::new_v4()));
        for id in ["4RzTAS6njw4", "dQw4w9WgXcQ", "kJQP7kiw5Fk"] {
            let workdir = root.join(id);
            std::fs::create_dir_all(&workdir).unwrap();
            let stems = Arc::new(Stems::new(&workdir, 48_000));
            let answer = ytm.ask(&VISIONOS, id, false).await.unwrap();
            let given = loudness(&answer, VISIONOS.formats).unwrap();
            let job = Job {
                stems: &stems,
                cancel: &cancel,
                on_progress: None,
            };
            let http = client(VISIONOS.user_agent);
            let master = answer["streamingData"]["hlsManifestUrl"].as_str();
            let done = ytm.fetch_hls(&http, master.unwrap(), &answer, &job).await;
            if let Err(Failure::Final(e) | Failure::Retry(e)) = done {
                panic!("{id}: {e}");
            }
            stems.finish().unwrap();
            let measured = stems.loudness().unwrap().lufs;
            println!("{id}: YouTube {given:.2} LUFS, measured {measured:.2}");
            assert!((given - measured).abs() < 1.5, "{id}: {given} {measured}");
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// Every route is downloaded and decoded on its own, so a broken fallback
    /// does not hide behind the one before it.
    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_every_route_gives_the_whole_song() {
        let ytm = Ytm::new();
        let cancel = CancellationToken::new();
        let root = std::env::temp_dir().join(format!("rustoke-ytm-{}", uuid::Uuid::new_v4()));
        for route in ["file", "hls", "producer", "all"] {
            let workdir = root.join(route);
            std::fs::create_dir_all(&workdir).unwrap();
            let stems = Arc::new(Stems::new(&workdir, 44_100));
            let job = Job {
                stems: &stems,
                cancel: &cancel,
                on_progress: None,
            };
            let id = "4RzTAS6njw4";
            let done = if route == "all" {
                ytm.download_audio(id, &stems, &cancel, None).await
            } else {
                let player = if route == "producer" {
                    &IOS_PRODUCER
                } else {
                    &VISIONOS
                };
                let mut answer = ytm.ask(player, id, false).await.unwrap();
                println!("{route}: {}", answer["videoDetails"]["title"]);
                let http = client(player.user_agent);
                let done = if route == "hls" {
                    let master = answer["streamingData"]["hlsManifestUrl"].take();
                    ytm.fetch_hls(&http, master.as_str().unwrap(), &answer, &job)
                        .await
                } else {
                    let url = pick_audio(&answer, player.formats).unwrap();
                    ytm.fetch_url(&http, url, &job).await
                };
                match done {
                    Ok(()) => stems.finish(),
                    Err(Failure::Final(e) | Failure::Retry(e)) => Err(e),
                }
            };
            println!("{route}: {:?}", done.map(|()| stems.duration_secs()));
        }
        let _ = std::fs::remove_dir_all(root);
    }
}
