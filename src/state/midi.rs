//! The host's library of MIDI karaoke files and the SoundFont they are played with.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use tokio_util::sync::CancellationToken;

use super::Shared;
use super::pipeline::song_log;
use crate::config::{self, MAX_SONG_DURATION_SECS};
use crate::installer;
use crate::midi::{self, Entry, Library, SoundFont};
use crate::model::{SearchPage, SearchResult, Song};
use crate::sing::Stems;

/// Songs listed at a time.
const PAGE: usize = 40;
/// Starts the token of a further page, to tell it from YouTube Music's.
const MORE_PREFIX: &str = "midi:";

/// What the settings show about the library.
#[derive(Clone, Debug, Default)]
pub struct MidiStatus {
    pub folder: Option<PathBuf>,
    pub scanning: bool,
    pub songs: usize,
    /// Files that looked like songs but could not be read.
    pub skipped: usize,
    pub error: Option<String>,
}

pub(super) struct Midi {
    status: Mutex<MidiStatus>,
    library: RwLock<Library>,
    /// Stops the scan under way.
    scan: Mutex<CancellationToken>,
    /// Picked by the host instead of the downloaded one.
    soundfont: Mutex<Option<PathBuf>>,
    /// The one last used, as it takes a while to read.
    loaded: Mutex<Option<(PathBuf, Arc<SoundFont>)>>,
}

impl Midi {
    pub(super) fn new(folder: Option<PathBuf>, soundfont: Option<PathBuf>) -> Self {
        Self {
            status: Mutex::new(MidiStatus {
                folder,
                ..MidiStatus::default()
            }),
            library: RwLock::default(),
            scan: Mutex::default(),
            soundfont: Mutex::new(soundfont),
            loaded: Mutex::default(),
        }
    }
}

fn result_of(entry: &Entry) -> SearchResult {
    SearchResult {
        video_id: entry.id.clone(),
        title: entry.title.clone(),
        artist: entry.artist.clone(),
        duration_secs: None,
        song: true,
    }
}

impl Shared {
    pub fn midi_status(&self) -> MidiStatus {
        self.midi.status.lock().unwrap().clone()
    }

    /// Persist the folder of the library and look through it. `None` empties the library.
    pub fn set_midi_folder(self: &Arc<Self>, folder: Option<PathBuf>) -> Result<(), String> {
        config::save_midi_folder(folder.as_deref())?;
        self.midi.status.lock().unwrap().folder = folder;
        self.scan_midi();
        Ok(())
    }

    /// Look through the library's folder again, in the background.
    pub fn scan_midi(self: &Arc<Self>) {
        let cancel = self.shutdown.child_token();
        std::mem::replace(&mut *self.midi.scan.lock().unwrap(), cancel.clone()).cancel();
        let folder = {
            let mut status = self.midi.status.lock().unwrap();
            let folder = status.folder.clone();
            *status = MidiStatus {
                scanning: folder.is_some(),
                songs: if folder.is_some() { status.songs } else { 0 },
                folder: folder.clone(),
                ..MidiStatus::default()
            };
            folder
        };
        let Some(folder) = folder else {
            *self.midi.library.write().unwrap() = Library::default();
            return;
        };
        let shared = self.clone();
        self.spawn_bg(async move {
            let scan = shared.clone();
            let _ = tokio::task::spawn_blocking(move || scan.scan_folder(&folder, &cancel)).await;
            // Now rather than when the first song waits for it.
            if shared.midi_status().songs > 0
                && shared.soundfont().is_none()
                && let Err(e) = installer::ensure_soundfont_ready(&shared, &shared.shutdown).await
            {
                eprintln!("[midi] เตรียมชุดเสียงไม่สำเร็จ: {e}");
            }
        });
    }

    fn scan_folder(&self, folder: &Path, cancel: &CancellationToken) {
        let started = Instant::now();
        let cache = installer::app_data_dir().join("midi-library.json");
        let found = Library::scan(folder, &cache, &|| cancel.is_cancelled());
        // Held to the end, so that a newer scan cannot be overwritten.
        let mut status = self.midi.status.lock().unwrap();
        if cancel.is_cancelled() {
            return;
        }
        status.scanning = false;
        let library = match found {
            Ok(Some(library)) => library,
            Ok(None) => return,
            Err(error) => {
                eprintln!("[midi] {error}");
                status.error = Some(error);
                Library::default()
            }
        };
        status.songs = library.len();
        status.skipped = library.skipped;
        eprintln!(
            "[midi] พบ {} เพลง อ่านไม่ได้ {} ไฟล์ ({:.1}s)",
            status.songs,
            status.skipped,
            started.elapsed().as_secs_f32()
        );
        *self.midi.library.write().unwrap() = library;
    }

    pub(super) fn is_midi_page(token: &str) -> bool {
        token.starts_with(MORE_PREFIX)
    }

    /// Songs of the library; all of them when `query` is blank.
    pub(super) fn search_midi(&self, query: &str) -> Result<SearchPage, String> {
        let status = self.midi_status();
        if status.songs == 0 {
            return Err(match (status.folder, status.scanning) {
                (None, _) => "ยังไม่ได้ตั้งโฟลเดอร์เพลง MIDI — ตั้งได้ในหน้าตั้งค่าของเครื่องหลัก",
                (_, true) => "กำลังอ่านคลังเพลง MIDI — ลองใหม่อีกสักครู่",
                _ => "ไม่พบเพลง MIDI ในโฟลเดอร์ที่ตั้งไว้",
            }
            .to_string());
        }
        let page = self.midi_page(query.trim(), 0);
        if page.results.is_empty() {
            return Err("ไม่พบเพลงนี้ในคลัง MIDI".to_string());
        }
        Ok(page)
    }

    /// The page after `token`, which is `midi:<from>:<query>`.
    pub(super) fn search_midi_more(&self, token: &str) -> Result<SearchPage, String> {
        let (from, query) = token
            .strip_prefix(MORE_PREFIX)
            .and_then(|rest| rest.split_once(':'))
            .and_then(|(from, query)| Some((from.parse().ok()?, query)))
            .ok_or("โหลดผลลัพธ์เพิ่มไม่ได้ ลองค้นหาใหม่อีกครั้ง")?;
        Ok(self.midi_page(query, from))
    }

    fn midi_page(&self, query: &str, from: usize) -> SearchPage {
        let library = self.midi.library.read().unwrap();
        let (found, more) = library.search(query, from, PAGE);
        SearchPage {
            results: found.into_iter().map(result_of).collect(),
            more: more.then(|| format!("{MORE_PREFIX}{}:{query}", from + PAGE)),
            ..SearchPage::default()
        }
    }

    /// The library's own details of a song, whatever the phone said about it.
    pub(super) fn midi_song(&self, id: &str) -> Result<SearchResult, String> {
        let library = self.midi.library.read().unwrap();
        let entry = library.get(id).map(result_of);
        entry.ok_or_else(|| "ไม่พบเพลงนี้ในคลัง MIDI แล้ว".to_string())
    }

    /// The SoundFont the host picked; `None`: the downloaded one.
    pub fn soundfont(&self) -> Option<PathBuf> {
        self.midi.soundfont.lock().unwrap().clone()
    }

    /// Persist another SoundFont. Applies from the next song prepared.
    pub fn set_soundfont(&self, file: Option<PathBuf>) -> Result<(), String> {
        if let Some(file) = &file {
            check_soundfont(file)?;
        }
        config::save_soundfont(file.as_deref())?;
        *self.midi.soundfont.lock().unwrap() = file;
        Ok(())
    }

    /// Read a MIDI song and play it into `Stems`, with its melody as the vocal.
    pub(super) async fn prepare_midi(
        self: &Arc<Self>,
        song: &Song,
        cancel: &CancellationToken,
    ) -> Result<Arc<Stems>, String> {
        let files = {
            let library = self.midi.library.read().unwrap();
            let entry = library.get(&song.video_id);
            entry.ok_or("ไม่พบเพลงนี้ในคลัง MIDI แล้ว")?.files.clone()
        };
        let font = match self.soundfont() {
            Some(file) => file,
            None => installer::ensure_soundfont_ready(self, cancel).await?,
        };
        let started = Instant::now();
        let (shared, id, workdir) = (self.clone(), song.id.clone(), song.workdir.clone());
        let (rate, cancel) = (self.engine.output_rate(), cancel.clone());
        tokio::task::spawn_blocking(move || {
            let read = midi::read(&files)?;
            let font = shared.load_soundfont(&font)?;
            shared.update_song(&id, |s| s.lyrics = Arc::new(read.lyrics.clone()));
            let sound = midi::render(&read, &font, rate, &|| cancel.is_cancelled())?;
            let stems = Stems::new(&workdir, rate);
            if sound.mix.len() as f64 > MAX_SONG_DURATION_SECS * f64::from(rate) {
                return Err("เพลงนี้ยาวเกินไป".to_string());
            }
            stems.push(0, &sound.mix)?;
            stems.finish()?;
            stems.set_guide(sound.melody.as_deref())?;
            song_log(
                &id,
                format!(
                    "✓ สร้างเสียงจาก MIDI ({:.1}s)",
                    started.elapsed().as_secs_f32()
                ),
            );
            Ok(Arc::new(stems))
        })
        .await
        .map_err(|e| format!("งานสร้างเสียง MIDI หยุดผิดปกติ: {e}"))?
    }

    fn load_soundfont(&self, file: &Path) -> Result<Arc<SoundFont>, String> {
        let mut loaded = self.midi.loaded.lock().unwrap();
        if let Some((path, font)) = &*loaded
            && path == file
        {
            return Ok(font.clone());
        }
        let bad = |e: String| format!("เปิดชุดเสียง {} ไม่ได้: {e}", file.display());
        let mut reader =
            std::io::BufReader::new(std::fs::File::open(file).map_err(|e| bad(e.to_string()))?);
        let font = Arc::new(SoundFont::new(&mut reader).map_err(|e| bad(e.to_string()))?);
        *loaded = Some((file.to_path_buf(), font.clone()));
        Ok(font)
    }
}

/// Whether `file` starts like a SoundFont. Reading all of a large one takes too long here.
fn check_soundfont(file: &Path) -> Result<(), String> {
    let mut head = [0; 12];
    std::fs::File::open(file)
        .and_then(|mut file| file.read_exact(&mut head))
        .map_err(|e| format!("เปิดไฟล์ชุดเสียงไม่ได้: {e}"))?;
    if head.starts_with(b"RIFF") && head.ends_with(b"sfbk") {
        Ok(())
    } else {
        Err("ไฟล์นี้ไม่ใช่ชุดเสียง SoundFont (.sf2)".to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::model::{PlayMode, SearchKind, SongStatus};
    use crate::sing::Guide;
    use crate::state::DESKTOP_CLIENT_ID;
    use tokio::sync::mpsc;

    fn shared(cache_root: PathBuf) -> Arc<Shared> {
        let (engine, _host) = crate::audio::init_null_audio(None);
        let config = config::Config {
            cache_root,
            ..Default::default()
        };
        let shared = Shared::new(config, engine, mpsc::unbounded_channel().0);
        *shared.midi.status.lock().unwrap() = MidiStatus::default();
        shared
    }

    #[tokio::test]
    async fn only_songs_of_the_library_can_be_queued() {
        let shared = shared(std::env::temp_dir().join("rustoke-no-midi"));
        let search = shared.search("", PlayMode::Midi, SearchKind::Songs).await;
        assert!(search.unwrap_err().contains("ยังไม่ได้ตั้งโฟลเดอร์"));
        let song = SearchResult {
            video_id: "midi-../../etc/passwd".to_string(),
            title: "x".to_string(),
            artist: "x".to_string(),
            duration_secs: None,
            song: true,
        };
        assert!(shared.enqueue_desktop(song, PlayMode::Midi, 0).is_err());
        for token in ["midi:", "midi:x:y", "midi:99999999999999999999999:"] {
            assert!(shared.search_more(token, SearchKind::Songs).await.is_err());
        }
        let page = shared.search_more("midi:40:a:b", SearchKind::Songs).await;
        assert!(page.unwrap().results.is_empty());
    }

    #[test]
    fn other_files_are_not_taken_for_a_soundfont() {
        let file = std::env::temp_dir().join(format!("rustoke-sf-{}", uuid::Uuid::new_v4()));
        for (bytes, good) in [
            (&b"RIFF\x04\0\0\0sfbk"[..], true),
            (b"RIFF\x04\0\0\0WAVE", false),
            (b"RIFF", false),
        ] {
            std::fs::write(&file, bytes).unwrap();
            assert_eq!(check_soundfont(&file).is_ok(), good);
        }
        std::fs::remove_file(&file).unwrap();
        assert!(check_soundfont(&file).is_err());
    }

    /// From the folder to a song that is ready to play. Set RUSTOKE_DATA_DIR too, to keep the
    /// library's cache away from the real one.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs a SoundFont and real songs"]
    async fn real_songs_go_from_the_folder_to_ready() {
        let var = |name| PathBuf::from(std::env::var_os(name).expect(name));
        let root = std::env::temp_dir().join(format!("rustoke-midi-{}", uuid::Uuid::new_v4()));
        let shared = shared(root.clone());
        *shared.midi.soundfont.lock().unwrap() = Some(var("RUSTOKE_TEST_SF2"));
        shared.midi.status.lock().unwrap().folder = Some(var("RUSTOKE_TEST_MIDI"));
        shared.scan_midi();
        while shared.midi_status().scanning {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let page = shared.search("", PlayMode::Midi, SearchKind::Songs).await;
        let songs = page.unwrap().results;
        assert_eq!(songs.len(), shared.midi_status().songs.min(PAGE));
        for song in songs.into_iter().take(3) {
            shared.enqueue_desktop(song, PlayMode::Midi, 0).unwrap();
        }
        let pending = || shared.inner.lock().unwrap().pending.clone();
        while pending().iter().any(|s| !s.status.is_ready()) {
            assert!(pending().iter().all(|s| !s.status.is_failed()));
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        for song in pending() {
            assert_eq!(song.status, SongStatus::Ready);
            assert_eq!(song.owner_id, DESKTOP_CLIENT_ID);
            let stems = song.stems.unwrap();
            assert!(!song.lyrics.synced.is_empty() && stems.guide().is_some());
            let last = song.lyrics.synced.last().unwrap().t_ms as f64 / 1000.0;
            assert!(last < stems.duration_secs(), "{}", song.title);
            shared.engine.load_stems(stems.clone()).unwrap();
            let heard = f32::from(u8::from(stems.guide() == Some(Guide::Melody)));
            eprintln!("{} — {:.0}s", song.title, stems.duration_secs());
            assert!(shared.engine.snapshot().vocal_gain >= heard);
        }
        shared.engine.stop();
        std::fs::remove_dir_all(root).unwrap();
    }
}
