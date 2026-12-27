//! Song preparation: the download, with the lyrics looked up meanwhile. Vocals
//! are separated afterwards, while the song waits or plays (`separation`).

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::AcquireError;
use tokio_util::sync::CancellationToken;

use super::Shared;
use super::queue::is_prep_turn;
use crate::installer;
use crate::model::{PlayMode, Song, SongStatus};
use crate::sing::Stems;
use crate::youtube;

const CANCELLED_MSG: &str = "__cancelled__";
/// How often to see whether enough of a song has been downloaded to play it.
const READY_POLL: Duration = Duration::from_millis(50);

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

    fn make_ready(&self, song_id: &str, stems: &Arc<Stems>) -> bool {
        self.update_song(song_id, |s| {
            s.duration_secs = Some(stems.duration_secs());
            s.stems = Some(stems.clone());
            s.progress_pct = None;
            s.status = SongStatus::Ready;
        })
    }

    /// Finish `download`, and let the song play as soon as enough of it is there.
    async fn play_while(
        &self,
        download: impl Future<Output = Result<(), String>>,
        song_id: &str,
        stems: &Arc<Stems>,
    ) -> Result<(), String> {
        let started = Instant::now();
        let mut ready = false;
        tokio::pin!(download);
        loop {
            tokio::select! {
                done = &mut download => return done,
                _ = tokio::time::sleep(READY_POLL), if !ready => {}
            }
            if stems.can_start() {
                ready = true;
                self.make_ready(song_id, stems);
                self.notify.notify_one();
                song_log(
                    song_id,
                    format!(
                        "▶ เริ่มเล่นได้แล้วระหว่างดาวน์โหลด ({})",
                        fmt_dur(started.elapsed())
                    ),
                );
            }
        }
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
    let result = async {
        if song.mode.is_video() {
            installer::ensure_ffmpeg_ready(&shared, &cancel).await?;
        }
        if song.mode == PlayMode::Video || song.stems.is_some() {
            return Ok(None);
        }
        run_pipeline(&shared, &song, &cancel).await.map(Some)
    }
    .await;
    let elapsed = fmt_dur(started.elapsed());
    let playing = {
        let mut inner = shared.inner.lock().unwrap();
        inner.jobs.remove(&song_id);
        let current = inner.current.as_mut().filter(|s| s.id == song_id);
        if let (Some(song), Ok(Some(stems))) = (current, &result) {
            song.duration_secs = Some(stems.duration_secs());
        }
        inner.current.clone().filter(|s| s.id == song_id)
    };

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
        Ok(Some(stems)) => {
            song_log(
                &song_id,
                format!(
                    "✓ เตรียม \"{}\" ครบแล้ว (ใช้เวลารวม {elapsed} · ความยาว {:.1}s)",
                    song.title,
                    stems.duration_secs()
                ),
            );
            playing.is_some() || shared.make_ready(&song_id, &stems)
        }
        // It started to play before all of it was there.
        Err(message) if let Some(song) = playing => {
            song_log(&song_id, format!("✗ ดาวน์โหลดไม่จบระหว่างเล่น: {message}"));
            shared.load_failed(song, message);
            return;
        }
        Err(message) => {
            song_log(
                &song_id,
                format!(
                    "✗ เตรียมเพลงล้มเหลว \"{}\" หลัง {elapsed}: {message}",
                    song.title
                ),
            );
            shared.update_song(&song_id, |s| s.stems = None);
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
) -> Result<Arc<Stems>, String> {
    std::fs::create_dir_all(&song.workdir).map_err(|e| format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}"))?;
    song_log(
        &song.id,
        format!("โฟลเดอร์ชั่วคราว: {}", song.workdir.display()),
    );

    wait_for_turn(shared, &song.id, cancel).await?;
    shared.set_stage(&song.id, SongStatus::Downloading);
    // Video modes never show lyrics.
    let wants_lyrics = song.mode == PlayMode::Karaoke && song.lyrics.is_empty();
    if wants_lyrics {
        shared.update_song(&song.id, |s| s.lyrics_loading = true);
        if song.duration_secs.is_some() {
            spawn_lyrics(shared, song, song.duration_secs);
        }
    }
    if song.mode == PlayMode::Midi {
        song_log(&song.id, "สร้างเสียงจากไฟล์ MIDI…");
        // As heavy on the computer as a download is on the network.
        let _permit = acquire(
            shared.download_sem.acquire(),
            cancel,
            "ระบบเตรียมเพลงหยุดทำงาน",
        )
        .await?;
        return shared.prepare_midi(song, cancel).await;
    }
    song_log(&song.id, "ดาวน์โหลดเสียงจาก YouTube…");
    let started = Instant::now();
    let stems = Arc::new(Stems::new(&song.workdir, shared.engine.output_rate()));
    {
        let _permit = acquire(
            shared.download_sem.acquire(),
            cancel,
            "ระบบดาวน์โหลดหยุดทำงาน",
        )
        .await?;
        if song.mode == PlayMode::Karaoke {
            let download = shared.download_song(&song.id, &song.url, &stems, cancel);
            shared.play_while(download, &song.id, &stems).await?;
        } else {
            shared
                .youtube_download_audio(&song.id, &song.url, &stems, cancel)
                .await?;
        }
    }
    song_log(
        &song.id,
        format!("✓ ดาวน์โหลดเสร็จ ({})", fmt_dur(started.elapsed())),
    );
    check_cancelled(cancel)?;
    if wants_lyrics && song.duration_secs.is_none() {
        spawn_lyrics(shared, song, Some(stems.duration_secs()));
    }
    Ok(stems)
}

/// Look the lyrics up without holding the song back.
fn spawn_lyrics(shared: &Arc<Shared>, song: &Song, duration_secs: Option<f64>) {
    let (shared, id) = (shared.clone(), song.id.clone());
    tokio::spawn(async move { shared.load_lyrics(&id, duration_secs).await });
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
