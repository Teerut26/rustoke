//! Listens to the separated vocal of songs, on a thread of its own: what is sung next first,
//! then the songs waiting in the queue. It moves the lines of lyrics to where they are sung,
//! gives times to lyrics that have none, and writes lyrics down for songs without any.
//! Lines that were already shown stay.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use super::Shared;
use super::pipeline::song_log;
use super::queue::{Inner, rr_order};
use crate::installer;
use crate::lyric_sync::{
    Ear, LEAD_SECS, Language, Letter, PAD_SECS, PART_SECS, Phrase, Tongue, WINDOW_SECS, Writer,
    files, guessed, line_times, lines, openthai, place,
};
use crate::model::{Heard, LyricLine, Lyrics, Song};
use crate::sing::{self, Stems};

const POLL: Duration = Duration::from_millis(100);
const RETRY: Duration = Duration::from_secs(20);
/// The recognizer is unloaded after this long without work.
const IDLE: Duration = Duration::from_secs(120);
/// A line this close to being sung does not move any more: the view already glides to it.
const SETTLED_MS: i64 = 700;
/// Smaller moves are not worth it.
const SMALLEST_MS: i64 = 50;
/// How much is listened to at once to tell the language.
const LANGUAGE_SECS: f64 = 30.0;
/// Steps in which a part that is separated already is looked for.
const HOP_SECS: f64 = 2.0;
/// Shorter rests of a song are not listened to.
const REST_SECS: f64 = 0.1;
/// From this many lines on, English is looked at again: other languages sound like nonsense.
const ENOUGH_LINES: usize = 12;

/// What was listened to, and what was heard.
#[derive(Default)]
struct Listened {
    /// In seconds, in order and apart.
    spans: Vec<(f64, f64)>,
    /// In order.
    phrases: Vec<Phrase>,
}

impl Listened {
    fn add(&mut self, (start, end): (f64, f64), phrases: Vec<Phrase>) {
        let at = self.phrases.partition_point(|p| p.start() < start);
        self.phrases.splice(at..at, phrases);
        self.spans.push((start, end));
        self.spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut joined: Vec<(f64, f64)> = Vec::new();
        for &(start, end) in &self.spans {
            match joined.last_mut() {
                Some(last) if start <= last.1 + REST_SECS => last.1 = last.1.max(end),
                _ => joined.push((start, end)),
            }
        }
        self.spans = joined;
    }

    /// The next `most` seconds from `from` on that were not listened to, in a song of
    /// `length`, and whether what follows them was, or is the end.
    fn next(&self, from: f64, length: f64, most: f64) -> Option<((f64, f64), bool)> {
        let mut start = from;
        for &(a, b) in &self.spans {
            if start >= a - REST_SECS && start < b {
                start = b;
            }
        }
        let after = self.spans.iter().map(|span| span.0).find(|a| *a > start);
        let stop = after.unwrap_or(length);
        let end = (start + most).min(stop);
        (end - start > REST_SECS).then_some(((start, end), end == stop))
    }

    fn is_done(&self, length: f64) -> bool {
        self.next(0.0, length, length).is_none()
    }
}

/// What is done with lyrics.
enum Work {
    /// Their lines are moved to where they are sung.
    Move {
        /// By part of the song.
        heard: BTreeMap<usize, Vec<Letter>>,
        /// When each line should start.
        times: Option<Vec<i64>>,
    },
    /// They get times, once all of the song was listened to.
    Time {
        lines: Vec<LyricLine>,
        heard: Listened,
    },
    /// There are none: they are written down.
    Write { heard: Listened },
}

/// What is known about the lyrics of one song.
struct Track {
    /// As the song had them.
    found: Arc<Lyrics>,
    /// As the song has them now, unless somebody picked others.
    shown: Arc<Lyrics>,
    language: Language,
    /// Until when its sound told nothing about the language.
    unclear_until: f64,
    writer: Writer,
    work: Work,
    /// In seconds.
    length: f64,
    logged: bool,
    failed: bool,
}

impl Track {
    fn new(song: &Song, length: f64, writer: Writer) -> Self {
        let lyrics = &song.lyrics;
        let of = |tongue: Option<Tongue>| tongue.map_or(Language::Other, Language::Known);
        let (language, work) = if !lyrics.synced.is_empty() {
            let (heard, times) = (BTreeMap::new(), None);
            (of(Tongue::of(lyrics)), Work::Move { heard, times })
        } else if lyrics.is_empty() {
            let heard = Listened::default();
            let language = Language::of_names(&[&song.title, &song.artist]);
            (language, Work::Write { heard })
        } else {
            let lines = guessed(&texts(lyrics), length);
            let heard = Listened::default();
            (of(Tongue::of(lyrics)), Work::Time { lines, heard })
        };
        Self {
            found: lyrics.clone(),
            shown: lyrics.clone(),
            language,
            unclear_until: 0.0,
            writer,
            work,
            length,
            logged: false,
            failed: false,
        }
    }

    fn moves(&self) -> bool {
        matches!(self.work, Work::Move { .. })
    }

    /// Use `writer` from now on. Returns whether what is written has to be written again.
    fn write_with(&mut self, writer: Writer) -> bool {
        let other = self.writer != writer;
        self.writer = writer;
        let thai = self.language == Language::Known(Tongue::Thai);
        other && thai && matches!(self.work, Work::Write { .. })
    }

    /// Nothing will come of it.
    fn is_hopeless(&self) -> bool {
        self.failed || self.language == Language::Other
    }

    /// What to listen to next from `from` on.
    fn next(&self, from: f64) -> Option<Task> {
        let tongue = match self.language {
            _ if self.failed => return None,
            Language::Other => return None,
            Language::Known(tongue) => tongue,
            Language::Unclear => {
                let start = self.unclear_until.max(from);
                let end = (start + LANGUAGE_SECS).min(self.length);
                return (end - start > REST_SECS).then_some(Task::Language(start, end));
            }
        };
        match &self.work {
            Work::Move { heard, .. } => {
                let parts = (self.length / PART_SECS).ceil() as usize;
                let mut parts = (from / PART_SECS) as usize..parts;
                let part = parts.find(|part| !heard.contains_key(part))?;
                Some(Task::Part(tongue, part))
            }
            Work::Time { heard, .. } | Work::Write { heard } => {
                let writes = matches!(self.work, Work::Write { .. });
                let by = match (tongue, self.writer) {
                    (Tongue::Thai, Writer::OpenThai) if writes => By::OpenThai,
                    _ => By::TinyAsr(tongue),
                };
                let (span, last) = heard.next(from, self.length, WINDOW_SECS)?;
                Some(Task::Phrases(by, span, last))
            }
        }
    }

    /// Work out the times again with what was heard in `part`.
    fn add_part(&mut self, part: usize, letters: Vec<Letter>) {
        let Work::Move { heard, times } = &mut self.work else {
            return;
        };
        heard.insert(part, letters);
        let letters: Vec<Letter> = heard.values().flatten().copied().collect();
        let listened = |at: f64| heard.contains_key(&((at.max(0.0) / PART_SECS) as usize));
        *times = line_times(&self.found.synced, &letters, listened);
    }

    fn add_phrases(&mut self, span: (f64, f64), phrases: Vec<Phrase>) {
        match &mut self.work {
            Work::Time { heard, .. } => heard.add(span, phrases),
            Work::Write { heard } => {
                heard.add(span, phrases);
                let (synced, plain) = (lines(&heard.phrases), None);
                let lyrics = Lyrics { synced, plain };
                let english = self.language == Language::Known(Tongue::English);
                if english && lyrics.synced.len() >= ENOUGH_LINES {
                    let still = Tongue::of(&lyrics) == Some(Tongue::English);
                    self.language = if still {
                        self.language
                    } else {
                        Language::Other
                    };
                }
            }
            Work::Move { .. } => {}
        }
    }

    /// The lyrics made of what was heard, for songs that had none or no times.
    fn made(&self) -> Option<(Lyrics, Heard)> {
        match &self.work {
            Work::Move { .. } => None,
            Work::Time { heard, .. } => {
                if !heard.is_done(self.length) {
                    return None;
                }
                let letters: Vec<Letter> = heard.phrases.iter().flat_map(Phrase::letters).collect();
                let texts = texts(&self.found);
                let times = place(&texts, &letters)?;
                let line = |(at, text): (&i64, &&str)| LyricLine::new(*at, *text);
                let synced = times.iter().zip(&texts).map(line).collect();
                let plain = self.found.plain.clone();
                Some((Lyrics { synced, plain }, Heard::Timed))
            }
            Work::Write { heard } => {
                let (synced, plain) = (lines(&heard.phrases), None);
                let state = if heard.is_done(self.length) {
                    Heard::Written
                } else {
                    Heard::Writing
                };
                Some((Lyrics { synced, plain }, state))
            }
        }
    }
}

/// The lines of lyrics without times that are sung.
fn texts(lyrics: &Lyrics) -> Vec<&str> {
    let plain = lyrics.plain.as_deref().unwrap_or("");
    let lines = plain.lines().map(str::trim);
    // Not "[Chorus]" and the like.
    let is_sung = |line: &&str| !line.is_empty() && !(line.starts_with('[') && line.ends_with(']'));
    lines.filter(is_sung).collect()
}

/// Put the lyrics made of what was just heard in `song`.
fn show_made(song: &mut Song, track: &mut Track) {
    if !Arc::ptr_eq(&song.lyrics, &track.shown) {
        return;
    }
    if track.is_hopeless() {
        song.lyrics = track.found.clone();
        track.shown = song.lyrics.clone();
        song.lyrics_heard = None;
        return;
    }
    let Some((lyrics, heard)) = track.made() else {
        return;
    };
    let nothing = lyrics.is_empty() && heard == Heard::Written;
    song.lyrics_heard = (!nothing).then_some(heard);
    track.shown = Arc::new(lyrics);
    song.lyrics = track.shown.clone();
    if heard != Heard::Writing {
        // The lines are others now.
        song.translation = song.translation.take().filter(|_| heard == Heard::Timed);
        let lines = song.lyrics.synced.len();
        song_log(
            &song.id,
            match heard {
                Heard::Timed => format!("✓ ใส่เวลาเนื้อเพลงตามเสียงร้อง ({lines} บรรทัด)"),
                _ => format!("✓ ทำเนื้อเพลงจากเสียงร้อง ({lines} บรรทัด)"),
            },
        );
    }
}

/// Write the lyrics of `song` again from nothing.
fn start_over(song: &mut Song, track: &mut Track) {
    if !Arc::ptr_eq(&song.lyrics, &track.shown) {
        return;
    }
    let heard = Listened::default();
    track.work = Work::Write { heard };
    track.failed = false;
    track.shown = track.found.clone();
    song.lyrics = track.found.clone();
    song.lyrics_heard = Some(Heard::Writing);
    song.translation = None;
}

/// `shown` with its lines at `times`, or `None` if that changes nothing. `now_ms`: the time
/// in the lyrics while the song plays. Lines shown by then stay, and none moves into the past.
fn retimed(shown: &Lyrics, times: &[i64], now_ms: Option<i64>) -> Option<Lyrics> {
    let settled = now_ms.map_or(i64::MIN, |now| now + SETTLED_MS);
    let mut lyrics = shown.clone();
    let (mut before, mut moved) = (i64::MIN, false);
    for (line, time) in lyrics.synced.iter_mut().zip(times) {
        if line.t_ms > settled {
            let time = (*time).max(settled).max(before);
            if (time - line.t_ms).abs() >= SMALLEST_MS {
                line.t_ms = time;
                moved = true;
            }
            line.t_ms = line.t_ms.max(before);
        }
        before = line.t_ms;
    }
    moved.then_some(lyrics)
}

/// How far the line that moved most is from where it was.
fn largest_move(found: &Lyrics, shown: &Lyrics) -> Option<i64> {
    let lines = found.synced.iter().zip(&shown.synced);
    let moves = lines.map(|(a, b)| b.t_ms - a.t_ms);
    moves.max_by_key(|ms| ms.abs()).filter(|ms| *ms != 0)
}

/// Put the lyrics of `song` at the times found. Returns whether any line moved.
fn apply(song: &mut Song, track: &mut Track, position_secs: Option<f64>) -> bool {
    let Work::Move {
        times: Some(times), ..
    } = &track.work
    else {
        return false;
    };
    if !Arc::ptr_eq(&song.lyrics, &track.shown) {
        return false;
    }
    let position = position_secs.map(|secs| (secs * 1000.0) as i64);
    let now = position.map(|now| now - song.lyrics_offset_ms);
    let Some(mut lyrics) = retimed(&track.shown, times, now) else {
        return false;
    };
    // Moved by hand before: that was for the old times. What is on screen stays there.
    let first_time = Arc::ptr_eq(&track.shown, &track.found);
    if first_time && song.lyrics_offset_ms != 0 {
        let mut by_hand = Lyrics::clone(&track.shown);
        for line in &mut by_hand.synced {
            line.t_ms += song.lyrics_offset_ms;
        }
        song.lyrics_offset_ms = 0;
        lyrics = retimed(&by_hand, times, position).unwrap_or(by_hand);
    }
    track.shown = Arc::new(lyrics);
    song.lyrics = track.shown.clone();
    song.lyrics_heard = largest_move(&track.found, &track.shown).map(Heard::Moved);
    true
}

/// What the host wants done.
#[derive(Clone, Copy, PartialEq)]
struct Wanted {
    moving: bool,
    writing: bool,
    writer: Writer,
}

/// How long `song` is, if its lyrics can be worked on: its vocal is separated, and no
/// lyrics are being looked up.
fn length(song: &Song, wanted: Wanted) -> Option<f64> {
    let wanted = if song.lyrics.synced.is_empty() {
        wanted.writing && !song.lyrics_loading
    } else {
        wanted.moving
    };
    let stems = song.stems.as_ref().filter(|s| s.guide().is_none())?;
    (wanted && !song.mode.is_video()).then(|| stems.duration_secs())
}

/// Forget songs that are gone and start over where the lyrics were replaced.
fn follow(inner: &mut Inner, tracks: &mut HashMap<String, Track>, wanted: Wanted) {
    let songs = || inner.current.iter().chain(&inner.pending);
    tracks.retain(|id, _| songs().any(|song| song.id == *id));
    for song in inner.current.iter_mut().chain(&mut inner.pending) {
        let known = tracks.get_mut(&song.id);
        if let Some(track) = known
            && Arc::ptr_eq(&track.shown, &song.lyrics)
        {
            // More of it may have been downloaded.
            if let Some(stems) = &song.stems {
                track.length = stems.duration_secs();
            }
            continue;
        }
        tracks.remove(&song.id);
        let Some(length) = length(song, wanted) else {
            continue;
        };
        let track = Track::new(song, length, wanted.writer);
        if matches!(track.work, Work::Write { .. }) && !track.is_hopeless() {
            song.lyrics_heard = Some(Heard::Writing);
        }
        tracks.insert(song.id.clone(), track);
    }
}

/// What listens.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    TinyAsr(Tongue),
    OpenThai,
}

/// Something to listen to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Task {
    Part(Tongue, usize),
    /// From one second to another, and whether the next was listened to or is the end.
    Phrases(By, (f64, f64), bool),
    Language(f64, f64),
}

impl Task {
    /// What has to listen, or `None` for what tells languages apart.
    fn by(self) -> Option<By> {
        match self {
            Task::Part(tongue, _) => Some(By::TinyAsr(tongue)),
            Task::Phrases(by, ..) => Some(by),
            Task::Language(..) => None,
        }
    }

    /// Half of it, for when separating the vocal is hardly ahead of the song.
    fn half(self) -> Option<Self> {
        let middle = |start: f64, end: f64| (start + end) / 2.0;
        match self {
            Task::Part(..) => None,
            Task::Phrases(by, (start, end), _) => {
                let span = (start, middle(start, end));
                Some(Task::Phrases(by, span, false))
            }
            Task::Language(start, end) => Some(Task::Language(start, middle(start, end))),
        }
    }

    /// The vocal it needs.
    fn span(self) -> (f64, f64) {
        match self {
            Task::Part(_, part) => {
                let start = part as f64 * PART_SECS;
                (start - PAD_SECS, start + PART_SECS + PAD_SECS)
            }
            Task::Phrases(_, (start, end), _) => (start - LEAD_SECS, end),
            Task::Language(start, end) => (start, end),
        }
    }
}

enum Found {
    Letters(Vec<Letter>),
    Phrases(Vec<Phrase>, f64),
    Language(Language),
}

struct Job {
    song_id: String,
    task: Task,
    stems: Arc<Stems>,
    vocal: Result<Vec<f32>, String>,
    /// What is probably sung.
    lines: Arc<Vec<LyricLine>>,
}

/// The recognizers, each loaded once it is needed.
#[derive(Default)]
struct Ears {
    tiny: Option<Ear>,
    openthai: Option<openthai::Worker>,
}

impl Ears {
    /// Have what `by` needs loaded. Files that it cannot be loaded from are deleted.
    fn load(&mut self, by: Option<By>) -> Result<(), String> {
        match by {
            Some(By::TinyAsr(tongue)) => {
                if self.tiny.as_ref().is_none_or(|ear| ear.tongue != tongue) {
                    self.tiny = None;
                    let ear = Ear::load(tongue);
                    self.tiny = Some(ear.inspect_err(|_| files::remove(Some(tongue)))?);
                }
            }
            Some(By::OpenThai) if self.openthai.is_none() => {
                let worker = openthai::Worker::start();
                self.openthai = Some(worker.inspect_err(|_| {
                    installer::remove_damaged(files::openthai_plan());
                })?);
            }
            Some(By::OpenThai) | None => {}
        }
        Ok(())
    }
}

fn installed(by: Option<By>) -> bool {
    match by {
        Some(By::OpenThai) => files::openthai_installed(),
        Some(By::TinyAsr(tongue)) => files::installed(Some(tongue)),
        None => files::installed(None),
    }
}

async fn install(shared: &Shared, by: Option<By>) -> Result<(), String> {
    let tongue = match by {
        Some(By::OpenThai) => {
            return installer::ensure_openthai_ready(shared, &shared.shutdown).await;
        }
        Some(By::TinyAsr(tongue)) => Some(tongue),
        None => None,
    };
    installer::ensure_lyric_sync_ready(shared, tongue, &shared.shutdown).await
}

impl Job {
    /// `ears` have what the task needs.
    fn run(self, ears: &mut Ears) -> Result<Found, String> {
        let (vocal, rate) = (self.vocal?, self.stems.rate);
        if let (Task::Phrases(By::OpenThai, span, last), Some(worker)) =
            (self.task, &mut ears.openthai)
        {
            let heard = worker.phrases(span, last, rate, &vocal);
            let (phrases, end) = heard.inspect_err(|_| ears.openthai = None)?;
            return Ok(Found::Phrases(phrases, end));
        }
        match (self.task, &ears.tiny) {
            (Task::Part(_, part), Some(ear)) => {
                let letters = ear.hear(part, rate, &vocal, &self.lines)?;
                Ok(Found::Letters(letters))
            }
            (Task::Phrases(_, span, last), Some(ear)) => {
                let (phrases, end) = ear.phrases(span, last, rate, &vocal, &self.lines)?;
                Ok(Found::Phrases(phrases, end))
            }
            _ => Language::of_sound(rate, &vocal).map(Found::Language),
        }
    }
}

/// The songs to listen to in order, each with the second to start from.
fn order(inner: &Inner, position_secs: f64) -> Vec<(&Song, f64)> {
    let current = inner.current.as_ref();
    let waiting = rr_order(inner);
    current
        .map(|song| (song, position_secs.max(0.0)))
        .into_iter()
        .chain(waiting.into_iter().map(|song| (song, 0.0)))
        // For when somebody goes back.
        .chain(current.map(|song| (song, 0.0)))
        .collect()
}

/// What to listen to next, if its vocal is there.
fn next_job(songs: &[(Song, f64)], tracks: &HashMap<String, Track>) -> Option<Job> {
    songs.iter().find_map(|(song, from)| {
        let (track, stems) = (tracks.get(&song.id)?, song.stems.as_ref()?);
        let mut from = *from;
        // When the vocal is late, what is played now is left out and parts further on are made.
        loop {
            let task = track.next(from)?;
            let ready = [Some(task), task.half()].into_iter().flatten();
            let ready = ready.filter_map(|task| {
                let (start, end) = task.span();
                Some((task, stems.vocal(start, end)?))
            });
            if let Some((task, vocal)) = { ready }.next() {
                let lines = match &track.work {
                    Work::Move { .. } => track.found.synced.clone(),
                    Work::Time { lines, .. } => lines.clone(),
                    Work::Write { .. } => Vec::new(),
                };
                return Some(Job {
                    song_id: song.id.clone(),
                    task,
                    stems: stems.clone(),
                    vocal,
                    lines: Arc::new(lines),
                });
            }
            from = match task {
                Task::Part(_, part) => (part + 1) as f64 * PART_SECS,
                Task::Phrases(_, (start, _), _) | Task::Language(start, _) => start + HOP_SECS,
            };
        }
    })
}

impl Shared {
    /// Move the lines of every song to the times found so far.
    fn apply_lyric_times(&self, tracks: &mut HashMap<String, Track>) {
        let now = self.engine.snapshot();
        let mut guard = self.inner.lock().unwrap();
        let inner = &mut *guard;
        let position = now.has_track.then_some(now.position_secs);
        let current = inner.current.iter_mut().map(|song| (song, position));
        let waiting = inner.pending.iter_mut().map(|song| (song, None));
        for (song, position) in current.chain(waiting) {
            let Some(track) = tracks.get_mut(&song.id) else {
                continue;
            };
            if apply(song, track, position) && !track.logged {
                track.logged = true;
                let most = match song.lyrics_heard {
                    Some(Heard::Moved(most)) => most as f64 / 1000.0,
                    _ => 0.0,
                };
                song_log(
                    &song.id,
                    format!("✓ ปรับเวลาเนื้อเพลงตามเสียงร้อง (มากสุด {most:+.1} วิ)"),
                );
            }
        }
    }

    /// Write lyrics again that another writer made.
    fn change_lyric_writer(&self, tracks: &mut HashMap<String, Track>, writer: Writer) {
        for (id, track) in tracks {
            if track.write_with(writer) {
                self.change_song(id, |song| start_over(song, track));
            }
        }
    }

    /// Give songs the lyrics back as they were found, where that is not wanted any more.
    fn undo_lyrics(&self, tracks: &mut HashMap<String, Track>, wanted: Wanted) {
        let unwanted = |track: &Track| {
            !(if track.moves() {
                wanted.moving
            } else {
                wanted.writing
            })
        };
        for (id, track) in tracks.extract_if(|_, track| unwanted(track)) {
            self.change_song(&id, |song| {
                if Arc::ptr_eq(&song.lyrics, &track.shown) {
                    song.lyrics = track.found;
                    song.lyrics_heard = None;
                }
            });
        }
    }
}

/// Runs until the program closes. Blocking: needs its own thread.
pub fn lyric_sync_loop(shared: &Arc<Shared>, runtime: &tokio::runtime::Handle) {
    let mut ears = Ears::default();
    let mut tracks: HashMap<String, Track> = HashMap::new();
    let mut last_used = Instant::now();
    while !shared.shutdown.is_cancelled() {
        let wanted = Wanted {
            moving: shared.lyric_sync(),
            writing: shared.lyric_writing(),
            writer: if sing::files::supported() {
                shared.lyric_writer()
            } else {
                Writer::TinyAsr
            },
        };
        shared.undo_lyrics(&mut tracks, wanted);
        shared.change_lyric_writer(&mut tracks, wanted.writer);
        if !wanted.writing || wanted.writer != Writer::OpenThai {
            ears.openthai = None;
        }
        if !wanted.moving && !wanted.writing {
            ears.tiny = None;
            thread::sleep(POLL);
            continue;
        }
        let songs: Vec<(Song, f64)> = {
            let position = shared.engine.snapshot().position_secs;
            let mut inner = shared.inner.lock().unwrap();
            follow(&mut inner, &mut tracks, wanted);
            let songs = order(&inner, position).into_iter();
            songs.map(|(song, from)| (song.clone(), from)).collect()
        };
        // Also without news: somebody may have gone back to lines that had settled.
        shared.apply_lyric_times(&mut tracks);
        let Some(job) = next_job(&songs, &tracks) else {
            if last_used.elapsed() > IDLE {
                ears = Ears::default();
            }
            thread::sleep(POLL);
            continue;
        };
        last_used = Instant::now();
        let by = job.task.by();
        if !installed(by) {
            if let Err(e) = runtime.block_on(install(shared, by)) {
                eprintln!("[lyric-sync] เตรียมตัวฟังเสียงร้องไม่สำเร็จ: {e}");
                wait_after_failure(shared);
            }
            continue;
        }
        if let Err(e) = ears.load(by) {
            eprintln!("[lyric-sync] เปิดตัวฟังเสียงร้องไม่สำเร็จ: {e}");
            wait_after_failure(shared);
            continue;
        }
        let (song_id, task) = (job.song_id.clone(), job.task);
        let found = job.run(&mut ears);
        let Some(track) = tracks.get_mut(&song_id) else {
            continue;
        };
        match (found, task) {
            (Ok(Found::Letters(letters)), Task::Part(_, part)) => track.add_part(part, letters),
            (Ok(Found::Phrases(phrases, end)), Task::Phrases(_, (start, _), _)) => {
                track.add_phrases((start, end), phrases);
            }
            (Ok(Found::Language(language)), Task::Language(_, end)) => {
                track.language = language;
                track.unclear_until = end;
                // Nobody sings.
                if language == Language::Unclear && track.next(0.0).is_none() {
                    track.language = Language::Other;
                }
            }
            (Ok(_), _) => {}
            (Err(e), _) => {
                track.failed = true;
                // Files of a song that was removed are gone.
                if shared.has_song(&song_id) {
                    song_log(&song_id, format!("✗ ฟังเสียงร้องไม่สำเร็จ: {e}"));
                }
            }
        }
        if !track.moves() {
            shared.change_song(&song_id, |song| show_made(song, track));
        }
    }
}

fn wait_after_failure(shared: &Shared) {
    let started = Instant::now();
    while started.elapsed() < RETRY && !shared.shutdown.is_cancelled() {
        thread::sleep(POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::super::queue::tests::song;
    use std::path::PathBuf;

    use super::*;
    use crate::lyric_sync::Word;
    use crate::model::{LyricLine, SongStatus};
    use crate::sing::stems::test_song;

    const ALL: Wanted = Wanted {
        moving: true,
        writing: true,
        writer: Writer::TinyAsr,
    };

    fn lyrics(times: &[i64]) -> Arc<Lyrics> {
        let line = |t: &i64| LyricLine::new(*t, "look at the stars for you");
        Arc::new(Lyrics {
            synced: times.iter().map(line).collect(),
            plain: None,
        })
    }

    fn times(lyrics: &Lyrics) -> Vec<i64> {
        lyrics.synced.iter().map(|line| line.t_ms).collect()
    }

    #[test]
    fn lines_already_shown_stay_and_the_rest_moves() {
        let shown = lyrics(&[1000, 5000, 9000, 13_000]);
        let moved = |wanted: &[i64], now| retimed(&shown, wanted, now).map(|l| times(&l));
        let later = [3000, 7000, 11_000, 15_000];
        assert_eq!(moved(&later, None).unwrap(), later);
        assert_eq!(
            moved(&later, Some(5100)).unwrap(),
            [1000, 5000, 11_000, 15_000]
        );
        // Sung already: shown next, not in the past.
        assert_eq!(
            moved(&[0, 1000, 5000, 9000], Some(5100)).unwrap(),
            [1000, 5000, 5800, 9000]
        );
        assert_eq!(moved(&[1000, 5000, 9000, 13_020], None), None);
        assert_eq!(moved(&later, Some(14_000)), None);
    }

    #[test]
    fn a_shift_by_hand_from_before_is_replaced_without_a_jump() {
        let mut song = song(1, "a", SongStatus::Ready);
        song.lyrics = lyrics(&[1000, 5000, 9000]);
        song.lyrics_offset_ms = 1500;
        let mut track = Track::new(&song, 20.0, Writer::TinyAsr);
        assert!(!apply(&mut song, &mut track, Some(3.0)));
        assert_eq!(song.lyrics_heard, None);
        track.work = Work::Move {
            heard: BTreeMap::new(),
            times: Some(vec![3000, 7000, 11_000]),
        };
        // The first line is on screen at 2.5 s.
        assert!(apply(&mut song, &mut track, Some(3.0)));
        assert_eq!(song.lyrics_offset_ms, 0);
        assert_eq!(times(&song.lyrics), [2500, 7000, 11_000]);
        assert_eq!(song.lyrics_heard, Some(Heard::Moved(2000)));
        // A later one is kept on top.
        song.lyrics_offset_ms = -500;
        assert!(!apply(&mut song, &mut track, Some(3.0)));
        assert_eq!(song.lyrics_offset_ms, -500);
        // Going back frees the lines that had settled.
        assert!(apply(&mut song, &mut track, Some(0.0)));
        assert_eq!(times(&song.lyrics), [3000, 7000, 11_000]);
        // Lyrics picked by hand are not touched until they were listened to.
        song.lyrics = lyrics(&[1000, 5000, 9000]);
        assert!(!apply(&mut song, &mut track, None));
    }

    #[test]
    fn what_is_sung_next_is_listened_to_first() {
        let (mut inner, mut dirs) = (Inner::default(), Vec::new());
        let mut ready = |seq| {
            let (stems, dir) = test_song(36.0);
            dirs.push(dir);
            let mut song = song(seq, "a", SongStatus::Ready);
            song.stems = Some(Arc::new(stems));
            song.lyrics = lyrics(&[1000, 5000]);
            song
        };
        inner.current = Some(ready(1));
        inner.pending = vec![ready(2)];
        let mut tracks = HashMap::new();
        follow(&mut inner, &mut tracks, ALL);
        let mut next = |inner: &Inner| {
            let songs = order(inner, 13.0).into_iter();
            let songs: Vec<_> = songs.map(|(song, from)| (song.clone(), from)).collect();
            let job = next_job(&songs, &tracks)?;
            let Task::Part(_, part) = job.task else {
                panic!("{:?}", job.task);
            };
            tracks.get_mut(&job.song_id)?.add_part(part, Vec::new());
            Some((job.song_id, part))
        };
        // Nothing is separated yet.
        assert_eq!(next(&inner), None);
        for song in inner.current.iter().chain(&inner.pending) {
            let stems = song.stems.as_ref().unwrap();
            let regions = stems.length().frames.div_ceil(stems.step());
            stems.fake(0..regions, 0.1);
        }
        let order: Vec<_> = std::iter::from_fn(|| next(&inner)).collect();
        let wanted = [("id-1", 1), ("id-1", 2), ("id-2", 0), ("id-2", 1)];
        let wanted = wanted.iter().chain(&[("id-2", 2), ("id-1", 0)]);
        let wanted: Vec<_> = wanted.map(|(id, part)| (id.to_string(), *part)).collect();
        assert_eq!(order, wanted);

        // Other lyrics are listened to anew; songs that are gone are forgotten.
        inner.current.as_mut().unwrap().lyrics = lyrics(&[2000]);
        inner.pending.clear();
        follow(&mut inner, &mut tracks, ALL);
        assert_eq!(tracks.len(), 1);
        assert!(matches!(&tracks["id-1"].work, Work::Move { heard, .. } if heard.is_empty()));
        for dir in dirs {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    fn phrase(start: f64, text: &str) -> Phrase {
        let words = vec![Word {
            text: text.into(),
            start,
            end: start + 2.0,
            join: false,
        }];
        Phrase { words }
    }

    /// A playing song of 60 s with these lyrics.
    fn playing(lyrics: Lyrics) -> (Inner, HashMap<String, Track>, PathBuf) {
        let (stems, dir) = test_song(60.0);
        let mut song = song(1, "a", SongStatus::Ready);
        song.title = "เพลง".into();
        song.stems = Some(Arc::new(stems));
        song.lyrics = Arc::new(lyrics);
        let inner = Inner {
            current: Some(song),
            ..Inner::default()
        };
        (inner, HashMap::new(), dir)
    }

    #[test]
    fn a_song_without_lyrics_gets_what_is_heard() {
        let (mut inner, mut tracks, dir) = playing(Lyrics::default());
        // They may still be found.
        inner.current.as_mut().unwrap().lyrics_loading = true;
        follow(&mut inner, &mut tracks, ALL);
        assert!(tracks.is_empty());
        inner.current.as_mut().unwrap().lyrics_loading = false;
        let off = Wanted {
            writing: false,
            ..ALL
        };
        follow(&mut inner, &mut tracks, off);
        assert!(tracks.is_empty());
        follow(&mut inner, &mut tracks, ALL);
        let track = tracks.get_mut("id-1").unwrap();
        let song = inner.current.as_mut().unwrap();
        assert_eq!(song.lyrics_heard, Some(Heard::Writing));

        // From where it plays, then the start.
        let thai = By::TinyAsr(Tongue::Thai);
        assert_eq!(
            track.next(30.0),
            Some(Task::Phrases(thai, (30.0, 50.0), false))
        );
        track.add_phrases((30.0, 45.0), vec![phrase(31.0, "สอง")]);
        show_made(song, track);
        assert_eq!(times(&song.lyrics), [31_000]);
        assert_eq!(
            track.next(30.0),
            Some(Task::Phrases(thai, (45.0, 60.0), true))
        );
        track.add_phrases((45.0, 60.0), vec![phrase(50.0, "สาม")]);
        assert_eq!(track.next(30.0), None);
        assert_eq!(
            track.next(0.0),
            Some(Task::Phrases(thai, (0.0, 20.0), false))
        );
        track.add_phrases((0.0, 20.0), vec![phrase(5.0, "หนึ่ง")]);
        assert_eq!(
            track.next(0.0),
            Some(Task::Phrases(thai, (20.0, 30.0), true))
        );
        show_made(song, track);
        assert_eq!(song.lyrics_heard, Some(Heard::Writing));
        track.add_phrases((20.0, 30.0), Vec::new());
        show_made(song, track);
        assert_eq!(times(&song.lyrics), [5000, 31_000, 50_000]);
        assert_eq!(song.lyrics_heard, Some(Heard::Written));
        assert_eq!(track.next(0.0), None);

        // Lyrics somebody picked stay.
        song.lyrics = lyrics(&[1000]);
        show_made(song, track);
        assert_eq!(times(&song.lyrics), [1000]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn another_writer_starts_thai_lyrics_over() {
        let openthai = Wanted {
            writer: Writer::OpenThai,
            ..ALL
        };
        let (mut inner, mut tracks, dir) = playing(Lyrics::default());
        follow(&mut inner, &mut tracks, openthai);
        let track = tracks.get_mut("id-1").unwrap();
        let song = inner.current.as_mut().unwrap();
        let all = Some(Task::Phrases(By::OpenThai, (0.0, 20.0), false));
        assert_eq!(track.next(0.0), all);
        track.add_phrases((0.0, 60.0), vec![phrase(5.0, "หนึ่ง")]);
        show_made(song, track);
        assert_eq!(song.lyrics_heard, Some(Heard::Written));
        // The same one changes nothing.
        assert!(!track.write_with(Writer::OpenThai));
        assert!(track.write_with(Writer::TinyAsr));
        start_over(song, track);
        assert!(song.lyrics.is_empty());
        assert_eq!(song.lyrics_heard, Some(Heard::Writing));
        let thai = By::TinyAsr(Tongue::Thai);
        let all = Some(Task::Phrases(thai, (0.0, 20.0), false));
        assert_eq!(track.next(0.0), all);

        // Lyrics somebody picked stay.
        song.lyrics = lyrics(&[1000]);
        start_over(song, track);
        assert_eq!(times(&song.lyrics), [1000]);

        // English is always written by the same one.
        track.language = Language::Known(Tongue::English);
        assert!(!track.write_with(Writer::OpenThai));
        let english = By::TinyAsr(Tongue::English);
        let all = Some(Task::Phrases(english, (0.0, 20.0), false));
        assert_eq!(track.next(0.0), all);
        std::fs::remove_dir_all(dir).unwrap();

        // So is giving times to lyrics that are known.
        let (mut inner, mut tracks, dir) = playing(Lyrics {
            synced: Vec::new(),
            plain: Some("ลมอ่อนพัดโชยมา".into()),
        });
        follow(&mut inner, &mut tracks, openthai);
        let all = Some(Task::Phrases(thai, (0.0, 20.0), false));
        assert_eq!(tracks["id-1"].next(0.0), all);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn less_is_listened_to_while_little_is_separated() {
        let (mut inner, mut tracks, dir) = playing(Lyrics::default());
        follow(&mut inner, &mut tracks, ALL);
        let song = inner.current.clone().unwrap();
        let stems = song.stems.clone().unwrap();
        let songs = [(song, 0.0)];
        let task = || next_job(&songs, &tracks).map(|job| job.task);
        assert_eq!(task(), None);
        let regions = |secs: f64| (secs * f64::from(stems.rate)) as usize / stems.step() + 1;
        stems.fake(0..regions(10.0), 0.1);
        let thai = By::TinyAsr(Tongue::Thai);
        assert_eq!(task(), Some(Task::Phrases(thai, (0.0, 10.0), false)));
        stems.fake(0..regions(20.0), 0.1);
        assert_eq!(task(), Some(Task::Phrases(thai, (0.0, 20.0), false)));
        std::fs::remove_dir_all(dir).unwrap();

        // Separating is late: it goes on further ahead.
        let (mut inner, mut tracks, dir) = playing(Lyrics::default());
        follow(&mut inner, &mut tracks, ALL);
        let song = inner.current.clone().unwrap();
        song.stems
            .as_ref()
            .unwrap()
            .fake(regions(25.0)..regions(50.0), 0.1);
        let job = next_job(&[(song, 10.0)], &tracks).unwrap();
        let (start, end) = job.task.span();
        assert!((25.0..30.0).contains(&start) && end < 52.0, "{start} {end}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn songs_in_other_languages_and_without_singing_stay_as_they_are() {
        let (mut inner, mut tracks, dir) = playing(Lyrics::default());
        inner.current.as_mut().unwrap().title = "夜に駆ける".into();
        follow(&mut inner, &mut tracks, ALL);
        assert_eq!(tracks["id-1"].next(0.0), None);
        assert_eq!(inner.current.as_ref().unwrap().lyrics_heard, None);

        // Latin letters say nothing: its sound has to. Then it turns out to be nonsense.
        tracks.clear();
        let song = inner.current.as_mut().unwrap();
        (song.title, song.artist) = ("Song".into(), "Band".into());
        follow(&mut inner, &mut tracks, ALL);
        let track = tracks.get_mut("id-1").unwrap();
        assert_eq!(track.next(20.0), Some(Task::Language(20.0, 50.0)));
        track.language = Language::Known(Tongue::English);
        let nonsense = |i| phrase(f64::from(i) * 4.0, "quamo rock pika lanto");
        track.add_phrases((0.0, 60.0), (0..14).map(nonsense).collect());
        let song = inner.current.as_mut().unwrap();
        show_made(song, track);
        assert!(song.lyrics.is_empty());
        assert_eq!(song.lyrics_heard, None);

        // Nobody sings.
        tracks.clear();
        inner.current.as_mut().unwrap().title = "เพลง".into();
        follow(&mut inner, &mut tracks, ALL);
        let track = tracks.get_mut("id-1").unwrap();
        track.add_phrases((0.0, 60.0), Vec::new());
        let song = inner.current.as_mut().unwrap();
        show_made(song, track);
        assert_eq!(song.lyrics_heard, None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn lyrics_without_times_get_them_when_all_was_heard() {
        let words = ["ลมอ่อนพัดโชยมา", "น้ำตาก็ไหลริน", "เหลือเพียงกลิ่นหัวใจ"];
        let plain = format!("[Verse]\n{}\n\n{}\n{}", words[0], words[1], words[2]);
        let (mut inner, mut tracks, dir) = playing(Lyrics {
            synced: Vec::new(),
            plain: Some(plain.clone()),
        });
        follow(&mut inner, &mut tracks, ALL);
        let track = tracks.get_mut("id-1").unwrap();
        let song = inner.current.as_mut().unwrap();
        let sung = [phrase(10.0, words[0]), phrase(14.0, words[1])];
        track.add_phrases((0.0, 20.0), sung.into());
        show_made(song, track);
        assert!(song.lyrics.synced.is_empty());
        track.add_phrases((20.0, 60.0), vec![phrase(21.0, words[2])]);
        show_made(song, track);
        assert_eq!(times(&song.lyrics), [10_000, 14_000, 21_000]);
        assert_eq!(song.lyrics.synced[1].text, words[1]);
        assert_eq!(song.lyrics.plain, Some(plain));
        assert_eq!(song.lyrics_heard, Some(Heard::Timed));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
