use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::config::{Config, SherpaModel};

#[derive(Debug, Clone)]
pub enum CmdError {
    Cancelled,
    Timeout,
    NotFound(String),
    Spawn(String),
    Failed(String),
    /// User-facing message that should be shown verbatim (no program prefix).
    Message(String),
}

impl CmdError {
    pub fn message(&self, program_label: &str) -> String {
        match self {
            CmdError::Cancelled => "ยกเลิกแล้ว".to_string(),
            CmdError::Timeout => format!("{program_label} ใช้เวลานานเกินไป"),
            CmdError::NotFound(p) => format!("ไม่พบโปรแกรม {p} กรุณาติดตั้งและเพิ่มใน PATH"),
            CmdError::Spawn(e) => format!("เริ่ม {program_label} ไม่สำเร็จ: {e}"),
            CmdError::Failed(detail) if detail.is_empty() => {
                format!("{program_label} ทำงานไม่สำเร็จ")
            }
            CmdError::Failed(detail) => format!("{program_label} ทำงานไม่สำเร็จ: {detail}"),
            CmdError::Message(msg) => msg.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Deps {
    pub checked: bool,
    pub ffmpeg: bool,
    pub demucs: bool,
    pub sherpa: bool,
    pub cloudflared: bool,
    pub ffmpeg_version: Option<String>,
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

pub(crate) async fn run_command(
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
                        // Print the full tail of stderr to the terminal so failures
                        // (e.g. Demucs/Python tracebacks) can be diagnosed there.
                        let stderr_text = strip_ansi(&String::from_utf8_lossy(&out.stderr));
                        let stdout_text = strip_ansi(&String::from_utf8_lossy(&out.stdout));
                        let full = if stderr_text.trim().is_empty() {
                            stdout_text
                        } else {
                            stderr_text
                        };
                        let lines: Vec<&str> = full
                            .split(['\n', '\r'])
                            .map(str::trim)
                            .filter(|l| !l.is_empty())
                            .collect();
                        if !lines.is_empty() {
                            let start = lines.len().saturating_sub(60);
                            eprintln!(
                                "[cmd] {program} ล้มเหลว ({}) — เอาต์พุตท้ายสุด:\n{}",
                                out.status,
                                lines[start..].join("\n")
                            );
                        }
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
        Err(CmdError::Cancelled) => return Err(CmdError::Cancelled),
        Err(CmdError::Failed(detail)) if detail.to_lowercase().contains("diffq") => {
            return Err(CmdError::Message(format!(
                "โมเดล Demucs “{}” ต้องใช้แพ็กเกจ diffq แต่ยังไม่ได้ติดตั้ง — ลองเลือกโมเดล htdemucs หรือติดตั้ง diffq ใน venv ของ Demucs",
                cfg.demucs_model
            )));
        }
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

/// Run Sherpa-ONNX two-stem separation (Spleeter 2-stems or UVR MDX-Net) and place
/// `vocals.wav` and `instrumental.wav` at the root of `workdir`.
pub async fn separate_vocals_sherpa(
    model: SherpaModel,
    sherpa_program: &str,
    input_wav: &Path,
    workdir: &Path,
    cancel: &CancellationToken,
) -> Result<(PathBuf, PathBuf), CmdError> {
    let vocals_dst = workdir.join("vocals.wav");
    let instrumental_dst = workdir.join("instrumental.wav");
    let _ = std::fs::remove_file(&vocals_dst);
    let _ = std::fs::remove_file(&instrumental_dst);

    let mut args: Vec<String> = Vec::new();
    match model {
        SherpaModel::Spleeter2Stems => {
            args.push(format!(
                "--spleeter-vocals={}",
                crate::installer::spleeter_vocals_path().to_string_lossy()
            ));
            args.push(format!(
                "--spleeter-accompaniment={}",
                crate::installer::spleeter_accompaniment_path().to_string_lossy()
            ));
        }
        SherpaModel::UvrMdxnet9482 => {
            args.push(format!(
                "--uvr-model={}",
                crate::installer::uvr_model_path().to_string_lossy()
            ));
        }
    }
    args.push("--num-threads=1".into());
    args.push(format!("--input-wav={}", input_wav.to_string_lossy()));
    args.push(format!(
        "--output-vocals-wav={}",
        vocals_dst.to_string_lossy()
    ));
    args.push(format!(
        "--output-accompaniment-wav={}",
        instrumental_dst.to_string_lossy()
    ));

    run_command(
        sherpa_program,
        &args,
        Duration::from_secs(3600),
        cancel,
    )
    .await?;

    if !vocals_dst.is_file() {
        return Err(CmdError::Failed(
            "ไม่พบไฟล์ vocals.wav จาก Sherpa-ONNX".to_string(),
        ));
    }
    if !instrumental_dst.is_file() {
        return Err(CmdError::Failed(
            "ไม่พบไฟล์ instrumental.wav จาก Sherpa-ONNX".to_string(),
        ));
    }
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
    let ff_args = ["-version".to_string()];
    let dem_args = ["--help".to_string()];
    let cf_args = ["--version".to_string()];
    let ff = run_command(&cfg.ffmpeg, &ff_args, Duration::from_secs(8), &never);
    let dem = run_command(demucs_program, &dem_args, Duration::from_secs(45), &never);
    let cf = run_command(cloudflared_program, &cf_args, Duration::from_secs(8), &never);
    let (ff, dem, cf) = tokio::join!(ff, dem, cf);

    let mut deps = Deps {
        checked: true,
        sherpa: crate::installer::sherpa_available(),
        ..Deps::default()
    };
    if let Ok(out) = ff {
        deps.ffmpeg = true;
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        deps.ffmpeg_version = combined
            .lines()
            .find(|l| !l.trim().is_empty())
            .map(|s| s.trim().to_string());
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
}
