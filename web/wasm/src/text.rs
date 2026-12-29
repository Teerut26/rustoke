//! Wording and formatting.

/// The mode that plays songs of the host's MIDI library instead of YouTube.
pub const MIDI: &str = "midi";

/// Said when a YouTube link is in the search box of the MIDI library.
pub const MIDI_LINK: &str = "โหมด MIDI ใช้ลิงก์ YouTube ไม่ได้ เลือกโหมดอื่นก่อนนะ";

pub fn fmt_time(secs: f64) -> String {
    if !secs.is_finite() {
        return String::new();
    }
    let total = secs.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

pub fn signed<T: PartialOrd + Default + std::fmt::Display>(n: T) -> String {
    if n > T::default() {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

/// Empty for no key change.
pub fn key_text(key: i32) -> String {
    if key == 0 {
        String::new()
    } else {
        format!("คีย์ {}", signed(key))
    }
}

/// The picture of a song; none for a MIDI file, whose id has another form.
pub fn cover_url(video_id: &str) -> Option<String> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    (video_id.len() == 11 && video_id.chars().all(allowed))
        .then(|| format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg"))
}

pub fn looks_like_url(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let rest = ["www.", "m.", "music."]
        .iter()
        .find_map(|prefix| rest.strip_prefix(prefix))
        .unwrap_or(rest);
    rest.starts_with("youtube.com/") || rest.starts_with("youtu.be/")
}

/// What a pasted link points at.
#[derive(Debug, PartialEq, Eq)]
pub enum LinkKind {
    Song,
    Playlist,
    /// A song opened inside a playlist: the user picks which was meant.
    SongInPlaylist,
}

pub fn link_kind(url: &str) -> LinkKind {
    let url = url.trim();
    let url = url.split('#').next().unwrap_or_default();
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let has = |name: &str| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .any(|(key, value)| key == name && !value.is_empty())
    };
    let lower = path.to_ascii_lowercase();
    let video_in_path = ["youtu.be/", "/shorts/", "/live/", "/embed/"]
        .iter()
        .any(|part| lower.contains(part));
    match (has("list"), has("v") || video_in_path) {
        (false, _) => LinkKind::Song,
        (true, false) => LinkKind::Playlist,
        (true, true) => LinkKind::SongInPlaylist,
    }
}

fn mode_label(mode: &str) -> &str {
    match mode {
        "karaoke" => "คาราโอเกะ",
        "video" => "วิดีโอ",
        "video_karaoke" => "วิดีโอ · ตัดเสียง",
        MIDI => "MIDI",
        other => other,
    }
}

/// Karaoke is the normal case, so it is not labelled.
pub fn mode_text(mode: &str) -> String {
    match mode {
        "" | "karaoke" => String::new(),
        other => mode_label(other).to_string(),
    }
}

pub fn mode_hint(mode: &str, midi_songs: usize) -> String {
    let hint = match mode {
        MIDI => {
            return format!(
                "โหมด MIDI: ค้นหาจากคลังเพลง MIDI (NCN/EMK) ของเครื่องหลัก มี {midi_songs} เพลง"
            );
        }
        "video" => {
            "โหมดวิดีโอ: ค้นหาแบบเติมคำว่า “karaoke” ต่อท้ายอัตโนมัติ แล้วสตรีมวิดีโอ (ไม่ตัดเสียง ไม่มีเนื้อเพลง)"
        }
        "video_karaoke" => {
            "โหมดวิดีโอ + ตัดเสียงร้อง: ค้นหาแบบเติมคำว่า “karaoke” ต่อท้าย แล้วสตรีมวิดีโอพร้อมเสียงดนตรีที่ตัดเสียงร้อง"
        }
        _ => "โหมดคาราโอเกะ: ตัดเสียงร้อง + แสดงเนื้อเพลง",
    };
    hint.to_string()
}

pub fn added_message(mode: &str) -> &'static str {
    match mode {
        "video" => "เพิ่มเข้าคิวแล้ว โหมดวิดีโอ: พร้อมสตรีมวิดีโอ",
        "video_karaoke" => "เพิ่มเข้าคิวแล้ว โหมดวิดีโอ: กำลังแยกเสียงร้อง",
        MIDI => "เพิ่มเข้าคิวแล้ว กำลังเตรียมเสียงดนตรี",
        _ => "เพิ่มเข้าคิวแล้ว กำลังเตรียมเสียงร้อง",
    }
}

pub fn owner_text(name: &str) -> String {
    let name = if name.is_empty() {
        "ไม่ทราบชื่อ"
    } else {
        name
    };
    format!("เพิ่มโดย {name}")
}

/// The artist, or where the song is from. Empty for a MIDI file that names none.
pub fn artist_text(artist: &str, mode: &str) -> String {
    match artist {
        "" if mode != MIDI => "YouTube",
        artist => artist,
    }
    .to_string()
}

/// Drop the empty parts of a "a • b • c" line.
pub fn parts<const N: usize>(parts: [String; N]) -> Vec<String> {
    parts.into_iter().filter(|p| !p.is_empty()).collect()
}
