use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::config::Config;
use crate::model::SearchResult;

#[derive(Debug, Clone)]
pub enum CmdError {
    Cancelled,
    Timeout,
    NotFound(String),
    Spawn(String),
    Failed(String),
}

impl CmdError {
    pub fn message(&self, program_label: &str) -> String {
        match self {
            CmdError::Cancelled => "ยกเลิกแล้ว".to_string(),
            CmdError::Timeout => format!("{program_label} ใช้เวลานานเกินไป"),
            CmdError::NotFound(p) => format!("ไม่พบโปรแกรม {p} กรุณาติดตั้งและเพิ่มใน PATH"),
            CmdError::Spawn(e) => format!("เริ่ม {program_label} ไม่สำเร็จ: {e}"),
            CmdError::Failed(detail) if detail.is_empty() => format!("{program_label} ทำงานไม่สำเร็จ"),
            CmdError::Failed(detail) => format!("{program_label} ทำงานไม่สำเร็จ: {detail}"),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Deps {
    pub checked: bool,
    pub yt_dlp: bool,
    pub demucs: bool,
    pub cloudflared: bool,
    pub yt_dlp_version: Option<String>,
    pub demucs_version: Option<String>,
    pub cloudflared_version: Option<String>,
}

/// Returns true for youtube.com / youtu.be / music.youtube.com style links.
pub fn is_youtube_url(s: &str) -> bool {
    let t = s.trim();
    if !(t.starts_with("http://") || t.starts_with("https://")) {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    let without_scheme = lower.split_once("://").map(|(_, r)| r).unwrap_or("");
    let host = without_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .trim();
    let host = host.split('@').last().unwrap_or(host);
    // strip optional port
    let host = host.split(':').next().unwrap_or(host);
    host == "youtu.be"
        || host == "youtube.com"
        || host.ends_with(".youtube.com")
        || host.ends_with(".youtube-nocookie.com")
        || host == "youtube-nocookie.com"
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if ('@'..='~').contains(&nc) {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// True when yt-dlp's error looks like YouTube is asking for a signed-in session
/// (bot gate, age/private/members-only gate, etc.).
pub fn is_youtube_login_error(text: &str) -> bool {
    let t = text.to_lowercase();
    const NEEDLES: &[&str] = &[
        "sign in to confirm",
        "not a bot",
        "login required",
        "login details are needed",
        "log in to",
        "sign in to",
        "requires login",
        "use --cookies",
        "--cookies-from-browser",
        "account cookies",
        "cookies for the authentication",
        "confirm your age",
        "age-restricted",
        "age restricted",
        "this video is private",
        "private video",
        "members-only",
        "members only",
        "join this channel",
    ];
    NEEDLES.iter().any(|needle| t.contains(needle))
}

/// Append `--cookies <file>` when a YouTube login is active.
fn push_cookie_args(args: &mut Vec<String>, cookies: Option<&Path>) {
    if let Some(path) = cookies {
        args.push("--cookies".to_string());
        args.push(path.to_string_lossy().to_string());
    }
}

fn tail_text(bytes: &[u8], max_lines: usize, max_chars: usize) -> String {
    let text = String::from_utf8_lossy(bytes);
    let text = strip_ansi(&text);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let start = lines.len().saturating_sub(max_lines);
    let joined = lines[start..].join(" | ");
    joined.chars().take(max_chars).collect()
}

async fn run_command(
    program: &str,
    args: &[String],
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<std::process::Output, CmdError> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let fut = cmd.output();
    tokio::select! {
        _ = cancel.cancelled() => Err(CmdError::Cancelled),
        res = tokio::time::timeout(timeout, fut) => {
            match res {
                Err(_) => Err(CmdError::Timeout),
                Ok(Err(e)) => {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        Err(CmdError::NotFound(program.to_string()))
                    } else {
                        Err(CmdError::Spawn(e.to_string()))
                    }
                }
                Ok(Ok(out)) => {
                    if out.status.success() {
                        Ok(out)
                    } else {
                        let mut detail = tail_text(&out.stderr, 4, 420);
                        if detail.is_empty() {
                            detail = tail_text(&out.stdout, 4, 420);
                        }
                        Err(CmdError::Failed(detail))
                    }
                }
            }
        }
    }
}

/// Search YouTube with yt-dlp (`ytsearchN:`), returning compact metadata.
pub async fn search_youtube(
    cfg: &Config,
    query: &str,
    cookies: Option<&Path>,
) -> Result<Vec<SearchResult>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("กรุณาพิมพ์ชื่อเพลงที่ต้องการค้นหา".to_string());
    }
    let n = cfg.search_limit.max(1);
    let expr = format!("ytsearch{n}:{query}");
    let mut args: Vec<String> = vec![
        "--dump-single-json".into(),
        "--flat-playlist".into(),
        "--skip-download".into(),
        "--no-warnings".into(),
        "--playlist-end".into(),
        n.to_string(),
    ];
    push_cookie_args(&mut args, cookies);
    args.push("--".into());
    args.push(expr);
    let cancel = CancellationToken::new();
    let out = run_command(&cfg.yt_dlp, &args, Duration::from_secs(30), &cancel)
        .await
        .map_err(|e| e.message("yt-dlp (ค้นหา YouTube)"))?;
    let value: Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("อ่านผลลัพธ์ค้นหาจาก YouTube ไม่ได้: {e}"))?;
    let mut results = Vec::new();
    let entries = value
        .get("entries")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    for entry in entries.into_iter().take(n) {
        let Some(id) = entry.get("id").and_then(|v| v.as_str()) else { continue };
        let title = entry
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("ไม่ทราบชื่อเพลง")
            .trim()
            .to_string();
        if id.is_empty() || title.is_empty() {
            continue;
        }
        let artist = entry
            .get("channel")
            .and_then(|v| v.as_str())
            .or_else(|| entry.get("uploader").and_then(|v| v.as_str()))
            .or_else(|| entry.get("artist").and_then(|v| v.as_str()))
            .unwrap_or("YouTube")
            .trim()
            .to_string();
        let duration_secs = entry.get("duration").and_then(|v| v.as_f64());
        results.push(SearchResult {
            video_id: id.to_string(),
            title,
            artist,
            duration_secs,
        });
    }
    if results.is_empty() {
        return Err("ไม่พบผลการค้นหา ลองค้นหาด้วยคำอื่น".to_string());
    }
    Ok(results)
}

/// Resolve a pasted YouTube URL into metadata using yt-dlp.
pub async fn resolve_url(
    cfg: &Config,
    url: &str,
    cookies: Option<&Path>,
) -> Result<SearchResult, String> {
    let url = url.trim();
    if !is_youtube_url(url) {
        return Err("รองรับเฉพาะลิงก์ YouTube (youtube.com / youtu.be) เท่านั้น".to_string());
    }
    let mut args: Vec<String> = vec![
        "--dump-single-json".into(),
        "--no-playlist".into(),
        "--skip-download".into(),
        "--no-warnings".into(),
    ];
    push_cookie_args(&mut args, cookies);
    args.push("--".into());
    args.push(url.to_string());
    let cancel = CancellationToken::new();
    let out = run_command(&cfg.yt_dlp, &args, Duration::from_secs(45), &cancel)
        .await
        .map_err(|e| e.message("yt-dlp (อ่านข้อมูลลิงก์)"))?;
    let value: Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("อ่านข้อมูลวิดีโอไม่ได้: {e}"))?;
    let is_live = value.get("is_live").and_then(|v| v.as_bool()).unwrap_or(false)
        || matches!(
            value.get("live_status").and_then(|v| v.as_str()),
            Some("is_live") | Some("is_upcoming")
        );
    if is_live {
        return Err("ไม่รองรับลิงก์ไลฟ์สดหรือพรีเมียร์รอเริ่ม".to_string());
    }
    let id = value
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "ไม่พบรหัสวิดีโอจากลิงก์นี้".to_string())?
        .to_string();
    let title = value
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("ไม่ทราบชื่อเพลง")
        .trim()
        .to_string();
    let artist = value
        .get("artist")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("channel").and_then(|v| v.as_str()))
        .or_else(|| value.get("uploader").and_then(|v| v.as_str()))
        .unwrap_or("YouTube")
        .trim()
        .to_string();
    let duration_secs = value
        .get("duration")
        .and_then(|v| v.as_f64())
        .or_else(|| value.get("length").and_then(|v| v.as_f64()));
    if title.is_empty() {
        return Err("อ่านชื่อเพลงจากลิงก์ไม่ได้".to_string());
    }
    Ok(SearchResult {
        video_id: id,
        title,
        artist,
        duration_secs,
    })
}

/// Download best audio from YouTube and convert to WAV for Demucs.
pub async fn download_audio(
    cfg: &Config,
    url: &str,
    workdir: &Path,
    cookies: Option<&Path>,
    cancel: &CancellationToken,
) -> Result<PathBuf, CmdError> {
    let template = workdir.join("input.%(ext)s");
    let mut args: Vec<String> = vec![
        "--no-playlist".into(),
        "--no-warnings".into(),
        "--no-progress".into(),
        "-f".into(),
        "bestaudio/best".into(),
        "-x".into(),
        "--audio-format".into(),
        "wav".into(),
        "--audio-quality".into(),
        "0".into(),
        "-o".into(),
        template.to_string_lossy().to_string(),
    ];
    push_cookie_args(&mut args, cookies);
    args.push("--".into());
    args.push(url.to_string());
    match run_command(&cfg.yt_dlp, &args, Duration::from_secs(300), cancel).await {
        Ok(_) => {}
        Err(other) => return Err(other),
    }
    let wav = workdir.join("input.wav");
    if wav.is_file() {
        return Ok(wav);
    }
    // Some yt-dlp builds may leave a different extension; identify the downloaded media file.
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(workdir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_stem()
                .map(|s| s == "input")
                .unwrap_or(false)
                && p.is_file()
        })
        .collect();
    candidates.sort();
    candidates
        .into_iter()
        .next()
        .ok_or_else(|| CmdError::Failed("yt-dlp ดาวน์โหลดเสร็จแต่ไม่พบไฟล์เสียง".to_string()))
}

fn find_file_recursive(dir: &Path, target_name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            subdirs.push(path);
        } else if path.file_name().and_then(|n| n.to_str()) == Some(target_name) {
            return Some(path);
        }
    }
    for sub in subdirs {
        if let Some(found) = find_file_recursive(&sub, target_name) {
            return Some(found);
        }
    }
    None
}

/// Run Demucs two-stem separation (vocals / no_vocals) and place
/// `vocals.wav` and `instrumental.wav` at the root of `workdir`.
pub async fn separate_vocals(
    cfg: &Config,
    demucs_program: &str,
    input_wav: &Path,
    workdir: &Path,
    cancel: &CancellationToken,
) -> Result<(PathBuf, PathBuf), CmdError> {
    let sep_root = workdir.join("separated");
    let _ = std::fs::remove_dir_all(&sep_root);
    let args: Vec<String> = vec![
        "--two-stems".into(),
        "vocals".into(),
        "-n".into(),
        cfg.demucs_model.clone(),
        "-o".into(),
        sep_root.to_string_lossy().to_string(),
        input_wav.to_string_lossy().to_string(),
    ];
    match run_command(demucs_program, &args, Duration::from_secs(3600), cancel).await {
        Ok(_) => {}
        Err(other) => return Err(other),
    }

    let vocals_src = find_file_recursive(&sep_root, "vocals.wav")
        .ok_or_else(|| CmdError::Failed("ไม่พบไฟล์ vocals.wav จาก Demucs".to_string()))?;
    let instrumental_src = find_file_recursive(&sep_root, "no_vocals.wav")
        .ok_or_else(|| CmdError::Failed("ไม่พบไฟล์ no_vocals.wav จาก Demucs".to_string()))?;

    let vocals_dst = workdir.join("vocals.wav");
    let instrumental_dst = workdir.join("instrumental.wav");
    std::fs::rename(&vocals_src, &vocals_dst)
        .or_else(|_| std::fs::copy(&vocals_src, &vocals_dst).map(|_| ()))
        .map_err(|e| CmdError::Failed(format!("ย้ายไฟล์เสียงร้องไม่สำเร็จ: {e}")))?;
    std::fs::rename(&instrumental_src, &instrumental_dst)
        .or_else(|_| std::fs::copy(&instrumental_src, &instrumental_dst).map(|_| ()))
        .map_err(|e| CmdError::Failed(format!("ย้ายไฟล์เสียงดนตรีไม่สำเร็จ: {e}")))?;

    // Clean up intermediates: separated tree and original input.
    let _ = std::fs::remove_dir_all(&sep_root);
    let _ = std::fs::remove_file(input_wav);
    Ok((instrumental_dst, vocals_dst))
}

/// Read duration of a WAV file in seconds.
pub fn wav_duration_secs(path: &Path) -> Option<f64> {
    let reader = hound::WavReader::open(path).ok()?;
    let spec = reader.spec();
    if spec.sample_rate == 0 || spec.channels == 0 {
        return None;
    }
    Some(reader.len() as f64 / (spec.sample_rate as f64 * spec.channels as f64))
}

/// Check that external programs exist / respond. Never fails; returns availability flags.
pub async fn check_dependencies(
    cfg: &Config,
    demucs_program: &str,
    cloudflared_program: &str,
) -> Deps {
    let never = CancellationToken::new();
    let yt_args = ["--version".to_string()];
    let dem_args = ["--help".to_string()];
    let cf_args = ["--version".to_string()];
    let yt = run_command(&cfg.yt_dlp, &yt_args, Duration::from_secs(8), &never);
    let dem = run_command(demucs_program, &dem_args, Duration::from_secs(45), &never);
    let cf = run_command(cloudflared_program, &cf_args, Duration::from_secs(8), &never);
    let (yt, dem, cf) = tokio::join!(yt, dem, cf);

    let mut deps = Deps {
        checked: true,
        ..Deps::default()
    };
    if let Ok(out) = yt {
        deps.yt_dlp = true;
        let v = String::from_utf8_lossy(&out.stdout);
        deps.yt_dlp_version = v.lines().next().map(|s| s.trim().to_string());
    }
    if let Ok(out) = dem {
        deps.demucs = true;
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        // demucs --help doesn't print a version number reliably; show first usage line.
        let first = combined
            .lines()
            .find(|l| l.starts_with("usage:"))
            .map(|s| s.chars().take(60).collect::<String>());
        deps.demucs_version = first;
    }
    if let Ok(out) = cf {
        deps.cloudflared = true;
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        deps.cloudflared_version = combined
            .lines()
            .find(|l| !l.trim().is_empty())
            .map(|s| s.trim().to_string());
    }
    deps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_url_detection() {
        assert!(is_youtube_url("https://www.youtube.com/watch?v=abc"));
        assert!(is_youtube_url("https://youtu.be/abc"));
        assert!(is_youtube_url("https://music.youtube.com/watch?v=abc"));
        assert!(is_youtube_url("http://m.youtube.com/watch?v=abc"));
        assert!(!is_youtube_url("https://vimeo.com/123"));
        assert!(!is_youtube_url("youtube.com/watch?v=abc"));
        assert!(!is_youtube_url("hello yellow"));
        assert!(!is_youtube_url("https://notyoutube.com/watch?v=abc"));
    }

    #[test]
    fn ansi_is_stripped() {
        let s = "\u{1b}[31merror\u{1b}[0m happened";
        assert_eq!(strip_ansi(s), "error happened");
    }

    #[test]
    fn detects_youtube_login_errors() {
        assert!(is_youtube_login_error(
            "yt-dlp ทำงานไม่สำเร็จ: ERROR: [youtube] abc: Sign in to confirm you’re not a bot. Use --cookies-from-browser or --cookies for the authentication."
        ));
        assert!(is_youtube_login_error(
            "ERROR: [youtube] xyz: Sign in to confirm your age. This video may be inappropriate for some users."
        ));
        assert!(is_youtube_login_error(
            "ERROR: [youtube] xyz: Private video. Sign in if you've been granted access"
        ));
        assert!(!is_youtube_login_error(
            "yt-dlp ทำงานไม่สำเร็จ: ERROR: Unable to download webpage: network timeout"
        ));
        assert!(!is_youtube_login_error("yt-dlp ทำงานไม่สำเร็จ"));
    }

    #[test]
    fn cookie_args_are_optional() {
        let mut args = vec!["--no-warnings".to_string()];
        push_cookie_args(&mut args, None);
        assert_eq!(args.len(), 1);
        push_cookie_args(&mut args, Some(Path::new("/tmp/cookies.txt")));
        assert_eq!(
            args,
            vec!["--no-warnings", "--cookies", "/tmp/cookies.txt"]
        );
    }
}
