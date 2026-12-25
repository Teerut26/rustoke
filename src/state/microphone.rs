//! Which microphone hears the singer, and a short test of whether it does.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::Shared;
use crate::audio::{Mic, MicDevice, MicList};
use crate::config;

const POLL: Duration = Duration::from_millis(50);
/// A test nobody stops ends after this long.
const TEST_LIMIT: Duration = Duration::from_secs(15);
/// The settings are closed if they were not drawn for this long.
const WATCH_LINGER: Duration = Duration::from_secs(1);
/// How often to look for microphones that came or went.
const LOOK_INTERVAL: Duration = Duration::from_secs(3);

/// Loudness at the empty and the full end of the meter, in dBFS.
const METER_DB: [f32; 2] = [-60.0, -6.0];
/// Someone speaking near the microphone is louder than this; a quiet room is not.
const VOICE_DB: f32 = -42.0;
/// So long it has to be that loud in all, so that a click is not taken for a voice.
const VOICE_SECS: f32 = 0.3;
/// How far the meter falls in one poll.
const METER_FALL: f32 = 0.06;

/// The best that was heard during a test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hearing {
    /// Pure silence: muted, or the system does not let the program listen.
    #[default]
    Nothing,
    /// It works, but nobody spoke loud enough.
    Quiet,
    Voice,
}

/// The test running now, or what the last one found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MicTest {
    pub running: bool,
    /// Name of the microphone, once it is open.
    pub mic: Option<String>,
    /// 0 to 1.
    pub level: f32,
    pub hearing: Hearing,
    pub error: Option<String>,
}

pub(super) struct Microphone {
    /// `None` leaves it to the program.
    picked: Mutex<Option<MicDevice>>,
    seen: Mutex<Seen>,
    test: Mutex<Test>,
}

/// The microphones, as the settings show them.
#[derive(Default)]
struct Seen {
    list: MicList,
    /// When the settings were last drawn.
    watched: Option<Instant>,
    looking: bool,
    looked: Option<Instant>,
}

#[derive(Default)]
struct Test {
    /// Raised by every start and stop: the thread of an older test then ends.
    number: u64,
    state: MicTest,
}

impl Microphone {
    pub(super) fn new(picked: Option<MicDevice>) -> Self {
        Self {
            picked: Mutex::new(picked),
            seen: Mutex::default(),
            test: Mutex::default(),
        }
    }

    /// Start a new test. Returns its number.
    fn begin(&self) -> u64 {
        let mut test = self.test.lock().unwrap();
        test.number += 1;
        test.state = MicTest {
            running: true,
            ..MicTest::default()
        };
        test.number
    }

    /// Change the state of a test. Returns false if it is not running any more.
    fn update(&self, number: u64, change: impl FnOnce(&mut MicTest)) -> bool {
        let mut test = self.test.lock().unwrap();
        let current = test.number == number && test.state.running;
        if current {
            change(&mut test.state);
        }
        current
    }

    fn is_watched(&self) -> bool {
        let watched = self.seen.lock().unwrap().watched;
        watched.is_some_and(|at| at.elapsed() < WATCH_LINGER)
    }
}

impl Shared {
    /// The microphone the user picked; `None` leaves it to the program.
    pub fn microphone(&self) -> Option<MicDevice> {
        self.microphone.picked.lock().unwrap().clone()
    }

    /// Persist and use this microphone from the next song on. A running test
    /// goes on with it at once.
    pub fn set_microphone(self: &Arc<Self>, device: Option<MicDevice>) -> Result<(), String> {
        config::save_microphone(device.as_ref())?;
        *self.microphone.picked.lock().unwrap() = device;
        self.clear_mic_error();
        if self.mic_test().running {
            self.start_mic_test();
        } else {
            // What it found was about another microphone.
            self.microphone.test.lock().unwrap().state = MicTest::default();
        }
        Ok(())
    }

    pub fn mic_list(&self) -> MicList {
        self.microphone.seen.lock().unwrap().list.clone()
    }

    /// Keep the list of microphones current, and a test going. Called on every
    /// frame that shows them.
    pub fn watch_microphones(self: &Arc<Self>) {
        let mut seen = self.microphone.seen.lock().unwrap();
        seen.watched = Some(Instant::now());
        if seen.looking || seen.looked.is_some_and(|at| at.elapsed() < LOOK_INTERVAL) {
            return;
        }
        // Not on the thread of the window, because it can take a while.
        let shared = self.clone();
        let looking = thread::Builder::new()
            .name("rustoke-mic-list".to_string())
            .spawn(move || {
                let list = MicList::look();
                let mut seen = shared.microphone.seen.lock().unwrap();
                if let Some(list) = list {
                    seen.list = list;
                }
                seen.looking = false;
                seen.looked = Some(Instant::now());
            });
        seen.looking = looking.is_ok();
    }

    pub fn mic_test(&self) -> MicTest {
        self.microphone.test.lock().unwrap().state.clone()
    }

    /// Listen for a moment to see whether the microphone works. Nothing is kept.
    pub fn start_mic_test(self: &Arc<Self>) {
        let number = self.microphone.begin();
        let shared = self.clone();
        let thread = thread::Builder::new()
            .name("rustoke-mic-test".to_string())
            .spawn(move || run_test(&shared, number));
        if let Err(error) = thread {
            self.microphone.update(number, |test| {
                test.running = false;
                test.error = Some(format!("เริ่มทดสอบไมค์ไม่สำเร็จ: {error}"));
            });
        }
    }

    /// End the test, keeping what it found.
    pub fn stop_mic_test(&self) {
        let mut test = self.microphone.test.lock().unwrap();
        test.number += 1;
        test.state.running = false;
    }
}

/// Runs until the test is stopped, takes too long or is not on screen any more.
fn run_test(shared: &Shared, number: u64) {
    let microphone = &shared.microphone;
    let fail = |error: String| {
        eprintln!("[mic] {error}");
        microphone.update(number, |test| {
            test.running = false;
            test.error = Some(error);
        });
    };
    let mic = match Mic::open(shared.microphone().as_ref()) {
        Ok(mic) => mic,
        Err(error) => return fail(error),
    };
    let mut reader = mic.tape().reader();
    let mut ear = Ear::new(mic.rate);
    let mut samples = Vec::new();
    let started = Instant::now();
    if !microphone.update(number, |test| test.mic = Some(mic.name.clone())) {
        return;
    }
    while !shared.shutdown.is_cancelled() {
        thread::sleep(POLL);
        if let Some(error) = mic.error() {
            return fail(error);
        }
        samples.clear();
        mic.tape().read(&mut reader, &mut samples);
        ear.hear(samples.iter().map(|s| s.sound));
        let over = started.elapsed() >= TEST_LIMIT || !microphone.is_watched();
        let current = microphone.update(number, |test| {
            test.level = ear.level;
            test.hearing = ear.hearing;
            test.running = !over;
        });
        if ear.hearing == Hearing::Voice {
            shared.clear_mic_error();
        }
        if over || !current {
            return;
        }
    }
}

/// Judges how loud the sound of the microphone is.
struct Ear {
    rate: u32,
    level: f32,
    hearing: Hearing,
    /// Seconds that were as loud as a voice.
    voice_secs: f32,
}

impl Ear {
    fn new(rate: u32) -> Self {
        Self {
            rate,
            level: 0.0,
            hearing: Hearing::Nothing,
            voice_secs: 0.0,
        }
    }

    /// Take in what was heard since the last poll.
    fn hear(&mut self, sound: impl ExactSizeIterator<Item = f32>) {
        self.level = (self.level - METER_FALL).max(0.0);
        let count = sound.len();
        let (mut sum, mut power) = (0.0, 0.0);
        for sample in sound {
            sum += sample;
            power += sample * sample;
        }
        if power == 0.0 {
            return;
        }
        // Some microphones are never at zero, even in silence.
        let mean = sum / count as f32;
        let db = 10.0 * (power / count as f32 - mean * mean).max(1e-12).log10();
        let [empty, full] = METER_DB;
        self.level = self
            .level
            .max(((db - empty) / (full - empty)).clamp(0.0, 1.0));
        if db > VOICE_DB {
            self.voice_secs += count as f32 / self.rate as f32;
        }
        let heard = if self.voice_secs >= VOICE_SECS {
            Hearing::Voice
        } else {
            Hearing::Quiet
        };
        self.hearing = self.hearing.max(heard);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// Polls of a 220 Hz tone.
    fn hear(ear: &mut Ear, loudness: f32, polls: usize) {
        for _ in 0..polls {
            let tone = (0..RATE as usize / 20).map(|i| {
                let turns = i as f32 / RATE as f32 * 220.0;
                (turns * std::f32::consts::TAU).sin() * loudness
            });
            ear.hear(tone);
        }
    }

    #[test]
    fn silence_a_quiet_room_and_a_voice_are_told_apart() {
        let mut ear = Ear::new(RATE);
        ear.hear(std::iter::empty());
        hear(&mut ear, 0.0, 20);
        assert_eq!((ear.hearing, ear.level), (Hearing::Nothing, 0.0));
        hear(&mut ear, 0.002, 100);
        assert_eq!(ear.hearing, Hearing::Quiet);
        // One knock on the microphone.
        hear(&mut ear, 0.5, 1);
        assert_eq!(ear.hearing, Hearing::Quiet);
        hear(&mut ear, 0.1, 10);
        assert_eq!(ear.hearing, Hearing::Voice);
        assert!(ear.level > 0.5);
        hear(&mut ear, 0.0, 40);
        assert_eq!((ear.hearing, ear.level), (Hearing::Voice, 0.0));
    }

    #[test]
    fn a_constant_offset_is_not_a_voice() {
        let mut ear = Ear::new(RATE);
        for _ in 0..40 {
            ear.hear(std::iter::repeat_n(0.25, 2400));
        }
        assert_eq!((ear.hearing, ear.level), (Hearing::Quiet, 0.0));
    }

    #[test]
    fn an_older_test_cannot_change_a_newer_one() {
        let microphone = Microphone::new(None);
        let old = microphone.begin();
        assert!(microphone.update(old, |test| test.level = 0.5));
        let new = microphone.begin();
        assert!(!microphone.update(old, |test| test.running = false));
        assert!(microphone.update(new, |test| test.running = false));
        assert!(!microphone.update(new, |test| test.level = 0.5), "it ended");
        assert_eq!(microphone.test.lock().unwrap().state, MicTest::default());
    }

    #[test]
    #[ignore = "asks the real system"]
    fn live_microphone_list() {
        println!("{:#?}", MicList::look().unwrap());
    }

    #[test]
    #[ignore = "opens the real microphone"]
    fn live_microphone_hears() {
        let mic = Mic::open(None).unwrap();
        let mut reader = mic.tape().reader();
        thread::sleep(Duration::from_secs(1));
        let mut samples = Vec::new();
        mic.tape().read(&mut reader, &mut samples);
        let mut ear = Ear::new(mic.rate);
        ear.hear(samples.iter().map(|s| s.sound));
        let count = samples.len();
        println!("{}: {count} samples, {:?}", mic.name, ear.hearing);
        assert!(count > 0);
    }
}
