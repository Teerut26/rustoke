//! The songs found in the folder the host picked.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::lyrics::Sheet;
use super::{Files, emk, names, read_file, read_start, stem};

/// Folders within folders looked into.
const MAX_DEPTH: usize = 16;
const MAX_THREADS: usize = 8;
/// Title and artist of a lyric sheet are well within this many bytes.
const HEAD_BYTES: u64 = 1024;
/// Broken files named in the log.
const LOGGED: usize = 5;
/// Raised when songs are read differently, so that old caches are not used.
const CACHE_VERSION: u32 = 1;

/// One song of the library.
#[derive(Clone, Debug)]
pub struct Entry {
    /// `midi-` and ASCII letters or digits, the same after every scan.
    pub id: String,
    /// File name without its extension, by which singers know the song.
    pub code: String,
    pub title: String,
    pub artist: String,
    pub files: Files,
}

#[derive(Default)]
pub struct Library {
    /// By title, then code.
    songs: Vec<Indexed>,
    by_id: HashMap<String, usize>,
    /// Files that looked like songs but could not be read.
    pub skipped: usize,
}

/// A song with its texts as they are compared.
struct Indexed {
    entry: Entry,
    code: String,
    title: String,
    /// Title, artist and code, a line each.
    all: String,
    /// The same as `all`, `bare`.
    bare: String,
}

/// What was read of the songs, by path.
#[derive(Default, Serialize, Deserialize)]
struct Cache {
    version: u32,
    songs: HashMap<String, Cached>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Cached {
    size: u64,
    /// Nanoseconds since 1970.
    modified: u64,
    /// Title and artist; none when the file is broken.
    names: Option<(String, String)>,
}

impl Library {
    /// Look through `folder` and everything below it. `cache` is a file that keeps what was
    /// read, so that unchanged songs are not read again. Blocking; `None` once `cancelled`.
    pub fn scan(
        folder: &Path,
        cache: &Path,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> Result<Option<Self>, String> {
        let Some(found) = walk(folder, cancelled)? else {
            return Ok(None);
        };
        let songs = pair(folder, found);
        let known = load_cache(cache);
        let Some(read) = read_all(&songs, &known, cancelled) else {
            return Ok(None);
        };

        let mut library = Self::default();
        let mut seen = Cache {
            version: CACHE_VERSION,
            songs: HashMap::with_capacity(songs.len()),
        };
        for (files, result) in songs.into_iter().zip(read) {
            let path = main_file(&files);
            match result {
                Ok(cached) => {
                    match &cached.names {
                        Some((title, artist)) => {
                            library
                                .songs
                                .push(Indexed::new(folder, title, artist, files.clone()));
                        }
                        None => library.skip(path, "ไฟล์เสียหรือไม่สมบูรณ์"),
                    }
                    seen.songs.insert(cache_key(&files), cached);
                }
                Err(error) => library.skip(path, &error),
            }
        }
        library
            .songs
            .sort_by_cached_key(|song| (sort_key(&song.title), song.code.clone()));
        library.by_id = (library.songs.iter().enumerate())
            .map(|(index, song)| (song.entry.id.clone(), index))
            .collect();
        if seen.songs != known.songs
            && let Err(e) = save_cache(cache, &seen)
        {
            eprintln!("[midi] บันทึกดัชนีคลังเพลงไม่สำเร็จ: {e}");
        }
        Ok(Some(library))
    }

    fn skip(&mut self, path: &Path, error: &str) {
        self.skipped += 1;
        if self.skipped <= LOGGED {
            eprintln!("[midi] ข้าม {}: {error}", path.display());
        }
    }

    pub fn len(&self) -> usize {
        self.songs.len()
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.by_id.get(id).map(|index| &self.songs[*index].entry)
    }

    /// Songs matching every word of `query` in title, artist or code, best first; all of them
    /// by title when it is blank. At most `limit` from number `from` on, and whether more follow.
    pub fn search(&self, query: &str, from: usize, limit: usize) -> (Vec<&Entry>, bool) {
        let query = Query::new(query);
        let mut found: Vec<(u8, &Entry)> = (self.songs.iter())
            .filter_map(|song| Some((query.rank(song)?, &song.entry)))
            .collect();
        // Songs of the same rank stay in order.
        found.sort_by_key(|(rank, _)| *rank);
        let more = found.len() > from.saturating_add(limit);
        let page = found.into_iter().skip(from).take(limit);
        (page.map(|(_, entry)| entry).collect(), more)
    }
}

impl Indexed {
    fn new(folder: &Path, title: &str, artist: &str, files: Files) -> Self {
        let path = main_file(&files);
        let entry = Entry {
            id: id_of(path.strip_prefix(folder).unwrap_or(path)),
            code: stem(path),
            title: title.to_string(),
            artist: artist.to_string(),
            files,
        };
        let (title, code) = (normal(&entry.title), normal(&entry.code));
        let all = [&title, &normal(&entry.artist), &code]
            .map(String::as_str)
            .join("\n");
        Self {
            bare: all.split('\n').map(bare).collect::<Vec<_>>().join("\n"),
            all,
            title,
            code,
            entry,
        }
    }
}

struct Query {
    text: String,
    words: Vec<String>,
    /// The words without what is easily typed differently.
    bare: Vec<String>,
}

impl Query {
    fn new(query: &str) -> Self {
        let text = normal(query);
        let words: Vec<String> = text.split(' ').map(str::to_string).collect();
        let mut bare: Vec<String> = words.iter().map(|word| bare(word)).collect();
        bare.retain(|word| !word.is_empty());
        Self { text, words, bare }
    }

    /// How well a song matches, 0 the best. `None` when it does not.
    fn rank(&self, song: &Indexed) -> Option<u8> {
        if self.text.is_empty() {
            return Some(0);
        }
        if !self.words.iter().all(|word| song.all.contains(word)) {
            let alike =
                !self.bare.is_empty() && self.bare.iter().all(|word| song.bare.contains(word));
            return alike.then_some(5);
        }
        Some(if song.code == self.text {
            0
        } else if song.code.starts_with(&self.text) {
            1
        } else if song.title.starts_with(&self.text) {
            2
        } else if song.title.contains(&self.text) {
            3
        } else {
            4
        })
    }
}

/// Lower case, with single spaces and one way to write ำ.
fn normal(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .join(" ")
        .to_lowercase()
        .replace("\u{0E4D}\u{0E32}", "\u{0E33}")
}

/// Without spaces and tone marks.
fn bare(text: &str) -> String {
    let kept = |c: &char| !c.is_whitespace() && !matches!(c, '\u{0E47}'..='\u{0E4E}');
    text.chars().filter(kept).collect()
}

/// Orders titles as a Thai dictionary does: by the consonant before the vowel written in
/// front of it, and without regard to tone marks.
fn sort_key(title: &str) -> String {
    let mut key = String::with_capacity(title.len());
    let mut chars = title
        .chars()
        .filter(|c| !matches!(c, '\u{0E47}'..='\u{0E4E}'));
    while let Some(c) = chars.next() {
        if matches!(c, 'เ'..='ไ') {
            key.extend(chars.next());
        }
        key.push(c);
    }
    key
}

/// The file a song is known by.
fn main_file(files: &Files) -> &Path {
    match files {
        Files::Emk(path) => path,
        Files::Ncn { mid, .. } => mid,
    }
}

/// The file title and artist are read from.
fn named_in(files: &Files) -> &Path {
    match files {
        Files::Emk(path) => path,
        Files::Ncn { lyr, .. } => lyr,
    }
}

/// An NCN title may come from the name of the .mid, so that is a part of the key.
fn cache_key(files: &Files) -> String {
    match files {
        Files::Emk(path) => path.to_string_lossy().into_owned(),
        Files::Ncn { mid, lyr, .. } => format!("{}\n{}", mid.display(), lyr.display()),
    }
}

/// From the path within the library, so that the library can be moved.
fn id_of(path: &Path) -> String {
    let mut hash = Sha256::new();
    for (index, part) in path.components().enumerate() {
        if index > 0 {
            hash.update("/");
        }
        hash.update(part.as_os_str().as_encoded_bytes());
    }
    let hash = hash.finalize();
    let hex: String = hash
        .iter()
        .take(16)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("midi-{hex}")
}

/// The files of a library by what they are.
#[derive(Default)]
struct Found {
    emk: Vec<PathBuf>,
    mid: Vec<PathBuf>,
    lyr: Vec<PathBuf>,
    cur: Vec<PathBuf>,
}

impl Found {
    fn add(&mut self, path: PathBuf) {
        let kind = path
            .extension()
            .and_then(OsStr::to_str)
            .map(str::to_ascii_lowercase);
        match kind.as_deref() {
            Some("emk") => self.emk.push(path),
            Some("mid") => self.mid.push(path),
            Some("lyr") => self.lyr.push(path),
            Some("cur") => self.cur.push(path),
            _ => {}
        }
    }
}

/// Every file of the library. Folders that cannot be read are left out, except the first.
fn walk(folder: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Option<Found>, String> {
    let mut found = Found::default();
    let mut seen = HashSet::new();
    let mut folders = VecDeque::from([(folder.to_path_buf(), 0)]);
    // Looked into last: a folder that is also there by itself is to be found as such.
    let mut links = VecDeque::new();
    while let Some((path, depth)) = folders.pop_front().or_else(|| links.pop_front()) {
        if cancelled() {
            return Ok(None);
        }
        // Links may lead back to where they are.
        if fs::canonicalize(&path).is_ok_and(|real| !seen.insert(real)) {
            continue;
        }
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(e) if depth == 0 => {
                return Err(format!("เปิดโฟลเดอร์เพลง {} ไม่ได้: {e}", path.display()));
            }
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            // Hidden files include those macOS puts beside others on foreign disks.
            if entry.file_name().as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            let target = kind
                .is_symlink()
                .then(|| fs::metadata(&path).ok())
                .flatten();
            let (is_dir, is_file) = match &target {
                Some(target) => (target.is_dir(), target.is_file()),
                None => (kind.is_dir(), kind.is_file()),
            };
            if is_file {
                found.add(path);
            } else if is_dir && depth < MAX_DEPTH {
                let queue = if target.is_some() {
                    &mut links
                } else {
                    &mut folders
                };
                queue.push_back((path, depth + 1));
            }
        }
    }
    Ok(Some(found))
}

/// Put the files of each song together. A .mid that lacks one of the others is no karaoke.
fn pair(folder: &Path, found: Found) -> Vec<Files> {
    let by_stem = |files: Vec<PathBuf>| {
        let mut map: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for file in files {
            map.entry(stem(&file).to_lowercase())
                .or_default()
                .push(file);
        }
        map
    };
    let (lyrics, cursors) = (by_stem(found.lyr), by_stem(found.cur));
    let closest = |mid: &Path, others: &HashMap<String, Vec<PathBuf>>| {
        let others = others.get(&stem(mid).to_lowercase())?;
        let closeness = |other: &&PathBuf| closeness(folder, mid, other);
        // The path only makes the choice the same every time.
        others
            .iter()
            .max_by_key(|other| (closeness(other), Reverse(*other)))
            .cloned()
    };
    let mut songs: Vec<Files> = found.emk.into_iter().map(Files::Emk).collect();
    songs.extend(found.mid.into_iter().filter_map(|mid| {
        Some(Files::Ncn {
            lyr: closest(&mid, &lyrics)?,
            cur: closest(&mid, &cursors)?,
            mid,
        })
    }));
    songs
}

/// How many folders two files share from the top, then how many are named alike from the
/// bottom, as in Song/A/x.mid and Lyrics/A/x.lyr.
fn closeness(folder: &Path, one: &Path, other: &Path) -> (usize, usize) {
    let folders = |path: &Path| -> Vec<String> {
        let inside = path.strip_prefix(folder).unwrap_or(path).parent();
        let parts = inside.into_iter().flat_map(Path::components);
        parts
            .filter(|part| matches!(part, Component::Normal(_)))
            .map(|part| part.as_os_str().to_string_lossy().to_lowercase())
            .collect()
    };
    let (one, other) = (folders(one), folders(other));
    let top = one.iter().zip(&other).take_while(|(a, b)| a == b).count();
    let bottom = one
        .iter()
        .rev()
        .zip(other.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (top, bottom)
}

/// Title and artist of every song, in order. `None` once cancelled.
fn read_all(
    songs: &[Files],
    known: &Cache,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<Vec<Result<Cached, String>>> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        while !cancelled() {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(files) = songs.get(index) else {
                break;
            };
            done.push((index, read_names(files, known)));
        }
        done
    };
    let mut done: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.min(MAX_THREADS))
            .map(|_| scope.spawn(work))
            .collect();
        let done = workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_default());
        done.collect()
    });
    if cancelled() || done.len() < songs.len() {
        return None;
    }
    done.sort_by_key(|(index, _)| *index);
    Some(done.into_iter().map(|(_, result)| result).collect())
}

/// Only fails when there is nothing to remember, as the file could not be opened.
fn read_names(files: &Files, known: &Cache) -> Result<Cached, String> {
    let path = named_in(files);
    let info = fs::metadata(path).map_err(|e| format!("เปิดไฟล์ไม่ได้: {e}"))?;
    let modified = info
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    let modified = modified.map_or(0, |time| time.as_nanos() as u64);
    let size = info.len();
    if let Some(cached) = known.songs.get(&cache_key(files))
        && (cached.size, cached.modified) == (size, modified)
    {
        return Ok(cached.clone());
    }
    let names = match files {
        Files::Emk(path) => {
            let bytes = read_file(path)?;
            emk::Pack::open(&bytes)
                .and_then(|pack| emk_names(&pack, path))
                .ok()
        }
        Files::Ncn { mid, lyr, .. } => {
            let sheet = Sheet::parse(&whole_lines(read_start(lyr, HEAD_BYTES)?));
            Some(names(&sheet, &emk::Info::default(), mid))
        }
    };
    Ok(Cached {
        size,
        modified,
        names,
    })
}

fn emk_names(pack: &emk::Pack, path: &Path) -> Result<(String, String), String> {
    if !pack.has("MIDI_DATA") || !pack.has("CURSOR_DATA") {
        return Err("ไฟล์ EMK ไม่มีเพลง".to_string());
    }
    let sheet = Sheet::parse(&pack.section("LYRIC_DATA")?);
    Ok(names(&sheet, &pack.info(), path))
}

/// Without the line the start of a file breaks off in, or it might not be taken for UTF-8.
fn whole_lines(mut start: Vec<u8>) -> Vec<u8> {
    if start.len() as u64 == HEAD_BYTES
        && let Some(end) = start.iter().rposition(|byte| *byte == b'\n')
    {
        start.truncate(end);
    }
    start
}

/// An empty one when it is missing, damaged or of another version.
fn load_cache(path: &Path) -> Cache {
    let cache: Option<Cache> = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    cache
        .filter(|cache| cache.version == CACHE_VERSION)
        .unwrap_or_default()
}

/// Write to another file first, so that the cache is never seen half written.
fn save_cache(path: &Path, cache: &Cache) -> Result<(), String> {
    // Another scan may be saving, too.
    static SAVES: AtomicUsize = AtomicUsize::new(0);
    let save = SAVES.fetch_add(1, Ordering::Relaxed);
    let temp = path.with_extension(format!("{}-{save}.tmp", std::process::id()));
    let bytes = serde_json::to_vec(cache).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let saved = fs::write(&temp, bytes).and_then(|()| fs::rename(&temp, path));
    saved.map_err(|e| {
        let _ = fs::remove_file(&temp);
        e.to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Parts, TempDir, cp874};
    use super::*;

    fn scan(dir: &TempDir) -> Library {
        let cache = dir.path().join("cache.json");
        Library::scan(&dir.path().join("songs"), &cache, &|| false)
            .unwrap()
            .unwrap()
    }

    fn sheet(title: &str, artist: &str) -> Vec<u8> {
        cp874(&format!("{title}\r\n{artist}\r\nC\r\n\r\nกา\r\n"))
    }

    fn emk(title: &str, artist: &str) -> Vec<u8> {
        let mut parts = Parts::sample();
        parts.lyr = sheet(title, artist);
        parts.emk()
    }

    fn codes(library: &Library, query: &str) -> Vec<String> {
        let (found, more) = library.search(query, 0, 100);
        assert!(!more);
        found.iter().map(|entry| entry.code.clone()).collect()
    }

    #[test]
    fn finds_songs_and_puts_their_files_together() {
        let dir = TempDir::new();
        dir.write("songs/deep/er/A1.EMK", &emk("หนึ่ง", "ก"));
        dir.write("songs/broken.emk", b"nothing");
        dir.write("songs/._A1.emk", b"hidden");
        dir.write("songs/alone.mid", b"");
        for (part, ending) in [("Song", "mid"), ("Lyrics", "LYR"), ("Cursor", "cur")] {
            for folder in ["A", "B"] {
                let name = if ending == "mid" { "x1" } else { "X1" };
                let path = format!("songs/NCN/{part}/{folder}/{name}.{ending}");
                dir.write(&path, &sheet(folder, "ข"));
            }
            dir.write(&format!("songs/flat/x1.{ending}"), &sheet("flat", "ค"));
        }
        let library = scan(&dir);
        assert_eq!((library.len(), library.skipped), (4, 1));
        for title in ["a", "b", "flat"] {
            let (found, _) = library.search(title, 0, 9);
            let entry = found
                .iter()
                .find(|entry| entry.title.to_lowercase() == title)
                .unwrap();
            let Files::Ncn { mid, lyr, cur } = &entry.files else {
                panic!("{entry:?}");
            };
            assert_eq!(
                mid.parent().unwrap().file_name(),
                lyr.parent().unwrap().file_name()
            );
            assert_eq!(
                mid.parent().unwrap().file_name(),
                cur.parent().unwrap().file_name()
            );
        }
        let missing = dir.path().join("none");
        assert!(Library::scan(&missing, &missing, &|| false).is_err());
        assert!(
            Library::scan(dir.path(), &missing, &|| true)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn ids_stay_and_the_cache_spares_reading() {
        let dir = TempDir::new();
        let song = dir.write("songs/a/A1.emk", &emk("one", "x"));
        dir.write("songs/broken.emk", b"nothing");
        let first = scan(&dir);
        let id = first.songs[0].entry.id.clone();
        assert!(id.len() <= 64 && id.starts_with("midi-") && id.is_ascii());
        assert_eq!(first.get(&id).unwrap().title, "one");
        assert!(first.get("midi-").is_none());

        // The same size and time: what the cache says is believed.
        let time = fs::metadata(&song).unwrap().modified().unwrap();
        let size = fs::metadata(&song).unwrap().len() as usize;
        fs::write(&song, vec![0; size]).unwrap();
        let touch = |time| {
            fs::File::options()
                .write(true)
                .open(&song)
                .unwrap()
                .set_modified(time)
        };
        touch(time).unwrap();
        let second = scan(&dir);
        assert_eq!(second.get(&id).unwrap().title, "one");
        assert_eq!(second.skipped, 1);

        touch(time + std::time::Duration::from_secs(2)).unwrap();
        assert_eq!(scan(&dir).skipped, 2);
        fs::write(&song, emk("two", "x")).unwrap();
        dir.write("cache.json", b"{ damaged");
        assert_eq!(scan(&dir).get(&id).unwrap().title, "two");
        // Nothing but the cache itself is left behind.
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn links_are_followed_once() {
        let dir = TempDir::new();
        dir.write("songs/z/A1.emk", &emk("one", "x"));
        dir.write("other/A2.emk", &emk("two", "x"));
        let link = |to: &str, at: &str| {
            std::os::unix::fs::symlink(dir.path().join(to), dir.path().join(at)).unwrap();
        };
        link("songs", "songs/z/loop");
        link("songs/z", "songs/a");
        link("other", "songs/other");
        link("nowhere", "songs/gone.emk");
        let library = scan(&dir);
        assert_eq!(codes(&library, ""), ["A1", "A2"]);
        assert!(main_file(&library.songs[0].entry.files).ends_with("songs/z/A1.emk"));
    }

    #[test]
    fn searches_the_way_thais_type() {
        let dir = TempDir::new();
        for (code, title, artist) in [
            ("N1", "เธอคือรัก", "Bird Thongchai"),
            ("N12", "รักเธอ", "นักร้อง"),
            ("N3", "ก้อนหิน", "Bird"),
            ("N4", "น้ำ N1", "คนอื่น"),
            ("N5", "Bird Song", "รักษา"),
        ] {
            dir.write(&format!("songs/{code}.emk"), &emk(title, artist));
        }
        let library = scan(&dir);
        // เธอ is looked up under ธ.
        assert_eq!(codes(&library, " "), ["N5", "N3", "N1", "N4", "N12"]);
        assert_eq!(codes(&library, "n1"), ["N1", "N12", "N4"]);
        assert_eq!(codes(&library, "รัก"), ["N12", "N1", "N5"]);
        assert_eq!(codes(&library, "BIRD"), ["N5", "N3", "N1"]);
        assert_eq!(codes(&library, "bird  รัก"), ["N5", "N1"]);
        assert_eq!(codes(&library, "กอน หิ่น"), ["N3"]);
        assert_eq!(codes(&library, "birdsong"), ["N5"]);
        assert_eq!(codes(&library, "น\u{0E49}\u{0E4D}\u{0E32}"), ["N4"]);
        for nothing in ["\u{0E4B}", "ไม่มี", "bird zzz"] {
            assert!(codes(&library, nothing).is_empty(), "{nothing}");
        }
        let (page, more) = library.search("", 1, 3);
        assert_eq!((page.len(), page[0].code.as_str(), more), (3, "N3", true));
        assert_eq!(library.search("", 4, 3).0.len(), 1);
        assert!(library.search("", usize::MAX, 3).0.is_empty());
    }
}
