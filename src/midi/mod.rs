//! MIDI karaoke files as sung in Thailand: EMK, and NCN's .mid + .lyr + .cur.
//! Reads them, finds them in a folder and plays them with a SoundFont.

mod emk;
mod library;
mod lyrics;
mod render;
mod smf;
#[cfg(test)]
mod testing;

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use library::{Entry, Library};
pub use rustysynth::SoundFont;
use serde::{Deserialize, Serialize};

use self::lyrics::Sheet;
use self::smf::Smf;
use crate::audio::StereoFrame;
use crate::model::Lyrics;

/// Real files are some 20 KB. Neither a file nor what is packed in it may be larger.
const MAX_BYTES: u64 = 16 * 1024 * 1024;
/// The channel of the guide melody, counted from 0, unless the file names another.
const MELODY_CHANNEL: u8 = 8;
const DRUM_CHANNEL: u8 = 9;

/// Where one song is on disk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Files {
    Emk(PathBuf),
    Ncn {
        mid: PathBuf,
        lyr: PathBuf,
        cur: PathBuf,
    },
}

/// A song read from its files, ready to be rendered.
pub struct MidiSong {
    // The library already told the queue what a song is called.
    #[allow(dead_code)]
    pub title: String,
    #[allow(dead_code)]
    pub artist: String,
    pub lyrics: Lyrics,
    music: Smf,
    /// Counted from 0.
    melody_channel: u8,
}

#[cfg(test)]
impl MidiSong {
    /// When the notes of the guide melody start and end, and their MIDI numbers.
    pub fn melody_notes(&self) -> Vec<(f64, f64, u8)> {
        let events = || (self.music.events.iter()).filter(|e| e.channel == self.melody_channel);
        let end_of = |start: &smf::Event| {
            let mut ends = events().filter(|e| e.is_note_off() && e.data[0] == start.data[0]);
            ends.find(|e| e.secs > start.secs).map(|e| e.secs)
        };
        events()
            .filter(|e| e.is_note_on())
            .filter_map(|e| Some((e.secs, end_of(e)?, e.data[0])))
            .collect()
    }
}

/// The sound of a song at the rate asked for.
pub struct Rendered {
    /// Everything, the melody included.
    pub mix: Vec<StereoFrame>,
    /// The guide melody exactly as it is in `mix`, and as long. `None` when the song has none.
    pub melody: Option<Vec<StereoFrame>>,
}

/// Read a song. Errors are shown to the user, in Thai.
pub fn read(files: &Files) -> Result<MidiSong, String> {
    match files {
        Files::Emk(path) => {
            let pack = emk::Pack::open(&read_file(path)?)?;
            let info = pack.info();
            let sheet = Sheet::parse(&pack.section("LYRIC_DATA")?);
            let (title, artist) = names(&sheet, &info, path);
            let midi = pack.section("MIDI_DATA")?;
            let cursor = pack.section("CURSOR_DATA")?;
            song(title, artist, &sheet, &midi, &cursor, info.melody_channel())
        }
        Files::Ncn { mid, lyr, cur } => {
            let sheet = Sheet::parse(&read_file(lyr)?);
            let (title, artist) = names(&sheet, &emk::Info::default(), mid);
            let (midi, cursor) = (read_file(mid)?, read_file(cur)?);
            song(title, artist, &sheet, &midi, &cursor, MELODY_CHANNEL)
        }
    }
}

fn song(
    title: String,
    artist: String,
    sheet: &Sheet,
    midi: &[u8],
    cursor: &[u8],
    melody_channel: u8,
) -> Result<MidiSong, String> {
    let music = Smf::parse(midi)?;
    Ok(MidiSong {
        title,
        artist,
        lyrics: sheet.timed(cursor, &music),
        music,
        melody_channel,
    })
}

/// Play the song into memory. Blocking; gives up with an error once `cancelled`.
pub fn render(
    song: &MidiSong,
    font: &Arc<SoundFont>,
    rate: u32,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Rendered, String> {
    render::render(&song.music, song.melody_channel, font, rate, cancelled)
}

/// Title and artist. The lyric sheet has them in full, while the info of an EMK lacks
/// some punctuation and what stood in brackets.
fn names(sheet: &Sheet, info: &emk::Info, path: &Path) -> (String, String) {
    let title = [sheet.title(), info.get("TITLE").to_string(), stem(path)];
    let artist = [sheet.artist(), info.get("ARTIST").to_string()];
    let first = |names: &[String]| {
        let found = names.iter().map(|name| name.trim());
        found
            .into_iter()
            .find(|name| !name.is_empty())
            .unwrap_or("")
            .to_string()
    };
    (first(&title), first(&artist))
}

/// The file name without its extension.
fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = read_start(path, MAX_BYTES + 1)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(format!("ไฟล์ {} ใหญ่เกินไป", path.display()));
    }
    Ok(bytes)
}

/// The first `most` bytes of a file.
fn read_start(path: &Path, most: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(most).read_to_end(&mut bytes))
        .map_err(|e| format!("เปิดไฟล์ {} ไม่ได้: {e}", path.display()))?;
    Ok(bytes)
}

/// Cut the first `count` bytes off.
fn take<'a>(rest: &mut &'a [u8], count: usize) -> Option<&'a [u8]> {
    let (taken, after) = rest.split_at_checked(count)?;
    *rest = after;
    Some(taken)
}

#[cfg(test)]
mod tests {
    use super::testing::{self, Parts, TempDir};
    use super::*;

    fn read_parts(parts: &Parts) -> (MidiSong, MidiSong) {
        let dir = TempDir::new();
        let emk = dir.write("a.emk", &parts.emk());
        let ncn = Files::Ncn {
            mid: dir.write("a.mid", &parts.mid),
            lyr: dir.write("a.lyr", &parts.lyr),
            cur: dir.write("a.cur", &parts.cur),
        };
        (read(&Files::Emk(emk)).unwrap(), read(&ncn).unwrap())
    }

    #[test]
    fn emk_and_ncn_read_alike() {
        let (emk, ncn) = read_parts(&Parts::sample());
        for song in [&emk, &ncn] {
            assert_eq!((song.title.as_str(), song.artist.as_str()), ("รัก", "นักร้อง"));
            assert_eq!(song.lyrics.synced.len(), 2);
            assert!(song.lyrics.plain.is_none());
        }
        assert_eq!(testing::flat(&emk.lyrics), testing::flat(&ncn.lyrics));
    }

    #[test]
    fn names_fall_back_to_the_info_and_then_the_file() {
        let mut parts = Parts::sample();
        parts.lyr = testing::cp874("\r\n\r\nC\r\n\r\nกา");
        let (emk, ncn) = read_parts(&parts);
        assert_eq!(
            (emk.title.as_str(), emk.artist.as_str()),
            ("INFO TITLE", "INFO ARTIST")
        );
        assert_eq!((ncn.title.as_str(), ncn.artist.as_str()), ("a", ""));
    }

    #[test]
    fn a_damaged_file_is_an_error_and_never_a_panic() {
        let dir = TempDir::new();
        let parts = Parts::sample();
        let whole = parts.emk();
        for len in 0..whole.len() {
            let path = dir.write("cut.emk", &whole[..len]);
            assert!(read(&Files::Emk(path)).is_err(), "cut at {len}");
        }
        // Any byte may be wrong, too.
        for at in 0..whole.len() {
            for flip in [0x01, 0x80, 0xFF] {
                let mut bytes = whole.clone();
                bytes[at] ^= flip;
                let _ = read(&Files::Emk(dir.write("bad.emk", &bytes)));
            }
        }
        for len in 0..parts.mid.len() {
            let _ = Smf::parse(&parts.mid[..len]);
        }
        let music = Smf::parse(&parts.mid).unwrap();
        for len in 0..parts.cur.len() {
            Sheet::parse(&parts.lyr).timed(&parts.cur[..len], &music);
        }
        for len in 0..parts.lyr.len() {
            Sheet::parse(&parts.lyr[..len]).timed(&parts.cur, &music);
        }
        assert!(read(&Files::Emk(dir.path().join("none.emk"))).is_err());
    }

    fn real_songs() -> Vec<PathBuf> {
        let folder = std::env::var_os("RUSTOKE_TEST_MIDI").expect("RUSTOKE_TEST_MIDI");
        let mut songs: Vec<PathBuf> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|kind| kind.eq_ignore_ascii_case("emk"))
            })
            .collect();
        songs.sort();
        songs
    }

    #[test]
    #[ignore = "needs a SoundFont and real songs"]
    fn real_songs_read_and_play() {
        let font = std::env::var_os("RUSTOKE_TEST_SF2").expect("RUSTOKE_TEST_SF2");
        let mut font = std::io::BufReader::new(File::open(font).unwrap());
        let font = Arc::new(SoundFont::new(&mut font).unwrap());
        let wav = std::env::var_os("RUSTOKE_TEST_WAV").map(PathBuf::from);
        let songs = real_songs();
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(path) = songs.get(index) else { break };
                        let wav = wav.as_deref().filter(|_| [0, 5, 15].contains(&index));
                        check_real(path, &font, wav);
                    }
                });
            }
        });
    }

    fn check_real(path: &Path, font: &Arc<SoundFont>, wav: Option<&Path>) {
        const RATE: u32 = 48_000;
        let code = stem(path);
        let song = read(&Files::Emk(path.to_path_buf())).unwrap();

        // As an NCN set it is the same song.
        let dir = TempDir::new();
        let pack = emk::Pack::open(&read_file(path).unwrap()).unwrap();
        let unpack = |name: &str, section: &str| dir.write(name, &pack.section(section).unwrap());
        let ncn = Files::Ncn {
            mid: unpack("s.mid", "MIDI_DATA"),
            lyr: unpack("s.lyr", "LYRIC_DATA"),
            cur: unpack("s.cur", "CURSOR_DATA"),
        };
        let ncn = read(&ncn).unwrap();
        assert_eq!(
            testing::flat(&song.lyrics),
            testing::flat(&ncn.lyrics),
            "{code}"
        );
        assert_eq!((&song.title, &song.artist), (&ncn.title, &ncn.artist));

        let started = std::time::Instant::now();
        let sound = render(&song, font, RATE, &|| false).unwrap();
        let took = started.elapsed().as_secs_f32();
        let secs = sound.mix.len() as f64 / f64::from(RATE);

        let mut last = 0;
        for line in &song.lyrics.synced {
            assert!(line.t_ms >= last, "{code} {}", line.text);
            let text: String = line.words.iter().map(|word| word.text.as_str()).collect();
            assert_eq!(text, line.text);
            last = line.t_ms;
            for word in &line.words {
                let (start, end) = (line.t_ms + word.start_ms, line.t_ms + word.end_ms);
                assert!(start >= last && end > start, "{code} {}", line.text);
                last = end;
            }
        }
        assert!(
            !song.lyrics.synced.is_empty() && last as f64 / 1000.0 <= secs,
            "{code}"
        );

        let peak =
            |sound: &[StereoFrame]| sound.iter().flatten().fold(0.0_f32, |m, v| m.max(v.abs()));
        let rms = |sound: &[StereoFrame]| {
            let power: f64 = sound.iter().flatten().map(|v| f64::from(*v).powi(2)).sum();
            10.0 * (power / (2 * sound.len()) as f64).log10()
        };
        assert!(sound.mix.iter().flatten().all(|v| v.is_finite()), "{code}");
        assert!(peak(&sound.mix) <= 1.0, "{code}");
        assert!(
            (-20.0..-14.0).contains(&rms(&sound.mix)),
            "{code} {}",
            rms(&sound.mix)
        );
        let has_melody = (song.music.events.iter())
            .any(|event| event.channel == song.melody_channel && event.is_note_on());
        assert_eq!(sound.melody.is_some(), has_melody, "{code}");
        let melody = sound
            .melody
            .unwrap_or_else(|| vec![[0.0; 2]; sound.mix.len()]);
        assert_eq!(melody.len(), sound.mix.len());
        let music: Vec<StereoFrame> = (sound.mix.iter().zip(&melody))
            .map(|(all, melody)| [all[0] - melody[0], all[1] - melody[1]])
            .collect();
        assert!(peak(&music) <= 1.0, "{code}");

        // Words start with notes of the melody: how far the nearest one is.
        let onsets: Vec<f64> = (song.music.events.iter())
            .filter(|event| event.channel == song.melody_channel && event.is_note_on())
            .map(|event| event.secs * 1000.0)
            .collect();
        let mut off: Vec<f64> = (song.lyrics.synced.iter())
            .filter_map(|line| {
                let first = (line.t_ms + line.words.first()?.end_ms) as f64;
                onsets
                    .iter()
                    .map(|onset| first - onset)
                    .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            })
            .collect();
        off.sort_by(f64::total_cmp);
        println!(
            "{code} melody {has_melody:5} {secs:5.1}s in {took:4.2}s  mix {:5.1} dB peak {:.3}  \
             music {:5.1} dB peak {:.3}  melody {:5.1} dB peak {:.3}  {} lines, line start - note {:.0} ms",
            rms(&sound.mix),
            peak(&sound.mix),
            rms(&music),
            peak(&music),
            rms(&melody),
            peak(&melody),
            song.lyrics.synced.len(),
            off.get(off.len() / 2).copied().unwrap_or(f64::NAN),
        );
        if let Some(wav) = wav {
            std::fs::create_dir_all(wav).unwrap();
            std::fs::write(
                wav.join(format!("{code}.wav")),
                testing::wav(&sound.mix, RATE),
            )
            .unwrap();
            let name = format!("{code}-no-melody.wav");
            std::fs::write(wav.join(name), testing::wav(&music, RATE)).unwrap();
        }
    }
}
