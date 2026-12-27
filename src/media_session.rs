//! The "Now Playing" session of the operating system: Control Center on macOS,
//! the media flyout on Windows and MPRIS on Linux. Shows the song on stage and
//! takes commands from there, media keys and headsets.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use eframe::CreationContext;
use souvlaki::{
    Error, MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition,
    PlatformConfig, SeekDirection,
};

use crate::audio::EngineSnapshot;
use crate::model::{PlayMode, Song};
use crate::state::Shared;

const POLL: Duration = Duration::from_millis(200);
/// How far the clock shown by the system may be off, in seconds.
const MAX_DRIFT_SECS: f64 = 1.0;
/// macOS advances the clock by itself; elsewhere it only moves when told to.
const SYSTEM_RUNS_CLOCK: bool = cfg!(target_os = "macos");
const CLOCK_INTERVAL: Duration = Duration::from_secs(1);
/// For fast-forward and rewind buttons, which do not say how far to go.
const SEEK_STEP: Duration = Duration::from_secs(10);

/// Keep the session up to date until the program closes. On its own thread,
/// because a minimized window is not drawn.
pub fn start(shared: Arc<Shared>, cc: &CreationContext) {
    let window = window_id(cc);
    let spawned = thread::Builder::new()
        .name("rustoke-media".to_string())
        .spawn(move || {
            if let Err(e) = run(&shared, window) {
                eprintln!("[media] แสดงเพลงใน Now Playing ของระบบไม่ได้: {e:?}");
            }
        });
    if let Err(e) = spawned {
        eprintln!("[media] เริ่มเธรด Now Playing ไม่สำเร็จ: {e}");
    }
}

/// The window's HWND, which Windows ties the session to.
#[cfg(windows)]
fn window_id(cc: &CreationContext) -> Option<isize> {
    use eframe::wgpu::rwh::{HasWindowHandle, RawWindowHandle};
    match cc.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

#[cfg(not(windows))]
fn window_id(_: &CreationContext) -> Option<isize> {
    None
}

fn run(shared: &Arc<Shared>, window: Option<isize>) -> Result<(), Error> {
    if cfg!(windows) && window.is_none() {
        eprintln!("[media] ไม่พบหน้าต่างสำหรับ Now Playing");
        return Ok(());
    }
    let mut session: Option<Session> = None;
    while !shared.shutdown.is_cancelled() {
        with_pool(|| -> Result<(), Error> {
            let Some((song, engine)) = shared.on_stage() else {
                session = None;
                return Ok(());
            };
            let session = match &mut session {
                Some(session) => session,
                none => none.insert(Session::open(shared, window)?),
            };
            session.update(&song, &engine)
        })?;
        thread::sleep(POLL);
    }
    with_pool(|| drop(session));
    Ok(())
}

/// Frees the temporary Objective-C objects made by `f`, which only the main
/// thread does by itself.
fn with_pool<T>(f: impl FnOnce() -> T) -> T {
    #[cfg(target_os = "macos")]
    return objc2::rc::autoreleasepool(|_| f());
    #[cfg(not(target_os = "macos"))]
    f()
}

/// Exists only while there is a song, so that an idle app is not listed.
struct Session {
    controls: MediaControls,
    track: Option<Track>,
    clock: Option<Clock>,
    /// Ends with the session: Windows keeps calling handlers of earlier ones.
    _alive: Arc<()>,
}

impl Session {
    fn open(shared: &Arc<Shared>, window: Option<isize>) -> Result<Self, Error> {
        // Unique, as another copy of the app may be running.
        let dbus_name = format!("rustoke.instance{}", std::process::id());
        let mut controls = MediaControls::new(PlatformConfig {
            display_name: "Rustoke",
            dbus_name: &dbus_name,
            hwnd: window.map(|id| id as *mut _),
        })?;
        let alive = Arc::new(());
        let still_alive = Arc::downgrade(&alive);
        let shared = shared.clone();
        controls.attach(move |event| {
            if still_alive.strong_count() > 0 {
                handle(&shared, event);
            }
        })?;
        Ok(Self {
            controls,
            track: None,
            clock: None,
            _alive: alive,
        })
    }

    /// Publish what changed since the last time.
    fn update(&mut self, song: &Song, engine: &EngineSnapshot) -> Result<(), Error> {
        let track = Track::new(song, engine);
        if self.track.as_ref() != Some(&track) {
            self.controls.set_metadata(MediaMetadata {
                title: Some(&track.title),
                artist: Some(&track.artist),
                album: None,
                cover_url: track.cover_url.as_deref(),
                duration: track.duration,
            })?;
            self.track = Some(track);
            // New metadata resets the clock.
            self.clock = None;
        }
        let clock = Clock {
            playing: engine.playing,
            position_secs: engine.position_secs,
            at: Instant::now(),
        };
        if self
            .clock
            .as_ref()
            .is_none_or(|old| old.is_outdated(&clock))
        {
            let progress = Duration::try_from_secs_f64(clock.position_secs).unwrap_or_default();
            let progress = Some(MediaPosition(progress));
            self.controls.set_playback(if clock.playing {
                MediaPlayback::Playing { progress }
            } else {
                MediaPlayback::Paused { progress }
            })?;
            self.clock = Some(clock);
        }
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.controls.set_metadata(MediaMetadata::default());
        let _ = self.controls.set_playback(MediaPlayback::Stopped);
    }
}

#[derive(Debug, PartialEq)]
struct Track {
    /// The same video may be queued twice in a row.
    song_id: String,
    title: String,
    artist: String,
    cover_url: Option<String>,
    /// In whole seconds, so that rounding is not taken for a change.
    duration: Option<Duration>,
}

impl Track {
    fn new(song: &Song, engine: &EngineSnapshot) -> Self {
        let secs = if engine.has_track {
            Some(engine.duration_secs)
        } else {
            song.duration_secs
        };
        Self {
            song_id: song.id.clone(),
            title: song.title.clone(),
            artist: song.artist.clone(),
            // The largest size that every video has without black bars.
            cover_url: (song.mode != PlayMode::Midi)
                .then(|| format!("https://i.ytimg.com/vi/{}/mqdefault.jpg", song.video_id)),
            duration: secs
                .filter(|secs| *secs > 0.0)
                .map(|secs| Duration::from_secs(secs.round() as u64)),
        }
    }
}

/// Playback as it was at some moment.
struct Clock {
    playing: bool,
    position_secs: f64,
    at: Instant,
}

impl Clock {
    /// Whether the system shows something else than `now` after being told `self`.
    fn is_outdated(&self, now: &Clock) -> bool {
        if self.playing != now.playing {
            return true;
        }
        let elapsed = now.at.duration_since(self.at);
        if self.playing && !SYSTEM_RUNS_CLOCK && elapsed >= CLOCK_INTERVAL {
            return true;
        }
        let advanced = if self.playing {
            elapsed.as_secs_f64()
        } else {
            0.0
        };
        (now.position_secs - self.position_secs - advanced).abs() > MAX_DRIFT_SECS
    }
}

fn handle(shared: &Shared, event: MediaControlEvent) {
    let engine = &shared.engine;
    match event {
        MediaControlEvent::Play => engine.play(),
        MediaControlEvent::Pause | MediaControlEvent::Stop => engine.pause(),
        MediaControlEvent::Toggle => engine.toggle_play(),
        MediaControlEvent::Next => shared.skip_current(),
        MediaControlEvent::Previous => {
            engine.seek(0.0);
            engine.play();
        }
        MediaControlEvent::Seek(direction) => seek_by(shared, direction, SEEK_STEP),
        MediaControlEvent::SeekBy(direction, by) => seek_by(shared, direction, by),
        MediaControlEvent::SetPosition(MediaPosition(position)) => {
            seek_to(shared, position.as_secs_f64());
        }
        _ => {}
    }
}

fn seek_by(shared: &Shared, direction: SeekDirection, by: Duration) {
    let position = shared.engine.snapshot().position_secs;
    let by = by.as_secs_f64();
    seek_to(
        shared,
        match direction {
            SeekDirection::Forward => position + by,
            SeekDirection::Backward => position - by,
        },
    );
}

fn seek_to(shared: &Shared, secs: f64) {
    let duration = shared.engine.snapshot().duration_secs.max(0.0);
    shared.engine.seek(secs.clamp(0.0, duration));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock(playing: bool, position_secs: f64, at: Instant) -> Clock {
        Clock {
            playing,
            position_secs,
            at,
        }
    }

    #[test]
    fn steady_playback_is_not_published_again() {
        let start = Instant::now();
        let later = start + Duration::from_millis(600);
        assert!(!clock(true, 10.0, start).is_outdated(&clock(true, 10.6, later)));
        let later = start + Duration::from_secs(60);
        assert!(!clock(false, 10.0, start).is_outdated(&clock(false, 10.0, later)));
    }

    #[test]
    fn pausing_and_seeking_are_published() {
        let start = Instant::now();
        let later = start + Duration::from_millis(200);
        let old = clock(true, 10.0, start);
        assert!(old.is_outdated(&clock(false, 10.2, later)));
        assert!(old.is_outdated(&clock(true, 90.0, later)));
        assert!(old.is_outdated(&clock(true, 0.0, later)));
        assert!(clock(false, 10.0, start).is_outdated(&clock(false, 50.0, later)));
    }

    #[test]
    fn slower_playback_is_corrected() {
        let start = Instant::now();
        let later = start + Duration::from_secs(3);
        assert!(clock(true, 10.0, start).is_outdated(&clock(true, 11.5, later)));
    }
}
