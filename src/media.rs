#[cfg(test)]
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::util::strip_ansi;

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
            CmdError::Failed(detail) if detail.is_empty() => {
                format!("{program_label} ทำงานไม่สำเร็จ")
            }
            CmdError::Failed(detail) => format!("{program_label} ทำงานไม่สำเร็จ: {detail}"),
        }
    }
}

/// Which external programs are usable (also sent to the web remote).
#[derive(Clone, Debug, Default, Serialize)]
pub struct Deps {
    pub checked: bool,
    pub ffmpeg: bool,
    /// The files for vocal separation are there.
    pub separation: bool,
    pub cloudflared: bool,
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
                        // (e.g. from ffmpeg) can be diagnosed there.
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

/// Read duration of a WAV file in seconds.
#[cfg(test)]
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
    ffmpeg_program: &str,
    cloudflared_program: &str,
    separation: bool,
) -> Deps {
    let never = CancellationToken::new();
    let responds = async |program: &str, arg: &str, timeout_secs: u64| {
        let timeout = Duration::from_secs(timeout_secs);
        run_command(program, &[arg.to_string()], timeout, &never)
            .await
            .is_ok()
    };
    let (ffmpeg, cloudflared) = tokio::join!(
        responds(ffmpeg_program, "-version", 8),
        responds(cloudflared_program, "--version", 8),
    );
    Deps {
        checked: true,
        ffmpeg,
        separation,
        cloudflared,
    }
}
