//! Small helpers shared by several modules.

use std::path::{Path, PathBuf};

/// Remove ANSI escape sequences (colours, cursor movement) from program output.
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
        } else if chars.next_if_eq(&'[').is_some() {
            // Skip parameters up to and including the final command byte.
            chars.by_ref().find(|c| ('@'..='~').contains(c));
        }
    }
    out
}

/// Find a file by exact name, searching `dir` before its subdirectories.
pub fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let (dirs, files): (Vec<_>, Vec<_>) = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .partition(|path| path.is_dir());
    files
        .into_iter()
        .find(|path| path.file_name().is_some_and(|n| n == name))
        .or_else(|| dirs.iter().find_map(|sub| find_file(sub, name)))
}

/// Shorten `s` to at most `max` characters, marking the cut with an ellipsis.
pub fn truncate_chars(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((cut, _)) => format!("{}…", &s[..cut]),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_is_stripped() {
        let s = "\u{1b}[31merror\u{1b}[0m happened";
        assert_eq!(strip_ansi(s), "error happened");
        assert_eq!(strip_ansi("ปกติ \u{1b}[2K"), "ปกติ ");
    }

    #[test]
    fn truncation_counts_characters() {
        assert_eq!(truncate_chars("สวัสดี", 6), "สวัสดี");
        assert_eq!(truncate_chars("สวัสดี", 3), "สวั…");
    }

    #[test]
    fn find_file_searches_subdirectories() {
        let root = std::env::temp_dir().join(format!("rustoke-find-{}", uuid::Uuid::new_v4()));
        let nested = root.join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("x.txt"), "x").unwrap();
        assert_eq!(find_file(&root, "x.txt"), Some(nested.join("x.txt")));
        assert_eq!(find_file(&root, "y.txt"), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
