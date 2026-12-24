//! Translates lyrics the way Aeri (<https://github.com/grapedjuice/ytm-rs>) does:
//! with Better Lyrics' Unison service first and Google Translate's keyless web
//! endpoint for the rest. Only the words are sent.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use serde_json::{Value, json};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use super::translation_cache;
use crate::model::Lyrics;

const UNISON_URL: &str = "https://unison.betterlyrics.org/translate";
const GOOGLE_URL: &str = "https://translate.googleapis.com/translate_a/single";
const TIMEOUT: Duration = Duration::from_secs(15);
/// Most characters sent at once.
const MAX_CHARS: usize = 2_000;

/// A language lyrics can be translated to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Thai,
    English,
    Japanese,
    Korean,
    Chinese,
}

impl Language {
    pub const ALL: [Self; 5] = [
        Self::Thai,
        Self::English,
        Self::Japanese,
        Self::Korean,
        Self::Chinese,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Thai => "th",
            Self::English => "en",
            Self::Japanese => "ja",
            Self::Korean => "ko",
            Self::Chinese => "zh-CN",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lang| lang.code() == code)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Thai => "ไทย",
            Self::English => "อังกฤษ",
            Self::Japanese => "ญี่ปุ่น",
            Self::Korean => "เกาหลี",
            Self::Chinese => "จีน (ตัวย่อ)",
        }
    }

    /// Whether most of a line is already written in this language. English
    /// shares its letters with others, so that is left to the service. `kana`
    /// tells Japanese songs from Chinese ones in lines of Han characters only.
    fn is_written_in(self, line: &str, kana: bool) -> bool {
        let own = |c: char| match self {
            Self::Thai => matches!(c, '\u{0E00}'..='\u{0E7F}'),
            Self::English => false,
            Self::Japanese => is_kana(c) || kana && is_han(c),
            Self::Korean => is_hangul(c),
            Self::Chinese => !kana && is_han(c),
        };
        let letters = line.chars().filter(|c| c.is_alphabetic());
        let (mut all, mut same) = (0, 0);
        for c in letters {
            all += 1;
            same += usize::from(own(c));
        }
        same * 2 > all
    }

    /// Whether a translation still has letters of another language in it, as
    /// services answer when they take a line for a language it is not in.
    fn is_garbled(self, text: &str) -> bool {
        text.chars().any(|c| match self {
            Self::Japanese => is_hangul(c),
            Self::Korean => is_kana(c) || is_han(c),
            Self::Chinese => is_hangul(c) || is_kana(c),
            Self::Thai | Self::English => is_hangul(c) || is_kana(c) || is_han(c),
        })
    }
}

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{AC00}'..='\u{D7AF}')
}

fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{30FA}' | '\u{30FC}'..='\u{30FF}')
}

fn is_han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}')
}

/// What the lines of a song mean in another language.
#[derive(Clone, Debug)]
pub struct Translation {
    pub language: Language,
    /// By trimmed line. Lines that need no translation are missing.
    lines: HashMap<String, String>,
}

impl Translation {
    pub fn line(&self, text: &str) -> Option<&str> {
        self.lines.get(text.trim()).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    #[cfg(test)]
    pub fn of(language: Language, lines: &[(&str, &str)]) -> Self {
        let lines = lines.iter().map(|(a, b)| (a.to_string(), b.to_string()));
        Self {
            language,
            lines: lines.collect(),
        }
    }
}

/// Translate every line that is not in `language` yet, in the order Aeri asks:
/// what came with the lyrics, then Unison, then Google for what is still missing.
/// Finished translations are kept in `cache`.
pub async fn translate(
    http: &reqwest::Client,
    cache: &Path,
    lyrics: &Lyrics,
    language: Language,
) -> Result<Translation, String> {
    let mut lines = shipped(lyrics, language);
    let mut wanted = wanted_lines(lyrics, language);
    wanted.retain(|line| !lines.contains_key(*line));
    if wanted.is_empty() {
        return Ok(Translation { language, lines });
    }
    // Older versions kept garbled lines too: those songs are asked for again.
    let kept = translation_cache::load(cache, &wanted, language)
        .filter(|kept| !kept.values().any(|text| language.is_garbled(text)));
    if let Some(kept) = kept {
        lines.extend(kept);
        return Ok(Translation { language, lines });
    }

    let mut translated = HashMap::new();
    let mut missing = Vec::new();
    for (_, group) in by_source(&wanted) {
        match ask_unison(http, &group, language).await {
            Ok(answers) => {
                for (line, answer) in group.into_iter().zip(answers) {
                    match answer {
                        Answer::Translated(text) => {
                            translated.insert(line.to_string(), text);
                        }
                        Answer::Same => {}
                        Answer::Missing => missing.push(line),
                    }
                }
            }
            Err(error) => {
                eprintln!("[lyrics] Unison: {error}");
                missing.extend(group);
            }
        }
    }
    match ask_google(&missing, language).await {
        Ok(found) => {
            translated.extend(found);
            if let Err(e) = translation_cache::store(cache, &wanted, language, &translated) {
                eprintln!("[lyrics] เก็บคำแปลไม่สำเร็จ: {e}");
            }
        }
        // Some lines are better than none, but the rest is asked for next time.
        Err(error) if !translated.is_empty() => {
            eprintln!("[lyrics] แปลได้ไม่ครบทุกบรรทัด: {error}");
        }
        Err(error) => return Err(error),
    }
    lines.extend(translated);
    Ok(Translation { language, lines })
}

/// The translations that came with the lyrics.
fn shipped(lyrics: &Lyrics, language: Language) -> HashMap<String, String> {
    let base = |code: &str| {
        let base = code.split(['-', '_']).next().unwrap_or_default();
        base.to_ascii_lowercase()
    };
    let wanted = base(language.code());
    let exact = |code: &str| {
        let code = code.to_ascii_lowercase();
        code == language.code().to_ascii_lowercase() || code == "zh-hans"
    };
    let mut lines = HashMap::new();
    for line in &lyrics.synced {
        let same = line.translations.iter().filter(|(l, _)| base(l) == wanted);
        let best = same.min_by_key(|(code, _)| !exact(code));
        if let Some((_, text)) = best
            && plain_form(text) != plain_form(&line.text)
        {
            let key = line.text.trim().to_string();
            lines.entry(key).or_insert_with(|| text.trim().to_string());
        }
    }
    lines
}

/// What Unison says about a line.
#[derive(Debug, PartialEq)]
enum Answer {
    Translated(String),
    /// It needs no translation.
    Same,
    Missing,
}

/// Better Lyrics' service, which takes all the lines at once.
async fn ask_unison(
    http: &reqwest::Client,
    lines: &[&str],
    language: Language,
) -> Result<Vec<Answer>, String> {
    let request = http
        .post(UNISON_URL)
        .json(&json!({ "lines": lines, "to": language.code() }))
        .timeout(TIMEOUT);
    let response = request.send().await.and_then(|r| r.error_for_status());
    let response = response.map_err(|e| e.without_url().to_string())?;
    let answer = response.json().await;
    let answer = answer.map_err(|e| e.without_url().to_string())?;
    read_unison(&answer, lines, language)
}

fn read_unison(answer: &Value, lines: &[&str], language: Language) -> Result<Vec<Answer>, String> {
    let rows = answer["lines"].as_array().ok_or("no lines")?;
    if rows.len() != lines.len() {
        return Err(format!("{} lines for {}", rows.len(), lines.len()));
    }
    let read = |(row, line): (&Value, &&str)| {
        if row["needsTranslation"] == false {
            return Answer::Same;
        }
        match row["translation"].as_str().map(str::trim) {
            None | Some("") => Answer::Missing,
            Some(text) if plain_form(text) == plain_form(line) => Answer::Same,
            Some(text) if language.is_garbled(text) => Answer::Missing,
            Some(text) => Answer::Translated(text.to_string()),
        }
    };
    Ok(rows.iter().zip(lines).map(read).collect())
}

async fn ask_google(lines: &[&str], language: Language) -> Result<HashMap<String, String>, String> {
    let mut translated = HashMap::new();
    // A stack, so that a batch that comes back garbled can be cut in two.
    let mut batches = batches(lines);
    batches.reverse();
    while let Some((source, batch)) = batches.pop() {
        let answer = ask(batch.join("\n"), source, language).await?;
        match read_answer(&answer, &batch, language)? {
            Some(found) => translated.extend(found),
            None if batch.len() > 1 => {
                let (first, second) = batch.split_at(batch.len() / 2);
                batches.push((source, second.to_vec()));
                batches.push((source, first.to_vec()));
            }
            None => {}
        }
    }
    Ok(translated)
}

/// The different lines worth sending, in song order.
fn wanted_lines(lyrics: &Lyrics, language: Language) -> Vec<&str> {
    let synced = lyrics.synced.iter().map(|line| line.text.as_str());
    // The plain text is only shown when there are no timed lines.
    let plain = lyrics.plain.as_deref().filter(|_| lyrics.synced.is_empty());
    let all: Vec<&str> = synced
        .chain(plain.into_iter().flat_map(str::lines))
        .map(str::trim)
        .collect();
    let kana = all.iter().any(|line| line.chars().any(is_kana));
    let mut seen = HashSet::new();
    all.into_iter()
        .filter(|line| line.chars().any(char::is_alphabetic))
        .filter(|line| !language.is_written_in(line, kana))
        .filter(|line| seen.insert(*line))
        .collect()
}

/// Lines by the language they are in, as far as their letters tell. The
/// services guess one language per request, so the few Korean lines of a mostly
/// English song would be read as English.
fn by_source<'a>(lines: &[&'a str]) -> Vec<(&'static str, Vec<&'a str>)> {
    let latin = |c: char| c < '\u{0250}' || matches!(c, '\u{1E00}'..='\u{1EFF}');
    let kana = lines.iter().any(|line| line.chars().any(is_kana));
    let source = |line: &str| {
        let has = |test: fn(char) -> bool| line.chars().any(test);
        if has(is_hangul) {
            "ko"
        } else if has(is_kana) || kana && has(is_han) {
            "ja"
        } else if line.chars().filter(|c| c.is_alphabetic()).all(latin) {
            // Many languages share these letters.
            LATIN
        } else {
            "auto"
        }
    };
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for line in lines {
        let source = source(line);
        match groups.iter_mut().find(|(other, _)| *other == source) {
            Some((_, group)) => group.push(line),
            None => groups.push((source, vec![line])),
        }
    }
    groups
}

const LATIN: &str = "latin";

/// Requests for Google, each with the language its lines are in.
fn batches<'a>(lines: &[&'a str]) -> Vec<(&'static str, Vec<&'a str>)> {
    let mut batches = Vec::new();
    for (source, group) in by_source(lines) {
        let source = if source == LATIN { "auto" } else { source };
        let mut batch = Vec::new();
        let mut size = 0;
        for line in group {
            let chars = line.chars().count() + 1;
            if size + chars > MAX_CHARS && !batch.is_empty() {
                batches.push((source, std::mem::take(&mut batch)));
                size = 0;
            }
            size += chars;
            batch.push(line);
        }
        batches.push((source, batch));
    }
    batches
}

async fn ask(text: String, source: &'static str, language: Language) -> Result<Value, String> {
    let request = tokio::task::spawn_blocking(move || ask_blocking(&text, source, language));
    request.await.map_err(|e| format!("แปลไม่สำเร็จ: {e}"))?
}

fn ask_blocking(text: &str, source: &str, language: Language) -> Result<Value, String> {
    static AGENT: LazyLock<Agent> = LazyLock::new(|| {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier);
        let config = Agent::config_builder()
            .user_agent("Rustoke/0.1 (karaoke desktop app)")
            .timeout_global(Some(TIMEOUT))
            .tls_config(tls.build());
        config.build().into()
    });
    let query = [
        ("client", "gtx"),
        ("sl", source),
        ("tl", language.code()),
        ("dt", "t"),
    ];
    let response = AGENT
        .post(GOOGLE_URL)
        .query_pairs(query)
        .send_form([("q", text)]);
    let mut response = response.map_err(|e| match e {
        ureq::Error::StatusCode(429) => {
            "Google Translate จำกัดการใช้งานชั่วคราว จะลองใหม่ให้เอง".to_string()
        }
        ureq::Error::StatusCode(code) => format!("Google Translate ตอบผิดพลาด (HTTP {code})"),
        e => format!("ติดต่อ Google Translate ไม่ได้: {e}"),
    })?;
    let answer = response.body_mut().read_json();
    answer.map_err(|e| format!("อ่านคำแปลไม่สำเร็จ: {e}"))
}

/// Match an answer with the lines sent. `None` when their number differs.
fn read_answer(
    answer: &Value,
    batch: &[&str],
    language: Language,
) -> Result<Option<Vec<(String, String)>>, String> {
    let parts = answer[0].as_array().ok_or("รูปแบบคำแปลไม่ถูกต้อง")?;
    // The whole batch already was in the wanted language.
    if answer[2].as_str() == Some(language.code()) {
        return Ok(Some(Vec::new()));
    }
    let text: String = parts.iter().filter_map(|part| part[0].as_str()).collect();
    let translated: Vec<&str> = text.trim().lines().map(str::trim).collect();
    if translated.len() != batch.len() {
        return Ok(None);
    }
    let pairs = batch.iter().zip(translated);
    let changed = pairs.filter(|(from, to)| {
        !to.is_empty() && !language.is_garbled(to) && plain_form(from) != plain_form(to)
    });
    Ok(Some(
        changed
            .map(|(from, to)| (from.to_string(), to.to_string()))
            .collect(),
    ))
}

/// A line without case, spaces and punctuation, to tell real changes.
fn plain_form(line: &str) -> String {
    let letters = line.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::LyricLine;

    fn plain(text: &str) -> Lyrics {
        Lyrics {
            synced: Vec::new(),
            plain: Some(text.into()),
        }
    }

    #[test]
    fn only_lines_in_other_languages_are_sent_and_once() {
        let song = plain("ฉันรักเธอ\nI love you\n\n♪\nบอกว่า love เธอ\n I love you ");
        assert_eq!(wanted_lines(&song, Language::Thai), ["I love you"]);
        assert_eq!(wanted_lines(&song, Language::English).len(), 3);

        let japanese = plain("夜に駆ける\n永遠");
        assert!(wanted_lines(&japanese, Language::Japanese).is_empty());
        assert_eq!(wanted_lines(&japanese, Language::Chinese).len(), 2);
        let chinese = plain("月亮代表我的心");
        assert!(wanted_lines(&chinese, Language::Chinese).is_empty());
        assert_eq!(wanted_lines(&chinese, Language::Japanese).len(), 1);
        assert!(wanted_lines(&plain("사랑해 baby"), Language::Korean).len() == 1);
        assert!(wanted_lines(&plain("너를 사랑해 oh"), Language::Korean).is_empty());
    }

    #[test]
    fn timed_lines_win_over_the_plain_text() {
        let mut song = plain("other");
        song.synced = vec![LyricLine::new(0, "timed")];
        assert_eq!(wanted_lines(&song, Language::Thai), ["timed"]);
    }

    #[test]
    fn batches_keep_scripts_apart_and_stay_small() {
        assert_eq!(
            batches(&["hello", "사랑해 baby", "café", "永遠", "夜に", "любовь"]),
            [
                ("auto", vec!["hello", "café"]),
                ("ko", vec!["사랑해 baby"]),
                ("ja", vec!["永遠", "夜に"]),
                ("auto", vec!["любовь"]),
            ]
        );
        assert!(batches(&[]).is_empty());
        let long = "a".repeat(900);
        let sizes: Vec<_> = batches(&[long.as_str(); 5])
            .iter()
            .map(|(_, b)| b.len())
            .collect();
        assert_eq!(sizes, [2, 2, 1]);
        assert_eq!(batches(&[long.repeat(6).as_str()]).len(), 1);
    }

    #[test]
    fn answers_are_matched_line_by_line() {
        let answer = json!([[["สวัสดี\n", "Hello\n"], ["na na", "Na na!"]], null, "en"]);
        let read = |batch: &[&str], language| read_answer(&answer, batch, language).unwrap();
        // A line that comes back the same is not a translation.
        assert_eq!(
            read(&["Hello", "Na na!"], Language::Thai),
            Some(vec![("Hello".to_string(), "สวัสดี".to_string())])
        );
        assert_eq!(read(&["Hello"], Language::Thai), None);
        assert_eq!(read(&["Hello", "Na na!"], Language::English), Some(vec![]));
        assert!(read_answer(&json!({}), &["Hello"], Language::Thai).is_err());
    }

    #[test]
    fn translations_that_came_with_the_lyrics_win() {
        let mut line = LyricLine::new(0, "夜に駆ける");
        line.translations = vec![
            ("zh-Hant".into(), "奔向夜晚".into()),
            ("zh-Hans".into(), "向夜晚奔去".into()),
            ("en-US".into(), "Racing into the night".into()),
        ];
        let song = Lyrics {
            synced: vec![line],
            plain: None,
        };
        let find = |language| shipped(&song, language).remove("夜に駆ける");
        assert_eq!(find(Language::Chinese).as_deref(), Some("向夜晚奔去"));
        assert_eq!(
            find(Language::English).as_deref(),
            Some("Racing into the night")
        );
        assert_eq!(find(Language::Thai), None);
    }

    #[test]
    fn unison_answers_are_told_apart() {
        let answer = json!({"lines": [
            {"translation": "สวัสดี", "needsTranslation": true},
            {"translation": "La la!", "needsTranslation": true},
            {"translation": null, "needsTranslation": true},
            {"translation": null, "needsTranslation": false},
            {"translation": "อูรี 둘이 나란히", "needsTranslation": true},
        ]});
        let read = |lines: &[&str]| read_unison(&answer, lines, Language::Thai);
        let hello = Answer::Translated("สวัสดี".into());
        assert_eq!(
            read(&["Hello", "la la", "x", "y", "우리 둘이 나란히"]).unwrap(),
            [
                hello,
                Answer::Same,
                Answer::Missing,
                Answer::Same,
                // Taken for English and only half spelled out.
                Answer::Missing,
            ]
        );
        assert!(read(&["Hello"]).is_err());
        assert!(read_unison(&json!({"error": "no"}), &["Hello"], Language::Thai).is_err());
    }

    #[test]
    fn garbled_translations_are_noticed() {
        assert!(Language::Thai.is_garbled("보อีจิ (봐)"));
        assert!(Language::Thai.is_garbled("しょがない"));
        assert!(!Language::Thai.is_garbled("เราสองคนเคียงข้างกัน baby"));
        assert!(!Language::Japanese.is_garbled("二人で並んで"));
        assert!(!Language::Chinese.is_garbled("我们俩并肩"));
        assert!(!Language::Korean.is_garbled("우리 둘이"));
    }

    #[tokio::test]
    #[ignore = "needs the internet"]
    async fn live_korean_lines_of_an_english_song() {
        let korean = [
            "우리 둘이 나란히",
            "보이지 (봐)",
            "누구보다도",
            "떨리는 지금도",
        ];
        let song = plain(&format!(
            "I'm super shy\nFollow me\nYou're on my mind all the time\nLooking pretty\n{}",
            korean.join("\n")
        ));
        let http = reqwest::Client::new();
        let cache = std::env::temp_dir().join(format!("rustoke-live-{}", uuid::Uuid::new_v4()));
        // As kept by the versions that sent all the lines at once.
        let wanted = wanted_lines(&song, Language::Thai);
        let old = HashMap::from([(korean[0].to_string(), "อูรี 둘이 나란히".to_string())]);
        translation_cache::store(&cache, &wanted, Language::Thai, &old).unwrap();
        let google = ask_google(&korean, Language::Thai).await;
        println!("Google: {google:?}");
        let found = translate(&http, &cache, &song, Language::Thai).await;
        let _ = std::fs::remove_dir_all(&cache);
        let found = found.unwrap();
        for line in wanted {
            println!("{line} = {:?}", found.line(line));
            assert!(
                found
                    .line(line)
                    .is_some_and(|t| !Language::Thai.is_garbled(t))
            );
        }
    }

    #[tokio::test]
    #[ignore = "needs the internet"]
    async fn live_translation() {
        // As long as a real song.
        let verses: Vec<String> = (1..=60).map(|n| format!("I count {n} stars")).collect();
        let song = plain(&format!("Stand by me\n{}", verses.join("\n")));
        let http = reqwest::Client::new();
        let cache = std::env::temp_dir().join(format!("rustoke-live-{}", uuid::Uuid::new_v4()));
        let wanted = wanted_lines(&song, Language::Thai);
        let unison = ask_unison(&http, &wanted, Language::Thai).await;
        println!("Unison: {:?}", unison.map(|answers| answers.len()));
        let google = ask_google(&["Stand by me"], Language::Thai).await;
        println!("Google: {google:?}");
        for language in Language::ALL {
            let found = translate(&http, &cache, &song, language).await.unwrap();
            println!(
                "{language:?}: {} {:?}",
                found.len(),
                found.line("Stand by me")
            );
            assert_eq!(found.len() > 50, language != Language::English);
        }
        let started = std::time::Instant::now();
        let again = translate(&http, &cache, &song, Language::Thai).await;
        assert!(again.unwrap().len() > 50 && started.elapsed().as_millis() < 50);
        let _ = std::fs::remove_dir_all(&cache);
    }
}
