//! Playback scheduler: starts the next ready song and cleans up finished ones.

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::queue::pick_candidate;
use super::youtube::REFUSED_RETRY_WINDOW;
use super::{Cmd, Shared};
use crate::audio::{EngineHandle, StereoFrame, parse_pcm_f32le_stereo};
use crate::beat::Mono;
use crate::installer;
use crate::media::run_command;
use crate::model::{PlayMode, Song, SongStatus};
use crate::video::{OpeningVideo, VideoSource};
use crate::youtube::{self, VideoStreams};

const TICK: Duration = Duration::from_millis(120);
const STREAM_ATTEMPTS: u32 = 3;
const STREAM_RETRY_DELAY: Duration = Duration::from_millis(800);
const PICTURE_POLL: Duration = Duration::from_millis(15);
const STREAM_DECODE_TIMEOUT: Duration = Duration::from_secs(1800);

/// The picture of a song, or why there is none.
type SongVideo = Result<OpeningVideo, String>;

/// Why a song did not start.
enum NotStarted {
    /// Skipped, or the program is closing.
    Skipped,
    Failed(String),
}

impl From<String> for NotStarted {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

pub async fn director_loop(shared: Arc<Shared>, mut rx: mpsc::UnboundedReceiver<Cmd>) {
    while !shared.shutdown.is_cancelled() {
        tokio::select! {
            _ = shared.shutdown.cancelled() => break,
            Some(Cmd::Skip(only)) = rx.recv() => {
                if only.is_none() && shared.score_card().is_some() {
                    shared.dismiss_score();
                } else {
                    shared.finish_current(only.as_deref());
                }
            }
            _ = shared.notify.notified() => {}
            _ = tokio::time::sleep(TICK) => {}
        }
        shared.director_tick(&mut rx).await;
    }
    shared.finish_current(None);
}

impl Shared {
    fn stop_playback(&self) {
        self.engine.stop();
        self.video.stop();
    }

    /// Called when the current song ended naturally or was skipped. It may still
    /// be downloading.
    fn finish_current(&self, only: Option<&str>) {
        let (song, last) = {
            let mut inner = self.inner.lock().unwrap();
            let Some(song) = inner
                .current
                .take_if(|song| only.is_none_or(|id| song.id == id))
            else {
                return;
            };
            let last = self.engine.snapshot();
            // Before the lock is released, so that the next song cannot get ahead of it.
            self.expect_score(&song, &last);
            self.stop_playback();
            if let Some(download) = inner.jobs.remove(&song.id) {
                download.cancel();
            }
            (song, last)
        };
        if last.has_track {
            let key = last.pitch_semitones.round() as i32;
            self.history.lock().unwrap().set_key(&song.id, key);
        }
        let _ = std::fs::remove_dir_all(&song.workdir);
        self.notify.notify_one();
    }

    /// Move the song that could not start back to the queue: to try again later
    /// when YouTube refused it, otherwise as failed.
    pub(super) fn load_failed(self: &Arc<Self>, mut song: Song, message: String) {
        let workdir = song.workdir.clone();
        let id = song.id.clone();
        {
            let mut inner = self.inner.lock().unwrap();
            // The copy in the queue may have got its lyrics since.
            if let Some(current) = inner.current.take_if(|current| current.id == id) {
                song = current;
            }
            self.stop_playback();
            // Half a song is of no use for another try.
            song.stems = song.stems.filter(|stems| stems.length().complete);
            if youtube::is_download_blocked_error(&message) {
                inner.pending.push(song);
                if let Some(token) = inner.defer(&id) {
                    drop(inner);
                    eprintln!("[youtube] {message}");
                    self.retry_deferred(&id, token);
                    self.notify.notify_one();
                    return;
                }
                song = inner.pending.pop().expect("pushed above");
            }
            song.status = SongStatus::Failed(message);
            song.stems = None;
            inner.pending.push(song);
        }
        let _ = std::fs::remove_dir_all(workdir);
        self.notify.notify_one();
    }

    /// One scheduler pass: finish current if ended; start the next ready song in
    /// round-robin fairness order when idle.
    async fn director_tick(self: &Arc<Self>, rx: &mut mpsc::UnboundedReceiver<Cmd>) {
        if self.engine.snapshot().ended {
            self.finish_current(None);
        }
        let song = {
            let mut inner = self.inner.lock().unwrap();
            if inner.current.is_some() || self.score_card().is_some() {
                return;
            }
            let Some(idx) = pick_candidate(&inner) else {
                return;
            };
            let song = inner.pending.remove(idx);
            inner.current = Some(song.clone());
            song
        };

        match self.load_song(&song, rx).await {
            Ok(video) => {
                self.start_song(&song, video);
                // Its download may have failed meanwhile.
                let inner = self.inner.lock().unwrap();
                if inner.current.as_ref().is_none_or(|s| s.id != song.id) {
                    self.stop_playback();
                }
            }
            Err(NotStarted::Skipped) => {}
            Err(NotStarted::Failed(message)) => self.load_failed(song, message),
        }
    }

    /// Load the song's audio into the engine, which starts playing it. Video
    /// modes first wait for the picture, so that both start together.
    async fn load_song(
        self: &Arc<Self>,
        song: &Song,
        rx: &mut mpsc::UnboundedReceiver<Cmd>,
    ) -> Result<Option<SongVideo>, NotStarted> {
        let video = if song.mode.is_video() {
            Some(self.open_video_streams(song, rx).await?)
        } else {
            None
        };
        if song.mode == PlayMode::Video {
            let (video, pcm) = video.ok_or("ไม่ได้รับข้อมูลเสียงจากวิดีโอ".to_string())?;
            song.beats.set_sound(Some(Mono {
                rate: self.engine.output_rate().max(8000),
                samples: pcm.iter().map(|[l, r]| (l + r) / 2.0).collect(),
            }));
            self.load_blocking(move |engine| engine.load_pcm(pcm))
                .await
                .map_err(|e| format!("โหลดเสียงจากสตรีมวิดีโอไม่สำเร็จ: {e}"))?;
            return Ok(Some(video));
        }

        let Some(stems) = song.stems.clone() else {
            return Err("ไม่พบไฟล์เสียงของเพลง".to_string().into());
        };
        self.load_blocking(move |engine| engine.load_stems(stems))
            .await
            .map_err(|e| format!("โหลดไฟล์เสียงไม่สำเร็จ: {e}"))?;
        Ok(video.map(|(video, _)| video))
    }

    async fn load_blocking(
        &self,
        load: impl FnOnce(EngineHandle) -> Result<(), String> + Send + 'static,
    ) -> Result<(), String> {
        let engine = self.engine.clone();
        tokio::task::spawn_blocking(move || load(engine))
            .await
            .unwrap_or_else(|e| Err(format!("งานโหลดเสียงหยุดผิดปกติ: {e}")))
    }

    fn start_song(&self, song: &Song, video: Option<SongVideo>) {
        if song.key != 0 {
            self.engine.set_pitch(song.key as f32);
            // Restart, so that not even the first moment plays in the old key.
            self.engine.seek(0.0);
        }
        match video {
            Some(Ok(video)) => self.video.start(video, self.engine.clone()),
            Some(Err(message)) => self.video.fail(message),
            None => self.video.stop(),
        }
        // A song the host pushed forward does not use up its owner's turn.
        if song.boost.is_none() {
            self.inner.lock().unwrap().mark_played(&song.owner_id);
        }
        self.history.lock().unwrap().add(song);
        self.recommend.history_changed.notify_one();
        eprintln!(
            "[play] ▶ เริ่มเล่น \"{}\" — {} (เพิ่มโดย {} · โหมด {})",
            song.title,
            song.artist,
            song.owner_name,
            song.mode.short_label()
        );
        self.engine.play();
        self.notify.notify_one();
    }

    /// Resolve fresh stream URLs (they expire over time), then open the picture
    /// while decoding the audio (only for songs
    /// that play it as it is). URLs may hit client-specific range gates/403s, so retry with another client. If only the picture keeps failing, the
    /// song is played without it.
    async fn open_video_streams(
        self: &Arc<Self>,
        song: &Song,
        rx: &mut mpsc::UnboundedReceiver<Cmd>,
    ) -> Result<(SongVideo, Vec<StereoFrame>), NotStarted> {
        installer::ensure_ffmpeg_ready(self, &self.shutdown).await?;
        let mut skip_urls: Vec<String> = Vec::new();
        let mut without_picture = None;
        let deadline = Instant::now() + REFUSED_RETRY_WINDOW;
        for attempt in 1..=STREAM_ATTEMPTS {
            if attempt > 1 {
                tokio::time::sleep(STREAM_RETRY_DELAY).await;
            }
            let resolve = self.resolve_video_streams_for_song(&song.video_id, &skip_urls, deadline);
            let streams = match self.unless_skipped(song, rx, resolve).await? {
                Ok(streams) => streams,
                Err(_) if without_picture.is_some() => break,
                Err(e) => return Err(format!("ดึงลิงก์สตรีมวิดีโอไม่สำเร็จ: {e}").into()),
            };
            let video = self.video.open(
                self.ffmpeg_program(),
                VideoSource {
                    url: streams.video_url.clone(),
                    user_agent: streams.user_agent.clone(),
                    quality: streams.quality,
                },
            );
            let audio = if song.mode.cuts_vocals() {
                Ok(Vec::new())
            } else {
                self.decode_stream_audio(&streams).await
            };
            match audio {
                Ok(pcm) => {
                    let ready = match video {
                        Ok(video) => self.wait_for_picture(video, song, rx).await,
                        Err(e) => Err(e.into()),
                    };
                    match ready {
                        Ok(video) => return Ok((Ok(video), pcm)),
                        Err(NotStarted::Skipped) => return Err(NotStarted::Skipped),
                        Err(NotStarted::Failed(e)) => {
                            eprintln!("[youtube] {e} (ครั้งที่ {attempt})");
                            without_picture = Some((Err(e), pcm));
                        }
                    }
                }
                Err(e) => {
                    eprintln!("[youtube] ถอดเสียงจากสตรีมวิดีโอไม่สำเร็จ (ครั้งที่ {attempt}): {e}");
                    if attempt == STREAM_ATTEMPTS && without_picture.is_none() {
                        return Err(format!("โหลดเสียงจากสตรีมวิดีโอไม่สำเร็จ: {e}").into());
                    }
                }
            }
            skip_urls.extend([streams.audio_url, streams.video_url]);
        }
        without_picture.ok_or_else(|| "โหลดวิดีโอไม่สำเร็จ".to_string().into())
    }

    /// Wait for the first picture, however long the network takes. Skipping the
    /// song ends the wait.
    async fn wait_for_picture(
        &self,
        mut video: OpeningVideo,
        song: &Song,
        rx: &mut mpsc::UnboundedReceiver<Cmd>,
    ) -> Result<OpeningVideo, NotStarted> {
        while !video.poll_ready()? {
            self.unless_skipped(song, rx, tokio::time::sleep(PICTURE_POLL))
                .await?;
        }
        Ok(video)
    }

    /// Finish `work`, or stop when the song is skipped or the program closes.
    async fn unless_skipped<T>(
        &self,
        song: &Song,
        rx: &mut mpsc::UnboundedReceiver<Cmd>,
        work: impl Future<Output = T>,
    ) -> Result<T, NotStarted> {
        tokio::pin!(work);
        loop {
            tokio::select! {
                _ = self.shutdown.cancelled() => return Err(NotStarted::Skipped),
                Some(Cmd::Skip(only)) = rx.recv() => {
                    if only.as_ref().is_none_or(|id| *id == song.id) {
                        self.finish_current(only.as_deref());
                        return Err(NotStarted::Skipped);
                    }
                }
                out = &mut work => return Ok(out),
            }
        }
    }

    /// Decode the remote audio stream directly to stereo PCM in memory (no file
    /// is written to disk).
    async fn decode_stream_audio(
        &self,
        streams: &VideoStreams,
    ) -> Result<Vec<StereoFrame>, String> {
        let rate = self.engine.output_rate().max(8000).to_string();
        #[rustfmt::skip]
        let args = [
            "-hide_banner", "-loglevel", "error",
            "-user_agent", &streams.user_agent,
            "-i", &streams.audio_url,
            "-vn", "-f", "f32le", "-ac", "2", "-ar", &rate, "pipe:1",
        ]
        .map(str::to_string);
        let never = CancellationToken::new();
        let out = run_command(&self.ffmpeg_program(), &args, STREAM_DECODE_TIMEOUT, &never)
            .await
            .map_err(|e| e.message("ffmpeg (สตรีมเสียงวิดีโอ)"))?;
        let pcm = parse_pcm_f32le_stereo(&out.stdout);
        if pcm.is_empty() {
            return Err("ไม่ได้รับข้อมูลเสียงจากวิดีโอ".to_string());
        }
        Ok(pcm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sing::Stems;
    use crate::state::queue::tests::song;

    #[tokio::test]
    async fn a_song_cut_off_while_playing_is_downloaded_again() {
        let dir = std::env::temp_dir().join(format!("rustoke-cut-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let config = crate::config::Config {
            cache_root: dir.clone(),
            ..Default::default()
        };
        let (engine, _host) = crate::audio::init_null_audio(None);
        let shared = Shared::new(config, engine, mpsc::unbounded_channel().0);
        shared.set_runtime_handle(tokio::runtime::Handle::current());
        let refused = || "HTTP 403".to_string();
        for (complete, kept) in [(false, false), (true, true)] {
            let stems = Arc::new(Stems::new(&dir, 44_100));
            stems.push(0, &[[0.1, 0.1]; 100]).unwrap();
            if complete {
                stems.finish().unwrap();
            }
            let mut song = song(1, "a", SongStatus::Ready);
            song.workdir = dir.join("song");
            song.stems = Some(stems);
            shared.inner.lock().unwrap().current = Some(song.clone());
            shared.load_failed(song, refused());
            let mut inner = shared.inner.lock().unwrap();
            assert!(inner.current.is_none());
            let waiting = inner.pending.pop().unwrap();
            assert!(waiting.deferred.is_some());
            assert_eq!(waiting.stems.is_some(), kept);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
