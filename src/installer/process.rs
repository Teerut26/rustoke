//! Building blocks for installers: downloads, archives, files and child processes.

use std::collections::VecDeque;
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Output, Stdio};
use std::time::Duration;

use tokio::fs;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::{InstallError, Tool, set_detail, set_progress};
use crate::state::Shared;
use crate::util::strip_ansi;

/// Output lines kept to explain a failed command.
const RECENT_LINES: usize = 6;

/// `map_err` adapter: "<what>: <error>".
pub(super) fn failed<E: Display>(what: impl Display) -> impl FnOnce(E) -> InstallError {
    move |e| InstallError::Failed(format!("{what}: {e}"))
}

pub(super) async fn or_cancelled<T>(
    cancel: &CancellationToken,
    fut: impl Future<Output = T>,
) -> Result<T, InstallError> {
    tokio::select! {
        _ = cancel.cancelled() => Err(InstallError::Cancelled),
        res = fut => Ok(res),
    }
}

/// A fresh folder under the app data dir, deleted when dropped.
pub(super) struct TempDir(PathBuf);

impl TempDir {
    pub(super) async fn create(prefix: &str) -> Result<Self, InstallError> {
        let dir = super::app_data_dir()
            .join("tmp")
            .join(format!("{prefix}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir)
            .await
            .map_err(failed("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ"))?;
        Ok(Self(dir))
    }

    pub(super) fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn format_mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

/// Something to download, and the span of the progress bar it covers.
pub(super) struct Download<'a> {
    pub(super) tool: Tool,
    /// Name shown in progress and error messages.
    pub(super) label: &'a str,
    pub(super) url: &'a str,
    pub(super) progress: std::ops::Range<u8>,
}

impl Download<'_> {
    pub(super) async fn save_to(
        &self,
        shared: &Shared,
        dest: &Path,
        cancel: &CancellationToken,
    ) -> Result<(), InstallError> {
        let Self { label, tool, .. } = *self;
        set_progress(
            shared,
            tool,
            &format!("กำลังดาวน์โหลด {label}..."),
            self.progress.start,
        );
        let download_failed = format!("ดาวน์โหลด {label} ไม่สำเร็จ");
        let write_failed = format!("บันทึกไฟล์ {label} ไม่สำเร็จ");
        let mut resp = or_cancelled(cancel, shared.http.get(self.url).send())
            .await?
            .and_then(reqwest::Response::error_for_status)
            .map_err(failed(&download_failed))?;
        let total = resp.content_length().unwrap_or(0);
        let mut file = fs::File::create(dest)
            .await
            .map_err(failed(&write_failed))?;
        let span = self.progress.len() as f64;
        let mut downloaded = 0u64;
        let mut last_pct = self.progress.start;
        while let Some(chunk) = or_cancelled(cancel, resp.chunk())
            .await?
            .map_err(failed(&download_failed))?
        {
            file.write_all(&chunk)
                .await
                .map_err(failed(&write_failed))?;
            downloaded += chunk.len() as u64;
            if total == 0 {
                continue;
            }
            let fraction = (downloaded as f64 / total as f64).min(1.0);
            let pct = self.progress.start + (span * fraction).round() as u8;
            if pct != last_pct {
                last_pct = pct;
                let message = format!(
                    "กำลังดาวน์โหลด {label}... {} / {}",
                    format_mb(downloaded),
                    format_mb(total)
                );
                set_progress(shared, tool, &message, pct);
            }
        }
        file.flush().await.map_err(failed(&write_failed))?;
        if total > 0 && downloaded != total {
            return Err(InstallError::Failed(format!(
                "ดาวน์โหลด {label} ไม่ครบ ({downloaded}/{total} bytes)"
            )));
        }
        Ok(())
    }
}

/// Extract a `.tgz` / `.tar.bz2` / `.tar.xz` / `.zip` archive with the system `tar`
/// (`.zip` needs the bsdtar that ships with Windows).
pub(super) async fn extract_archive(
    archive: &Path,
    dest: &Path,
    label: &str,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    fs::create_dir_all(dest)
        .await
        .map_err(failed("สร้างโฟลเดอร์แตกไฟล์ไม่สำเร็จ"))?;
    let flags = match archive.extension().and_then(|ext| ext.to_str()) {
        Some("tgz") => "-xzf",
        Some("xz") => "-xJf",
        Some("zip") => "-xf",
        _ => "-xjf",
    };
    let mut cmd = Command::new("tar");
    cmd.arg(flags).arg(archive).arg("-C").arg(dest);
    run_captured(cmd, Duration::from_secs(180), cancel)
        .await
        .map_err(|e| match e {
            InstallError::Failed(detail) => {
                failed(format!("แตกไฟล์ {label} ไม่สำเร็จ"))(detail)
            }
            cancelled => cancelled,
        })
}

fn set_executable(path: &Path) -> Result<(), InstallError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(path)
            .map_err(|e| {
                failed("อ่านสิทธิ์ไฟล์ไม่สำเร็จ")(e)
            })?
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms)
            .map_err(|e| InstallError::Failed(format!("ตั้งสิทธิ์ไฟล์ไม่สำเร็จ: {e}")))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// Install an executable by staging a copy next to `target`, then swapping it in.
pub(super) async fn place_binary(src: &Path, target: &Path) -> Result<(), InstallError> {
    let place_failed = "วางไฟล์โปรแกรมไม่สำเร็จ";
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)
            .await
            .map_err(failed("สร้างโฟลเดอร์สำหรับติดตั้งไม่สำเร็จ"))?;
    }
    let staged = target.with_file_name(format!(".download-{}", uuid::Uuid::new_v4()));
    fs::copy(src, &staged).await.map_err(failed(place_failed))?;
    set_executable(&staged)?;
    if target.exists() {
        let _ = fs::remove_file(target).await;
    }
    fs::rename(&staged, target)
        .await
        .map_err(failed(place_failed))
}

fn clean_line(raw: &str) -> String {
    let line = strip_ansi(raw).replace(['\r', '\n'], "");
    line.trim().chars().take(240).collect()
}

/// Why a command failed: its last output lines, or the exit status.
fn failure_detail(status: ExitStatus, lines: impl IntoIterator<Item = String>) -> InstallError {
    let detail = lines.into_iter().collect::<Vec<_>>().join(" | ");
    InstallError::Failed(if detail.is_empty() {
        format!("ออกด้วยสถานะ {:?}", status.code())
    } else {
        detail.chars().take(420).collect()
    })
}

fn tail_lines(out: &Output) -> Vec<String> {
    let bytes = if out.stderr.is_empty() {
        &out.stdout
    } else {
        &out.stderr
    };
    let lines: Vec<String> = String::from_utf8_lossy(bytes)
        .lines()
        .map(clean_line)
        .filter(|l| !l.is_empty())
        .collect();
    lines[lines.len().saturating_sub(4)..].to_vec()
}

/// Run a command quietly; on failure the error holds the end of its output.
pub(super) async fn run_captured(
    mut cmd: Command,
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let out = or_cancelled(cancel, tokio::time::timeout(timeout, cmd.output()))
        .await?
        .map_err(|_| InstallError::Failed("ใช้เวลานานเกินไป".to_string()))?
        .map_err(failed("เริ่มคำสั่งไม่สำเร็จ"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(failure_detail(out.status, tail_lines(&out)))
    }
}

/// Check that an installed program runs.
pub(super) async fn run_check(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    run_captured(cmd, timeout, cancel).await
}

fn spawn_reader(
    reader: Option<impl AsyncRead + Unpin + Send + 'static>,
    tx: mpsc::UnboundedSender<String>,
) {
    let Some(reader) = reader else { return };
    tokio::spawn(async move {
        let mut lines = BufReader::new(reader).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
}

/// Run a long command, showing each output line as installer detail.
pub(super) async fn run_streaming(
    shared: &Shared,
    program: &str,
    args: &[&str],
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<(), InstallError> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                InstallError::Failed(format!("ไม่พบคำสั่ง {program}"))
            } else {
                failed(format!("เริ่ม {program} ไม่สำเร็จ"))(e)
            }
        })?;
    let (tx, mut rx) = mpsc::unbounded_channel();
    spawn_reader(child.stdout.take(), tx.clone());
    spawn_reader(child.stderr.take(), tx);

    let mut recent: VecDeque<String> = VecDeque::new();
    let mut show_line = |line: String| {
        let line = clean_line(&line);
        if !line.is_empty() {
            set_detail(shared, &line);
            recent.push_back(line);
            if recent.len() > RECENT_LINES {
                recent.pop_front();
            }
        }
    };
    let finished = {
        let wait = tokio::time::timeout(timeout, child.wait());
        tokio::pin!(wait);
        loop {
            tokio::select! {
                _ = cancel.cancelled() => break Err(InstallError::Cancelled),
                Some(line) = rx.recv() => show_line(line),
                res = &mut wait => break match res {
                    Ok(Ok(status)) => Ok(status),
                    Ok(Err(e)) => Err(failed("รอคำสั่งไม่สำเร็จ")(e)),
                    Err(_) => Err(InstallError::Failed("ใช้เวลานานเกินไป".to_string())),
                },
            }
        }
    };
    let status = match finished {
        Ok(status) => status,
        Err(e) => {
            let _ = child.kill().await;
            return Err(e);
        }
    };
    if status.success() {
        return Ok(());
    }
    // The reason is usually in the last lines, which may still be in flight.
    let _ = tokio::time::timeout(Duration::from_secs(2), async {
        while let Some(line) = rx.recv().await {
            show_line(line);
        }
    })
    .await;
    Err(failure_detail(status, recent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_line_strips_ansi_and_control() {
        assert_eq!(
            clean_line("\u{1b}[31mDownloading\u{1b}[0m torch\r"),
            "Downloading torch"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn failed_commands_report_their_output() {
        let cancel = CancellationToken::new();
        let run = async |script: &str| {
            let mut cmd = Command::new("sh");
            cmd.args(["-c", script]);
            run_captured(cmd, Duration::from_secs(10), &cancel).await
        };
        assert!(run("true").await.is_ok());
        let Err(InstallError::Failed(detail)) = run("echo one >&2; echo two >&2; exit 3").await
        else {
            panic!("should fail");
        };
        assert_eq!(detail, "one | two");
        cancel.cancel();
        assert!(matches!(run("sleep 5").await, Err(InstallError::Cancelled)));
    }
}
