//! Song preparation: download → vocal separation → lyrics.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::AcquireError;
use tokio_util::sync::CancellationToken;

use super::Shared;
use super::queue::is_prep_turn;
use crate::config;
use crate::installer;
use crate::lyrics;
use crate::lyrics_sync;
use crate::media;
use crate::model::{Lyrics, PlayMode, Song, SongStatus};
use crate::youtube;

const CANCELLED_MSG: &str = "__cancelled__";

struct Prepared {
    instrumental: PathBuf,
    vocals: PathBuf,
    lyrics: Lyrics,
    lyrics_offset_ms: i64,
    duration_secs: Option<f64>,
}

pub(super) fn fmt_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let b = bytes as f64;
    if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn fmt_dur(d: Duration) -> String {
    let s = d.as_secs_f64();
    if s >= 60.0 {
        format!("{}m {:04.1}s", (s / 60.0) as u64, s % 60.0)
    } else {
        format!("{s:.1}s")
    }
}

/// Terminal log line for a song's preparation pipeline.
pub(super) fn song_log(song_id: &str, msg: impl AsRef<str>) {
    let short_id = song_id.get(..8).unwrap_or(song_id);
    eprintln!("[song] [{short_id}] {}", msg.as_ref());
}

fn check_cancelled(cancel: &CancellationToken) -> Result<(), String> {
    if cancel.is_cancelled() {
        Err(CANCELLED_MSG.to_string())
    } else {
        Ok(())
    }
}

async fn acquire<P>(
    permit: impl Future<Output = Result<P, AcquireError>>,
    cancel: &CancellationToken,
    closed_msg: &str,
) -> Result<P, String> {
    tokio::select! {
        _ = cancel.cancelled() => Err(CANCELLED_MSG.to_string()),
        permit = permit => permit.map_err(|_| closed_msg.to_string()),
    }
}

impl Shared {
    /// Change a pending song. Returns false when it is no longer in the queue.
    pub(super) fn update_song(&self, song_id: &str, change: impl FnOnce(&mut Song)) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let song = inner.pending.iter_mut().find(|s| s.id == song_id);
        song.map(change).is_some()
    }

    fn set_stage(&self, song_id: &str, status: SongStatus) {
        self.update_song(song_id, |s| {
            s.status = status;
            s.progress_pct = None;
        });
    }
}

pub(super) async fn prepare_song(shared: Arc<Shared>, song_id: String, cancel: CancellationToken) {
    let started = Instant::now();
    let mut found = None;
    shared.update_song(&song_id, |s| {
        s.prep_started = Some(started);
        s.progress_pct = None;
        found = Some(s.clone());
    });
    let Some(song) = found else {
        return;
    };
    song_log(
        &song_id,
        format!(
            "เริ่มเตรียมเพลง \"{}\" — {} (เพิ่มโดย {}) [{} · โหมด {}]",
            song.title,
            song.artist,
            song.owner_name,
            song.url,
            song.mode.short_label()
        ),
    );

    // Video mode without vocal removal streams directly from YouTube: nothing
    // to download or separate before it can play. A song whose picture was
    // refused still has its separated files.
    let result = if song.mode == PlayMode::Video || song.instrumental_path.is_some() {
        Ok(None)
    } else {
        run_pipeline(&shared, &song, &cancel).await.map(Some)
    };
    let elapsed = fmt_dur(started.elapsed());
    shared.inner.lock().unwrap().jobs.remove(&song_id);

    let cancelled = cancel.is_cancelled() || shared.shutdown.is_cancelled();
    let mut retry = None;
    let keep_files = match result {
        _ if cancelled => {
            song_log(
                &song_id,
                format!("ยกเลิกการเตรียม \"{}\" (ใช้เวลา {elapsed})", song.title),
            );
            false
        }
        Ok(None) => {
            song_log(&song_id, "โหมดวิดีโอ: ไม่ต้องดาวน์โหลด/แยกเสียง — พร้อมเล่นทันที");
            shared.update_song(&song_id, |s| {
                s.status = SongStatus::Ready;
                s.prep_started = None;
            })
        }
        Ok(Some(prepared)) => {
            song_log(
                &song_id,
                format!(
                    "✓ พร้อมเล่น \"{}\" (ใช้เวลารวม {elapsed} · เนื้อเพลง synced={} lines, plain={} · ความยาว {})",
                    song.title,
                    prepared.lyrics.synced.len(),
                    prepared.lyrics.plain.is_some(),
                    prepared
                        .duration_secs
                        .map_or_else(|| "ไม่ทราบ".to_string(), |d| format!("{d:.1}s"))
                ),
            );
            shared.update_song(&song_id, |s| {
                s.instrumental_path = Some(prepared.instrumental);
                s.vocal_path = Some(prepared.vocals);
                s.set_lyrics(Arc::new(prepared.lyrics), prepared.lyrics_offset_ms);
                s.duration_secs = prepared.duration_secs.or(s.duration_secs);
                s.progress_pct = None;
                s.status = SongStatus::Ready;
            })
        }
        Err(message) => {
            song_log(
                &song_id,
                format!(
                    "✗ เตรียมเพลงล้มเหลว \"{}\" หลัง {elapsed}: {message}",
                    song.title
                ),
            );
            if youtube::is_download_blocked_error(&message) {
                retry = shared.inner.lock().unwrap().defer(&song_id);
            }
            if retry.is_none() {
                shared.set_stage(&song_id, SongStatus::Failed(message));
            }
            false
        }
    };
    if !keep_files {
        let _ = std::fs::remove_dir_all(&song.workdir);
    }
    if let Some(token) = retry {
        shared.retry_deferred(&song_id, token);
    }
    shared.notify.notify_one();
}

async fn run_pipeline(
    shared: &Arc<Shared>,
    song: &Song,
    cancel: &CancellationToken,
) -> Result<Prepared, String> {
    std::fs::create_dir_all(&song.workdir).map_err(|e| format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}"))?;
    song_log(
        &song.id,
        format!("โฟลเดอร์ชั่วคราว: {}", song.workdir.display()),
    );

    wait_for_turn(shared, &song.id, cancel).await?;
    shared.set_stage(&song.id, SongStatus::Downloading);
    song_log(&song.id, "ขั้นที่ 1/3 ดาวน์โหลดเสียงจาก YouTube…");
    let stage_started = Instant::now();
    let wav = {
        let _permit = acquire(
            shared.download_sem.acquire(),
            cancel,
            "ระบบดาวน์โหลดหยุดทำงาน",
        )
        .await?;
        if song.mode == PlayMode::Karaoke {
            shared
                .download_song(&song.id, &song.url, &song.workdir, cancel)
                .await?
        } else {
            shared
                .youtube_download_audio(&song.id, &song.url, &song.workdir, cancel)
                .await?
        }
    };
    song_log(
        &song.id,
        format!(
            "✓ ดาวน์โหลด + แปลง WAV เสร็จ ({})",
            fmt_dur(stage_started.elapsed())
        ),
    );
    check_cancelled(cancel)?;

    let (instrumental, vocals) = separate(shared, song, &wav, cancel).await?;
    check_cancelled(cancel)?;

    let duration_secs = media::wav_duration_secs(&instrumental).or(song.duration_secs);
    let lyrics = fetch_lyrics(shared, song, duration_secs).await;
    check_cancelled(cancel)?;

    let lyrics_offset_ms = lyrics_sync::estimate_offset_ms(&vocals, &lyrics).unwrap_or(0);
    if lyrics_offset_ms != 0 {
        song_log(
            &song.id,
            format!("✓ เลื่อนเนื้อเพลงตามเสียงร้อง {lyrics_offset_ms:+} ms"),
        );
    }

    Ok(Prepared {
        instrumental,
        vocals,
        lyrics_offset_ms,
        lyrics,
        duration_secs,
    })
}

/// Hold a song until it is near the front of the queue.
async fn wait_for_turn(
    shared: &Arc<Shared>,
    song_id: &str,
    cancel: &CancellationToken,
) -> Result<(), String> {
    while !is_prep_turn(&shared.inner.lock().unwrap(), song_id) {
        tokio::select! {
            _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
    }
    // The elapsed time shown on screen starts now, not when the song was added.
    shared.update_song(song_id, |s| s.prep_started = Some(Instant::now()));
    Ok(())
}

/// Split the song into instrumental + vocals with the selected model.
async fn separate(
    shared: &Arc<Shared>,
    song: &Song,
    wav: &Path,
    cancel: &CancellationToken,
) -> Result<(PathBuf, PathBuf), String> {
    shared.set_stage(&song.id, SongStatus::WaitingSeparation);
    let _permit = acquire(shared.demucs_limit.acquire(), cancel, "ระบบแยกเสียงหยุดทำงาน").await?;
    // Read the model at separation time so a GUI change applies to queued songs
    // that have not begun separating yet (a song already separating keeps its model).
    let selected = shared.demucs_model();
    shared.set_stage(&song.id, SongStatus::Separating);
    let started = Instant::now();
    let (instrumental, vocals) = if let Some(model) = config::sherpa_model(&selected) {
        song_log(
            &song.id,
            format!(
                "ขั้นที่ 2/3 แยกเสียงร้องด้วย Sherpa-ONNX (โมเดล: {})…",
                model.label()
            ),
        );
        installer::ensure_sherpa_ready(shared, model, cancel).await?;
        let program = installer::managed_sherpa_program();
        media::separate_vocals_sherpa(
            model,
            &program.to_string_lossy(),
            wav,
            &song.workdir,
            media::sherpa_threads(shared.parallel_separations()),
            cancel,
        )
        .await
        .map_err(|e| e.message("Sherpa-ONNX"))?
    } else {
        song_log(
            &song.id,
            format!("ขั้นที่ 2/3 แยกเสียงร้องด้วย Demucs (โมเดล: {selected})…"),
        );
        if installer::model_needs_diffq(&selected) {
            installer::ensure_demucs_diffq(cancel).await?;
        }
        media::separate_vocals(
            &shared.demucs_program(),
            &selected,
            wav,
            &song.workdir,
            cancel,
        )
        .await
        .map_err(|e| e.message("Demucs"))?
    };
    song_log(
        &song.id,
        format!(
            "✓ แยกเสียงร้องเสร็จ ({}) → ดนตรี: {} · ร้อง: {}",
            fmt_dur(started.elapsed()),
            instrumental.display(),
            vocals.display()
        ),
    );
    Ok((instrumental, vocals))
}

/// Lyrics from the best provider (non-fatal). Video modes never show lyrics.
async fn fetch_lyrics(shared: &Shared, song: &Song, duration_secs: Option<f64>) -> Lyrics {
    if song.mode.is_video() {
        song_log(&song.id, "โหมดวิดีโอ (ตัดเสียงร้อง): ข้ามการโหลดเนื้อเพลง");
        return Lyrics::default();
    }
    shared.set_stage(&song.id, SongStatus::FetchingLyrics);
    song_log(&song.id, "ขั้นที่ 3/3 โหลดเนื้อเพลงจากทุกแหล่ง…");
    let started = Instant::now();
    let (lyrics, source) =
        lyrics::fetch_lyrics(&shared.http, &song.title, &song.artist, duration_secs).await;
    song_log(
        &song.id,
        format!(
            "✓ เนื้อเพลง source={} synced={} lines, words={}, plain={} ({})",
            source.map_or("-", |provider| provider.name()),
            lyrics.synced.len(),
            lyrics.synced.iter().any(|line| !line.words.is_empty()),
            lyrics.plain.is_some(),
            fmt_dur(started.elapsed())
        ),
    );
    lyrics
}
