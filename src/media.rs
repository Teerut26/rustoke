use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::config::SherpaModel;
use crate::installer;
use crate::util::{find_file, strip_ansi};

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

/// Which external programs are usable (also sent to the web remote).
#[derive(Clone, Debug, Default, Serialize)]
pub struct Deps {
    pub checked: bool,
    pub ffmpeg: bool,
    pub demucs: bool,
    pub sherpa: bool,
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

/// Move a file, copying when it cannot simply be renamed.
fn move_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::rename(src, dst).or_else(|_| std::fs::copy(src, dst).map(|_| ()))
}

const SEPARATION_TIMEOUT: Duration = Duration::from_secs(3600);

/// Run Demucs two-stem separation (vocals / no_vocals) and place
/// `vocals.wav` and `instrumental.wav` at the root of `workdir`.
pub async fn separate_vocals(
    demucs_program: &str,
    model: &str,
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
        model.to_string(),
        "-o".into(),
        sep_root.to_string_lossy().to_string(),
        input_wav.to_string_lossy().to_string(),
    ];
    match run_command(demucs_program, &args, SEPARATION_TIMEOUT, cancel).await {
        Ok(_) => {}
        Err(CmdError::Failed(detail)) if detail.to_lowercase().contains("diffq") => {
            return Err(CmdError::Message(format!(
                "โมเดล Demucs “{}” ต้องใช้แพ็กเกจ diffq แต่ยังไม่ได้ติดตั้ง — ลองเลือกโมเดล htdemucs หรือติดตั้ง diffq ใน venv ของ Demucs",
                model
            )));
        }
        Err(other) => return Err(other),
    }

    let vocals_src = find_file(&sep_root, "vocals.wav")
        .ok_or_else(|| CmdError::Failed("ไม่พบไฟล์ vocals.wav จาก Demucs".to_string()))?;
    let instrumental_src = find_file(&sep_root, "no_vocals.wav")
        .ok_or_else(|| CmdError::Failed("ไม่พบไฟล์ no_vocals.wav จาก Demucs".to_string()))?;

    let vocals_dst = workdir.join("vocals.wav");
    let instrumental_dst = workdir.join("instrumental.wav");
    move_file(&vocals_src, &vocals_dst)
        .map_err(|e| CmdError::Failed(format!("ย้ายไฟล์เสียงร้องไม่สำเร็จ: {e}")))?;
    move_file(&instrumental_src, &instrumental_dst)
        .map_err(|e| CmdError::Failed(format!("ย้ายไฟล์เสียงดนตรีไม่สำเร็จ: {e}")))?;

    // Clean up intermediates: separated tree and original input.
    let _ = std::fs::remove_dir_all(&sep_root);
    let _ = std::fs::remove_file(input_wav);
    Ok((instrumental_dst, vocals_dst))
}

/// Threads for one Sherpa-ONNX separation when `parallel` songs may be separated
/// at once. A third thread makes the models slower, not faster, and half of the
/// cores stay free for playback.
pub fn sherpa_threads(parallel: usize) -> usize {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    threads_for(cores, parallel)
}

fn threads_for(cores: usize, parallel: usize) -> usize {
    (cores / 2 / parallel.max(1)).clamp(1, 2)
}

/// Run Sherpa-ONNX two-stem separation (Spleeter 2-stems or UVR MDX-Net) and place
/// `vocals.wav` and `instrumental.wav` at the root of `workdir`.
pub async fn separate_vocals_sherpa(
    model: SherpaModel,
    sherpa_program: &str,
    input_wav: &Path,
    workdir: &Path,
    threads: usize,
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
                installer::spleeter_vocals_path().to_string_lossy()
            ));
            args.push(format!(
                "--spleeter-accompaniment={}",
                installer::spleeter_accompaniment_path().to_string_lossy()
            ));
        }
        SherpaModel::UvrMdxnet9482 => {
            args.push(format!(
                "--uvr-model={}",
                installer::uvr_model_path().to_string_lossy()
            ));
        }
    }
    args.push(format!("--num-threads={threads}"));
    args.push(format!("--input-wav={}", input_wav.to_string_lossy()));
    args.push(format!(
        "--output-vocals-wav={}",
        vocals_dst.to_string_lossy()
    ));
    args.push(format!(
        "--output-accompaniment-wav={}",
        instrumental_dst.to_string_lossy()
    ));

    run_command(sherpa_program, &args, SEPARATION_TIMEOUT, cancel).await?;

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
    ffmpeg_program: &str,
    demucs_program: &str,
    cloudflared_program: &str,
) -> Deps {
    let never = CancellationToken::new();
    let responds = async |program: &str, arg: &str, timeout_secs: u64| {
        let timeout = Duration::from_secs(timeout_secs);
        run_command(program, &[arg.to_string()], timeout, &never)
            .await
            .is_ok()
    };
    let (ffmpeg, demucs, cloudflared) = tokio::join!(
        responds(ffmpeg_program, "-version", 8),
        responds(demucs_program, "--help", 45),
        responds(cloudflared_program, "--version", 8),
    );
    Deps {
        checked: true,
        ffmpeg,
        demucs,
        sherpa: installer::sherpa_available(),
        cloudflared,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separation_threads_leave_cores_for_playback() {
        assert_eq!(threads_for(8, 1), 2);
        assert_eq!(threads_for(8, 2), 2);
        assert_eq!(threads_for(8, 4), 1);
        assert_eq!(threads_for(2, 2), 1);
        assert_eq!(threads_for(1, 0), 1);
    }
}
