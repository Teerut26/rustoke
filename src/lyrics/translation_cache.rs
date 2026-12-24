//! Finished translations on disk, so a song sung again is not sent again. Like
//! Aeri's: what is unused for four weeks goes, and so does the oldest beyond a
//! total size.

use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use super::Language;

const KEEP: Duration = Duration::from_secs(28 * 24 * 60 * 60);
const MAX_BYTES: u64 = 25 * 1024 * 1024;

type Lines = HashMap<String, String>;

/// The file for exactly these lines in this language.
fn file(dir: &Path, lines: &[&str], language: Language) -> PathBuf {
    let mut hash = Sha256::new();
    hash.update(language.code());
    for line in lines {
        hash.update("\n");
        hash.update(line);
    }
    dir.join(format!("{:x}.json", hash.finalize()))
}

pub fn load(dir: &Path, lines: &[&str], language: Language) -> Option<Lines> {
    let path = file(dir, lines, language);
    let found = serde_json::from_slice(&fs::read(&path).ok()?).ok()?;
    // `sweep` goes by when a file was last used.
    if let Ok(file) = File::options().write(true).open(&path) {
        let _ = file.set_modified(SystemTime::now());
    }
    Some(found)
}

pub fn store(
    dir: &Path,
    lines: &[&str],
    language: Language,
    translated: &Lines,
) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = file(dir, lines, language);
    // Moved into place, so that a crash leaves no half a file.
    let spare = path.with_extension("tmp");
    fs::write(&spare, serde_json::to_vec(translated)?)?;
    fs::rename(&spare, &path)
}

/// Delete what has not been used for long, or does not fit.
pub fn sweep(dir: &Path) {
    sweep_to(dir, MAX_BYTES);
}

fn sweep_to(dir: &Path, max_bytes: u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(|meta| meta.is_file())?;
            let age = meta.modified().ok()?.elapsed().unwrap_or_default();
            Some((age, meta.len(), entry.path()))
        })
        .collect();
    files.sort();
    let mut total = 0;
    for (age, bytes, path) in files {
        total += bytes;
        if age > KEEP || total > max_bytes {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_what_is_used_and_fits() {
        let dir =
            std::env::temp_dir().join(format!("rustoke-translations-{}", uuid::Uuid::new_v4()));
        let lines = Lines::from([("hello".to_string(), "สวัสดี".to_string())]);
        let aged = |text: &str, days: u64| {
            store(&dir, &[text], Language::Thai, &lines).unwrap();
            let path = file(&dir, &[text], Language::Thai);
            let time = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
            let open = File::options().write(true).open(&path).unwrap();
            open.set_modified(time).unwrap();
            path
        };
        let (old, a, b) = (aged("old", 29), aged("a", 3), aged("b", 2));
        assert!(load(&dir, &["a"], Language::Korean).is_none());
        // Reading one makes it the last to go.
        assert_eq!(load(&dir, &["a"], Language::Thai), Some(lines.clone()));
        sweep(&dir);
        assert!(!old.exists() && a.exists() && b.exists());
        sweep_to(&dir, fs::metadata(&a).unwrap().len());
        assert!(a.exists() && !b.exists());
        fs::write(&a, "broken").unwrap();
        assert!(load(&dir, &["a"], Language::Thai).is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
