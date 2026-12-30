//! Changes to songs that are already queued or playing: the phone
//! remote, lyric timing, and queue order.

use super::queue::owner_order;
use super::{Cmd, Shared};
use crate::model::{LYRICS_STEP_MS, MAX_KEY, MAX_LYRICS_OFFSET_MS, Song};

const SPEED_STEP: f32 = 0.05;
const VOCAL_STEP: f32 = 0.10;

/// One button of the phone remote. Steps are relative, so that quick taps on a
/// page that has not refreshed yet still add up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Play,
    Pause,
    Restart,
    Skip,
    /// Semitones: -1 or +1.
    Key(i32),
    Speed(i32),
    Vocal(i32),
    /// Positive shows the lyrics later.
    Lyrics(i32),
}

impl Control {
    pub fn parse(action: &str, step: i32) -> Result<Self, String> {
        let step = step.signum();
        Ok(match action {
            "play" => Control::Play,
            "pause" => Control::Pause,
            "restart" => Control::Restart,
            "skip" => Control::Skip,
            "key" => Control::Key(step),
            "speed" => Control::Speed(step),
            "vocal" => Control::Vocal(step),
            "lyrics" => Control::Lyrics(step),
            _ => return Err("ไม่รู้จักคำสั่งควบคุม".to_string()),
        })
    }

    /// Anyone may stop, resume or skip a song. How it sounds is up to its owner.
    fn for_everyone(self) -> bool {
        matches!(self, Control::Play | Control::Pause | Control::Skip)
    }
}

fn shift(song: &mut Song, steps: i32) {
    song.lyrics_offset_ms = (song.lyrics_offset_ms + i64::from(steps) * LYRICS_STEP_MS)
        .clamp(-MAX_LYRICS_OFFSET_MS, MAX_LYRICS_OFFSET_MS);
}

impl Shared {
    /// Run a phone command on the playing song.
    pub fn control(&self, client_id: &str, song_id: &str, command: Control) -> Result<(), String> {
        // Held until the command is applied, so the song cannot change under it.
        let mut inner = self.inner.lock().unwrap();
        let Some(song) = inner.current.as_mut().filter(|s| s.id == song_id) else {
            return Err("เพลงนี้ไม่ได้กำลังเล่นแล้ว".to_string());
        };
        let is_mine = !client_id.is_empty() && song.owner_id == client_id;
        if !is_mine && !command.for_everyone() {
            return Err("ปรับเพลงได้เฉพาะตอนเพลงของคุณกำลังเล่น".to_string());
        }
        if command == Control::Skip {
            let _ = self.cmd_tx.send(Cmd::Skip(Some(song.id.clone())));
            return Ok(());
        }
        let now = self.engine.snapshot();
        if !now.has_track {
            return Err("กำลังโหลดเพลง รอสักครู่".to_string());
        }
        match command {
            Control::Play => self.engine.play(),
            Control::Pause => self.engine.pause(),
            Control::Restart => {
                self.engine.seek(0.0);
                self.engine.play();
            }
            Control::Key(step) => {
                let key = (now.pitch_semitones.round() as i32 + step).clamp(-MAX_KEY, MAX_KEY);
                self.engine.set_pitch(key as f32);
            }
            Control::Speed(step) => {
                let speed = now.speed + step as f32 * SPEED_STEP;
                self.engine.set_speed((speed * 100.0).round() / 100.0);
            }
            Control::Vocal(step) => {
                if !song.has_vocal_level() {
                    return Err("เพลงนี้ปรับเสียงร้องนำไม่ได้".to_string());
                }
                let gain = now.vocal_gain + step as f32 * VOCAL_STEP;
                self.engine.set_song_vocal_gain(gain.clamp(0.0, 1.0));
            }
            Control::Lyrics(step) => shift(song, step),
            Control::Skip => {}
        }
        Ok(())
    }

    /// Desktop lyric timing buttons. `steps` of 0 resets.
    pub fn shift_lyrics(&self, song_id: &str, steps: i32) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(song) = inner.current.as_mut().filter(|s| s.id == song_id) {
            if steps == 0 {
                song.lyrics_offset_ms = 0;
            } else {
                shift(song, steps);
            }
        }
    }

    /// Host only: play this song next, or cancel that. The latest one wins.
    pub fn toggle_play_next(&self, song_id: &str) {
        let mut guard = self.inner.lock().unwrap();
        let inner = &mut *guard;
        if let Some(song) = inner.pending.iter_mut().find(|s| s.id == song_id)
            && song.boost.take().is_none()
        {
            inner.boost_seq += 1;
            song.boost = Some(inner.boost_seq);
        }
        drop(guard);
        self.notify.notify_one();
    }

    /// Swap a waiting song with the owner's previous (`up`) or next one. Other
    /// people's turns do not move.
    pub fn move_song(&self, client_id: &str, song_id: &str, up: bool) -> Result<(), String> {
        let mut inner = self.inner.lock().unwrap();
        let mine = owner_order(&inner, client_id);
        let at = mine
            .iter()
            .position(|&i| inner.pending[i].id == song_id)
            .ok_or_else(|| "ย้ายได้เฉพาะเพลงของคุณที่รออยู่ในคิว".to_string())?;
        let other = if up { at.checked_sub(1) } else { Some(at + 1) };
        let Some(&other) = other.and_then(|i| mine.get(i)) else {
            return Err("ย้ายต่อไม่ได้แล้ว".to_string());
        };
        let place = |song: &Song| (song.deferred, song.added_seq);
        let first = place(&inner.pending[mine[at]]);
        let second = place(&inner.pending[other]);
        for (i, (deferred, added_seq)) in [(mine[at], second), (other, first)] {
            inner.pending[i].deferred = deferred;
            inner.pending[i].added_seq = added_seq;
        }
        drop(inner);
        self.notify.notify_one();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
    use crate::model::SongStatus;
    use crate::state::queue::tests::song;
    use tokio::sync::mpsc;

    #[test]
    fn everyone_can_pause_and_skip_but_only_the_owner_can_adjust() {
        let (engine, _host) = crate::audio::init_null_audio(None);
        let (cmd_tx, mut commands) = mpsc::unbounded_channel();
        let shared = Shared::new(config::Config::default(), engine, cmd_tx);
        let playing = song(1, "a", SongStatus::Ready);
        let id = playing.id.clone();
        shared.inner.lock().unwrap().current = Some(playing);

        // Nothing is loaded, so a command that is allowed gets as far as this.
        let loading = Err("กำลังโหลดเพลง รอสักครู่".to_string());
        for client in ["a", "b", ""] {
            assert_eq!(shared.control(client, &id, Control::Pause), loading);
            assert_eq!(shared.control(client, &id, Control::Play), loading);
            assert_eq!(shared.control(client, &id, Control::Skip), Ok(()));
            assert!(matches!(commands.try_recv(), Ok(Cmd::Skip(Some(song))) if song == id));
        }
        for command in [
            Control::Restart,
            Control::Key(1),
            Control::Speed(1),
            Control::Vocal(1),
            Control::Lyrics(1),
        ] {
            assert_eq!(shared.control("a", &id, command), loading);
            for client in ["b", ""] {
                let refused = shared.control(client, &id, command);
                assert!(refused.is_err() && refused != loading, "{command:?}");
            }
        }
        // The song changed while the phone was asking for confirmation.
        assert!(shared.control("b", "other", Control::Skip).is_err());
        assert!(commands.try_recv().is_err());
    }
}
