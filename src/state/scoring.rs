//! Listens to the singer while a song plays and shows the score when it ends.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::Shared;
use crate::audio::{EngineHandle, EngineSnapshot, Mic, TapeReader, TapeSample};
use crate::config;
use crate::model::Song;
use crate::score::{Judge, Outcome, ScoreCard, Singing};
use crate::sing::{Guide, Stems};

const POLL: Duration = Duration::from_millis(50);
/// A microphone that could not be opened is tried again after this long.
const RETRY: Duration = Duration::from_secs(10);
/// The next song does not wait longer than this for the points.
const COUNTING_LIMIT: Duration = Duration::from_secs(5);
/// What was played reaches the microphone's tape a little later.
const LAST_ECHO: Duration = Duration::from_millis(400);
/// A song skipped after this much of it still gets its score.
const NEARLY_ALL: f64 = 0.8;

pub(super) struct Scoring {
    on: AtomicBool,
    /// Seconds a finished score stays; 0 waits for someone to go on.
    show_secs: AtomicU32,
    board: Mutex<Board>,
}

#[derive(Default)]
struct Board {
    /// The song being listened to.
    listening: Option<String>,
    /// Whether its singer is heard, once that is known.
    singing: Option<Singing>,
    card: Option<ScoreCard>,
    mic_error: Option<String>,
}

impl Board {
    /// The card, until its time is up.
    fn card(&self, show_secs: u32) -> Option<&ScoreCard> {
        self.card.as_ref().filter(|card| {
            let limit = match card.outcome {
                Some(_) if show_secs == 0 => return true,
                Some(_) => Duration::from_secs(show_secs.into()),
                None => COUNTING_LIMIT,
            };
            card.since.elapsed() < limit
        })
    }
}

impl Scoring {
    pub(super) fn new(on: bool, show_secs: u32) -> Self {
        Self {
            on: AtomicBool::new(on),
            show_secs: AtomicU32::new(show_secs),
            board: Mutex::default(),
        }
    }
}

impl Shared {
    /// Whether songs are scored.
    pub fn scoring(&self) -> bool {
        self.scoring.on.load(Ordering::Relaxed)
    }

    pub fn set_scoring(&self, on: bool) -> Result<(), String> {
        config::save_scoring_off(!on)?;
        self.scoring.on.store(on, Ordering::Relaxed);
        Ok(())
    }

    /// Seconds a finished score stays on the stage; 0 waits for someone to go on.
    pub fn score_secs(&self) -> u32 {
        self.scoring.show_secs.load(Ordering::Relaxed)
    }

    /// Persist and apply it, also to a score that is on the stage now.
    pub fn set_score_secs(&self, secs: u32) -> Result<(), String> {
        config::save_score_secs(secs)?;
        self.scoring.show_secs.store(secs, Ordering::Relaxed);
        Ok(())
    }

    /// Why nobody can be heard, if the microphone does not work.
    pub fn mic_error(&self) -> Option<String> {
        self.scoring.board.lock().unwrap().mic_error.clone()
    }

    /// Forget what was wrong with the microphone: it works now, or another one
    /// was picked.
    pub(super) fn clear_mic_error(&self) {
        self.scoring.board.lock().unwrap().mic_error = None;
    }

    /// The score on the stage right now.
    pub fn score_card(&self) -> Option<ScoreCard> {
        let board = self.scoring.board.lock().unwrap();
        board.card(self.score_secs()).cloned()
    }

    /// Whether the singer of the song playing now is heard. None while nobody
    /// listens, and where there is nothing to sing.
    pub fn singing(&self) -> Option<Singing> {
        self.scoring.board.lock().unwrap().singing
    }

    /// Go on to the next song without waiting for the score to leave.
    pub fn dismiss_score(&self) {
        self.scoring.board.lock().unwrap().card = None;
        self.notify.notify_one();
    }

    /// `song` ended or was skipped: bring up its score if it was listened to.
    pub(super) fn expect_score(&self, song: &Song, last: &EngineSnapshot) {
        let sung = last.ended
            || (last.duration_secs > 0.0 && last.position_secs >= last.duration_secs * NEARLY_ALL);
        let mut board = self.scoring.board.lock().unwrap();
        if sung && board.listening.as_deref() == Some(&song.id) {
            board.card = Some(ScoreCard {
                song_id: song.id.clone(),
                title: song.title.clone(),
                artist: song.artist.clone(),
                singer: (!song.is_auto()).then(|| song.owner_name.clone()),
                outcome: None,
                since: Instant::now(),
            });
        }
    }
}

/// One song being listened to.
struct Session {
    song_id: String,
    stems: Arc<Stems>,
    mic: Mic,
    heard: TapeReader,
    played: TapeReader,
    judge: Judge,
    /// Reused for every read.
    samples: Vec<TapeSample>,
    /// The microphone gave something else than pure silence.
    alive: bool,
    /// Newest position in the song, in seconds.
    position: f32,
    ended_at: Option<Instant>,
}

impl Session {
    fn start(song_id: String, stems: Arc<Stems>, shared: &Shared) -> Result<Self, String> {
        let engine = &shared.engine;
        let mic = Mic::open(shared.microphone().as_ref())?;
        Ok(Self {
            song_id,
            heard: mic.tape().reader(),
            played: engine.played().reader(),
            judge: Judge::new(mic.rate, stems.rate),
            stems,
            mic,
            samples: Vec::new(),
            alive: false,
            position: 0.0,
            ended_at: None,
        })
    }

    /// Hand everything new to the judge.
    fn listen(&mut self, engine: &EngineHandle) {
        let snapshot = engine.snapshot();
        let shift = snapshot.pitch_semitones - 12.0 * snapshot.speed.max(0.1).log2();

        self.samples.clear();
        let mut whole = self.mic.tape().read(&mut self.heard, &mut self.samples);
        self.alive |= self.samples.iter().any(|s| s.sound != 0.0);
        self.judge.hear(self.samples.iter().map(|s| s.sound));

        self.samples.clear();
        whole &= engine.played().read(&mut self.played, &mut self.samples);
        if !whole {
            // The two no longer belong together.
            self.heard = self.mic.tape().reader();
            self.played = engine.played().reader();
            self.judge.lose_track();
            return;
        }
        let newest = self.samples.iter().rfind(|s| s.position.is_finite());
        if let Some(newest) = newest.map(|s| s.position) {
            // Started over: so does the score.
            if newest < 2.0 && self.position > newest + 5.0 {
                self.judge.start_over();
            }
            self.position = newest;
        }
        let vocal = original_vocal(&self.stems, &self.samples);
        self.judge.play(&self.samples, &vocal, shift);
        self.judge.count_full_blocks();
    }
}

/// The original singer at the same moments as `played`; none where the vocal has
/// not been separated or no song was playing.
fn original_vocal(stems: &Stems, played: &[TapeSample]) -> Vec<Option<f32>> {
    let rate = f64::from(stems.rate);
    let frame = |s: &TapeSample| {
        let position = f64::from(s.position);
        position
            .is_finite()
            .then(|| (position * rate).round().max(0.0) as usize)
    };
    let mut vocal = Vec::with_capacity(played.len());
    // In short pieces: a jump within one only costs that piece.
    for piece in played.chunks(1024) {
        let frames = piece.iter().filter_map(frame);
        let (Some(first), Some(last)) = (frames.clone().min(), frames.max()) else {
            vocal.resize(vocal.len() + piece.len(), None);
            continue;
        };
        if last - first > piece.len() * 4 {
            vocal.resize(vocal.len() + piece.len(), None);
            continue;
        }
        stems.with_sound(first, last - first + 1, |_, voice, ahead| {
            vocal.extend(piece.iter().map(|sample| {
                let at = frame(sample)? - first;
                let [l, r] = voice.get(at).filter(|_| at < ahead)?;
                Some((l + r) / 2.0)
            }));
        });
    }
    vocal
}

/// Runs until the program closes. Blocking: needs its own thread.
pub fn score_loop(shared: &Arc<Shared>) {
    let mut session: Option<Session> = None;
    let mut retry_at = Instant::now();
    while !shared.shutdown.is_cancelled() {
        thread::sleep(POLL);
        let wanted = scorable(shared);
        if let Some(open) = &mut session {
            open.listen(&shared.engine);
            shared.scoring.board.lock().unwrap().singing = open.judge.singing();
            let playing = wanted.as_ref().is_some_and(|(id, _)| *id == open.song_id);
            if let Some(error) = open.mic.error() {
                report(shared, Some(error));
                retry_at = Instant::now() + RETRY;
            } else if shared.scoring() {
                let mut ended = || open.ended_at.get_or_insert_with(Instant::now).elapsed();
                if playing || ended() < LAST_ECHO {
                    continue;
                }
                finish(shared, open);
            }
            session = None;
            stop_listening(shared);
            continue;
        }
        let Some((song_id, stems)) = wanted.filter(|_| Instant::now() >= retry_at) else {
            continue;
        };
        match Session::start(song_id.clone(), stems, shared) {
            Ok(started) => {
                session = Some(started);
                let mut board = shared.scoring.board.lock().unwrap();
                board.listening = Some(song_id);
                board.mic_error = None;
            }
            Err(error) => {
                report(shared, Some(error));
                retry_at = Instant::now() + RETRY;
            }
        }
    }
}

/// The song being played, if it can be scored: only songs whose vocal is taken
/// out, or that bring a guide melody, have something to compare with.
fn scorable(shared: &Shared) -> Option<(String, Arc<Stems>)> {
    if !shared.scoring() {
        return None;
    }
    let inner = shared.inner.lock().unwrap();
    let song = inner.current.as_ref()?;
    let stems = song.stems.clone()?;
    if stems.guide() == Some(Guide::Missing) {
        return None;
    }
    // Not while its video is still being opened.
    let snapshot = shared.engine.snapshot();
    (snapshot.has_track && !snapshot.ended).then(|| (song.id.clone(), stems))
}

fn finish(shared: &Shared, session: &mut Session) {
    let mut outcome = session.judge.finish();
    if !session.alive {
        // However much of the song there was: this is what has to be fixed.
        outcome = Outcome::NotHeard;
        report(
            shared,
            Some("ไมค์ไม่มีเสียงเข้าเลย — ตรวจว่าอนุญาตให้แอปใช้ไมค์แล้ว และไมค์ไม่ได้ปิดเสียงอยู่".to_string()),
        );
    }
    let mut board = shared.scoring.board.lock().unwrap();
    if let Some(card) = board.card.as_mut().filter(|c| c.song_id == session.song_id) {
        eprintln!(
            "[score] \"{}\" — {}: {outcome:?}",
            card.title,
            card.singer.as_deref().unwrap_or("-")
        );
        card.outcome = Some(outcome);
        card.since = Instant::now();
    }
}

fn stop_listening(shared: &Shared) {
    let mut board = shared.scoring.board.lock().unwrap();
    board.listening = None;
    board.singing = None;
    // Nobody is going to count these points any more.
    board.card.take_if(|card| card.outcome.is_none());
}

fn report(shared: &Shared, error: Option<String>) {
    if let Some(error) = &error {
        eprintln!("[score] {error}");
    }
    shared.scoring.board.lock().unwrap().mic_error = error;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SongStatus;
    use crate::state::queue::tests::song;
    use tokio::sync::mpsc;

    fn at(position_secs: f64, ended: bool, engine: &EngineHandle) -> EngineSnapshot {
        EngineSnapshot {
            position_secs,
            duration_secs: 200.0,
            ended,
            ..engine.snapshot()
        }
    }

    #[test]
    fn only_songs_sung_to_the_end_get_a_card() {
        let (engine, _host) = crate::audio::init_null_audio(None);
        let shared = Shared::new(
            config::Config::default(),
            engine,
            mpsc::unbounded_channel().0,
        );
        let song = song(1, "a", SongStatus::Ready);
        let end = at(200.0, true, &shared.engine);
        shared.expect_score(&song, &end);
        assert!(shared.score_card().is_none(), "nobody listened");

        let listen = || shared.scoring.board.lock().unwrap().listening = Some(song.id.clone());
        listen();
        shared.expect_score(&song, &at(100.0, false, &shared.engine));
        assert!(shared.score_card().is_none(), "skipped half way");
        shared.expect_score(&song, &at(170.0, false, &shared.engine));
        assert!(shared.score_card().is_some(), "skipped the outro");
        shared.dismiss_score();
        assert!(shared.score_card().is_none());

        // The microphone failed before the points were there.
        shared.expect_score(&song, &end);
        stop_listening(&shared);
        assert!(shared.score_card().is_none());

        listen();
        shared.expect_score(&song, &end);
        {
            let mut board = shared.scoring.board.lock().unwrap();
            board.card.as_mut().unwrap().outcome = Some(Outcome::Points(80));
        }
        stop_listening(&shared);
        assert!(shared.score_card().is_some(), "stays for its time");
        let mut board = shared.scoring.board.lock().unwrap();
        let card = board.card.as_mut().unwrap();
        card.since = Instant::now().checked_sub(Duration::from_secs(10)).unwrap();
        assert!(board.card(15).is_some());
        assert!(board.card(10).is_none(), "then leaves by itself");
        assert!(board.card(0).is_some(), "or waits for someone");
        board.card.as_mut().unwrap().outcome = None;
        assert!(
            board.card(0).is_none(),
            "but not for points that never come"
        );
    }

    #[test]
    fn the_original_vocal_is_found_at_the_played_position() {
        let dir = std::env::temp_dir().join(format!("rustoke-score-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let stems = Stems::new(&dir, 8000);
        stems.push(0, &vec![[0.1, 0.1]; stems.step() * 3]).unwrap();
        stems.finish().unwrap();
        stems.fake(0..1, 0.25);
        stems.load().unwrap();
        let sample = |position| TapeSample {
            sound: 0.0,
            position,
        };
        // Only the first region has its vocal.
        let missing = (stems.step() + 100) as f32 / 8000.0;
        let near = original_vocal(&stems, &[sample(0.5), sample(f32::NAN), sample(0.501)]);
        assert!((near[0].unwrap() - 0.25).abs() < 0.01 && near[2].is_some());
        assert_eq!(near[1], None);
        assert_eq!(original_vocal(&stems, &[sample(missing)]), [None]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
