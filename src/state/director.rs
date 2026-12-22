//! Playback scheduler: starts the next ready song and cleans up finished ones.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::queue::pick_candidate;
use super::{Cmd, Shared};
use crate::audio::{EngineHandle, StereoFrame, parse_pcm_f32le_stereo};
use crate::installer;
use crate::media::run_command;
use crate::model::{PlayMode, Song, SongStatus};
use crate::video::VideoSource;
use crate::youtube::VideoStreams;

const TICK: Duration = Duration::from_millis(120);
const STREAM_ATTEMPTS: u32 = 3;
const STREAM_RETRY_DELAY: Duration = Duration::from_millis(800);
const STREAM_DECODE_TIMEOUT: Duration = Duration::from_secs(1800);

pub async fn director_loop(shared: Arc<Shared>, mut rx: mpsc::UnboundedReceiver<Cmd>) {
    while !shared.shutdown.is_cancelled() {
        tokio::select! {
            _ = shared.shutdown.cancelled() => break,
            Some(Cmd::Skip(only)) = rx.recv() => shared.finish_current(only.as_deref()),
            _ = shared.notify.notified() => {}
            _ = tokio::time::sleep(TICK) => {}
        }
        shared.director_tick().await;
    }
    shared.finish_current(None);
}

impl Shared {
    fn stop_playback(&self) {
        self.engine.stop();
        self.video.stop();
    }

    /// Called when the current song ended naturally or was skipped.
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
            self.stop_playback();
            (song, last)
        };
        if last.has_track {
            let key = last.pitch_semitones.round() as i32;
            self.history.lock().unwrap().set_key(&song.id, key);
        }
        let _ = std::fs::remove_dir_all(&song.workdir);
        self.notify.notify_one();
    }

    /// Move the song that could not start back to the queue as failed.
    fn load_failed(&self, mut song: Song, message: String) {
        let workdir = song.workdir.clone();
        {
            let mut inner = self.inner.lock().unwrap();
            inner.current.take_if(|current| current.id == song.id);
            self.stop_playback();
            song.status = SongStatus::Failed(message);
            song.instrumental_path = None;
            song.vocal_path = None;
            inner.pending.push(song);
        }
        let _ = std::fs::remove_dir_all(workdir);
        self.notify.notify_one();
    }

    /// One scheduler pass: finish current if ended; start the next ready song in
    /// round-robin fairness order when idle.
    async fn director_tick(self: &Arc<Self>) {
        if self.engine.snapshot().ended {
            self.finish_current(None);
        }
        let song = {
            let mut inner = self.inner.lock().unwrap();
            if inner.current.is_some() {
                return;
            }
            let Some(idx) = pick_candidate(&inner) else {
                return;
            };
            let song = inner.pending.remove(idx);
            inner.current = Some(song.clone());
            song
        };

        match self.load_song(&song).await {
            Ok(streams) => self.start_song(&song, streams),
            Err(message) => self.load_failed(song, message),
        }
    }

    /// Load the song's audio into the engine. Video modes also return the
    /// streams for the picture.
    async fn load_song(self: &Arc<Self>, song: &Song) -> Result<Option<VideoStreams>, String> {
        let video = if song.mode.is_video() {
            Some(self.open_video_streams(&song.video_id).await?)
        } else {
            None
        };
        if song.mode == PlayMode::Video {
            let (streams, pcm) = video.ok_or("ไม่ได้รับข้อมูลเสียงจากวิดีโอ")?;
            self.load_blocking(move |engine| engine.load_pcm(pcm, Vec::new(), 1.0))
                .await
                .map_err(|e| format!("โหลดเสียงจากสตรีมวิดีโอไม่สำเร็จ: {e}"))?;
            return Ok(Some(streams));
        }

        let (Some(instrumental), Some(vocals)) =
            (song.instrumental_path.clone(), song.vocal_path.clone())
        else {
            return Err("ไม่พบไฟล์เสียงที่แยกไว้".to_string());
        };
        self.load_blocking(move |engine| engine.load_wavs(&instrumental, &vocals))
            .await
            .map_err(|e| format!("โหลดไฟล์เสียงไม่สำเร็จ: {e}"))?;
        Ok(video.map(|(streams, _)| streams))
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

    fn start_song(&self, song: &Song, streams: Option<VideoStreams>) {
        if song.key != 0 {
            self.engine.set_pitch(song.key as f32);
            // Restart, so that not even the first moment plays in the old key.
            self.engine.seek(0.0);
        }
        match streams {
            Some(streams) => self.video.start(
                self.ffmpeg_program(),
                VideoSource {
                    url: streams.video_url,
                    user_agent: streams.user_agent,
                    quality: streams.quality,
                },
                self.engine.clone(),
            ),
            None => self.video.stop(),
        }
        // A song the host pushed forward does not use up its owner's turn.
        if song.boost.is_none() {
            self.inner.lock().unwrap().mark_played(&song.owner_id);
        }
        self.history.lock().unwrap().add(song);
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

    /// Resolve fresh stream URLs (they expire over time) and decode the audio.
    /// URLs may hit client-specific range gates/403s, so retry with another
    /// client.
    async fn open_video_streams(
        self: &Arc<Self>,
        video_id: &str,
    ) -> Result<(VideoStreams, Vec<StereoFrame>), String> {
        installer::ensure_ffmpeg_ready(self, &self.shutdown).await?;
        let mut skip_urls: Vec<String> = Vec::new();
        let mut attempt = 1;
        loop {
            let streams = self
                .resolve_video_streams_for_song(video_id, &skip_urls)
                .await
                .map_err(|e| format!("ดึงลิงก์สตรีมวิดีโอไม่สำเร็จ: {e}"))?;
            let error = match self.decode_stream_audio(&streams).await {
                Ok(pcm) => return Ok((streams, pcm)),
                Err(e) => e,
            };
            eprintln!("[youtube] ถอดเสียงจากสตรีมวิดีโอไม่สำเร็จ (ครั้งที่ {attempt}): {error}");
            if attempt == STREAM_ATTEMPTS {
                return Err(format!("โหลดเสียงจากสตรีมวิดีโอไม่สำเร็จ: {error}"));
            }
            attempt += 1;
            skip_urls.extend([streams.audio_url, streams.video_url]);
            tokio::time::sleep(STREAM_RETRY_DELAY).await;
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
