//! Finds the lyrics in what was heard. Singing is often misheard, so letters are compared
//! instead of words, and a line only moves when enough of it was recognized.

use std::collections::HashMap;

use crate::model::{LyricLine, char_ms, sing_ms};

/// Lyrics may be off by this much as a whole.
const MAX_SHIFT_SECS: f64 = 30.0;
/// Lines may be off by this much more or less than the lyrics as a whole.
const BAND_SECS: f64 = 6.0;
/// Steps in which the shift of the whole is looked for, and how many of them around one
/// count for it.
const SHIFT_STEP: f64 = 0.25;
const SHIFT_AROUND: usize = 3;
/// How much better another shift must fit than none.
const SHIFT_GAIN: f64 = 1.3;

const MATCH: f32 = 2.0;
const MISMATCH: f32 = -1.0;
const SKIP: f32 = -0.4;
/// Taken off a match for each second it is from where it is expected.
const PER_SEC: f32 = 0.15;
/// Fewer letters in a row match by chance.
const MIN_RUN: usize = 3;

/// Share of a line that must be recognized for its time to be trusted.
const LINE_SHARE: f64 = 0.5;
const MIN_LETTERS: usize = 4;
/// The lyrics are of this song if this much of what should have been heard was.
const SONG_SHARE: f64 = 0.35;
const MIN_LINES: usize = 3;
/// Lines on each side that a line is compared with, and how far it may be from them.
const NEIGHBOURS: usize = 3;
const ODD_SECS: f64 = 1.5;
/// The same for a line that was heard this well.
const SURE_SHARE: f64 = 0.8;
const ODD_SURE_SECS: f64 = 3.5;
/// Smaller errors stay: the lyrics may well be more exact than what was heard.
const FINE_SECS: f64 = 0.35;
/// The same where the recognizer gave the time of a longer phrase only.
const FINE_LOOSE_SECS: f64 = 1.0;
/// The recognizer notices a word this long after it starts.
const LATE_SECS: f64 = 0.15;

/// A letter and when it is sung.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letter {
    pub c: char,
    /// From the start of the song.
    pub at: f64,
    /// First of its word. The times of the others are estimated.
    pub first: bool,
}

/// A letter as it is compared: spelling that does not change much of the sound is dropped.
fn plain(c: char) -> Option<char> {
    match c {
        // Thai tone marks and the like, which are often misheard.
        '\u{0E47}'..='\u{0E4E}' => None,
        // Sara am is also written as two characters, of which this one is left.
        '\u{0E33}' => Some('\u{0E32}'),
        c if c.is_alphanumeric() || ('\u{0E30}'..='\u{0E3A}').contains(&c) => {
            c.to_lowercase().next()
        }
        _ => None,
    }
}

/// The letters of `text`, sung evenly from `start` to `end`.
pub fn spread(text: &str, start: f64, end: f64) -> Vec<Letter> {
    let whole = text.chars().map(char_ms).sum::<i64>().max(1) as f64;
    let (mut done, mut first) = (0, true);
    let mut letters = Vec::new();
    for c in text.chars() {
        let at = start + (end - start) * done as f64 / whole;
        done += char_ms(c);
        if let Some(c) = plain(c) {
            letters.push(Letter { c, at, first });
            first = false;
        }
    }
    letters
}

fn secs(ms: i64) -> f64 {
    ms as f64 / 1000.0
}

/// When the letters of line `index` are sung, as the lyrics have it.
fn written(lines: &[LyricLine], index: usize) -> Vec<Letter> {
    let line = &lines[index];
    let start = secs(line.t_ms);
    if !line.words.is_empty() {
        let words = line.words.iter().flat_map(|word| {
            let (from, to) = (secs(word.start_ms), secs(word.end_ms));
            spread(&word.text, start + from, start + to)
        });
        return words.collect();
    }
    let room = lines
        .get(index + 1)
        .map_or(f64::MAX, |next| secs(next.t_ms) - start);
    let length = secs(sing_ms(&line.text)).min(room.max(0.0));
    spread(&line.text, start, start + length)
}

/// By how many seconds the heard letters come after the written ones, as a whole.
fn shift(lines: &[Vec<Letter>], heard: &[Letter]) -> f64 {
    let triple = |w: &[Letter]| [w[0].c, w[1].c, w[2].c];
    let mut places: HashMap<[char; 3], Vec<f64>> = HashMap::new();
    for w in heard.windows(3) {
        places.entry(triple(w)).or_default().push(w[0].at);
    }
    let middle = (MAX_SHIFT_SECS / SHIFT_STEP) as usize;
    let mut votes = vec![0.0; 2 * middle + 1];
    for w in lines.iter().flat_map(|line| line.windows(3)) {
        let Some(places) = places.get(&triple(w)) else {
            continue;
        };
        for at in places {
            let steps = ((at - w[0].at) / SHIFT_STEP).round() as isize + middle as isize;
            if let Some(vote) = votes.get_mut(steps as usize) {
                // What is sung often says little about where it is.
                *vote += 1.0 / places.len() as f64;
            }
        }
    }
    let around = |at: usize| -> f64 {
        let end = (at + SHIFT_AROUND + 1).min(votes.len());
        votes[at.saturating_sub(SHIFT_AROUND)..end].iter().sum()
    };
    let best = |range: std::ops::Range<usize>| {
        range
            .map(|at| (at, around(at)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((middle, 0.0))
    };
    let near = (2.0 / SHIFT_STEP) as usize;
    let here = best(middle - near..middle + near + 1);
    let any = best(0..votes.len());
    let (at, _) = if any.1 > here.1 * SHIFT_GAIN {
        any
    } else {
        here
    };
    (at as f64 - middle as f64) * SHIFT_STEP
}

/// Pairs of written and heard letters, in order: the best way to line them up. Without a
/// `shift` the times written do not count.
fn pairs(written: &[Letter], heard: &[Letter], shift: Option<f64>) -> Vec<(usize, usize)> {
    #[derive(Clone, Copy, PartialEq)]
    enum Step {
        Both,
        Written,
        Heard,
    }
    let width = heard.len() + 1;
    let mut steps = vec![Step::Heard; (written.len() + 1) * width];
    let mut above: Vec<f32> = (0..width).map(|j| j as f32 * SKIP).collect();
    for (i, letter) in written.iter().enumerate() {
        let row = (i + 1) * width;
        let mut left = (i + 1) as f32 * SKIP;
        let mut diagonal = std::mem::replace(&mut above[0], left);
        steps[row] = Step::Written;
        for (j, other) in heard.iter().enumerate() {
            let off = shift.map_or(0.0, |shift| (other.at - letter.at - shift).abs());
            let both = if off > BAND_SECS {
                f32::MIN
            } else if letter.c == other.c {
                diagonal + MATCH - PER_SEC * off as f32
            } else {
                diagonal + MISMATCH
            };
            let (skip_written, skip_heard) = (above[j + 1] + SKIP, left + SKIP);
            let (score, step) = if both >= skip_written && both >= skip_heard {
                (both, Step::Both)
            } else if skip_written >= skip_heard {
                (skip_written, Step::Written)
            } else {
                (skip_heard, Step::Heard)
            };
            steps[row + j + 1] = step;
            diagonal = std::mem::replace(&mut above[j + 1], score);
            left = score;
        }
    }
    let (mut i, mut j) = (written.len(), heard.len());
    let mut pairs = Vec::new();
    while i > 0 && j > 0 {
        match steps[i * width + j] {
            Step::Both => {
                (i, j) = (i - 1, j - 1);
                if written[i].c == heard[j].c {
                    pairs.push((i, j));
                }
            }
            Step::Written => i -= 1,
            Step::Heard => j -= 1,
        }
    }
    pairs.reverse();
    let next = |a: &(usize, usize), b: &(usize, usize)| (a.0 + 1, a.1 + 1) == *b;
    let runs = pairs.chunk_by(next).filter(|run| run.len() >= MIN_RUN);
    runs.flatten().copied().collect()
}

/// How far a line is off.
#[derive(Clone, Copy, Debug)]
struct Found {
    line: usize,
    late: f64,
    /// How far it may be from the lines around it.
    odd: f64,
    /// An error smaller than this may be the recognizer's.
    fine: f64,
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// How far line `line` is off, by its `pairs` of written and heard letters.
fn judge(line: usize, timed: bool, letters: usize, pairs: &[(Letter, Letter)]) -> Option<Found> {
    let share = pairs.len() as f64 / letters as f64;
    if letters < MIN_LETTERS || share < LINE_SHARE {
        return None;
    }
    let late = |(written, heard): &(Letter, Letter)| heard.at - written.at;
    // A word that was heard to start is exact. Within a line without word times only its
    // start is.
    let exact = || pairs.iter().filter(|(_, heard)| heard.first);
    let start = exact().next().filter(|pair| pair.0.first);
    let (late, fine) = if timed {
        let exact: Vec<f64> = exact().map(late).collect();
        let fine = if exact.is_empty() {
            FINE_LOOSE_SECS
        } else {
            FINE_SECS
        };
        let all = || pairs.iter().map(late).collect();
        (median(if exact.is_empty() { all() } else { exact }), fine)
    } else if let Some(pair) = start {
        (late(pair), FINE_SECS)
    } else {
        (late(&pairs[0]), FINE_LOOSE_SECS)
    };
    Some(Found {
        line,
        late: late - LATE_SECS,
        odd: if share >= SURE_SHARE && fine == FINE_SECS {
            ODD_SURE_SECS
        } else {
            ODD_SECS
        },
        fine,
    })
}

/// Drop lines that are off in another way than the ones around them.
fn without_odd(found: &[Found]) -> Vec<Found> {
    let keep = |(i, one): (usize, &Found)| {
        let end = (i + NEIGHBOURS + 1).min(found.len());
        let around = &found[i.saturating_sub(NEIGHBOURS)..end];
        let usual = median(around.iter().map(|f| f.late).collect());
        ((one.late - usual).abs() <= one.odd).then_some(*one)
    };
    found.iter().enumerate().filter_map(keep).collect()
}

/// When each line should start, in milliseconds, or `None` when that is not clear: too
/// little was heard so far, or these are not the lyrics of the song. `heard` is in order,
/// and `listened` tells whether a time was listened to.
pub fn line_times(
    lines: &[LyricLine],
    heard: &[Letter],
    listened: impl Fn(f64) -> bool,
) -> Option<Vec<i64>> {
    let written: Vec<Vec<Letter>> = (0..lines.len()).map(|i| written(lines, i)).collect();
    let shift = shift(&written, heard);
    let owners: Vec<usize> = written
        .iter()
        .enumerate()
        .flat_map(|(line, letters)| letters.iter().map(move |_| line))
        .collect();
    let letters: Vec<Letter> = written.iter().flatten().copied().collect();
    let pairs = pairs(&letters, heard, Some(shift));

    let mut found = Vec::new();
    for run in pairs.chunk_by(|a, b| owners[a.0] == owners[b.0]) {
        let line = owners[run[0].0];
        let run: Vec<_> = run.iter().map(|&(i, j)| (letters[i], heard[j])).collect();
        let timed = !lines[line].words.is_empty();
        found.extend(judge(line, timed, written[line].len(), &run));
    }
    let expected = letters.iter().filter(|l| listened(l.at + shift)).count();
    let found = without_odd(&found);
    if found.len() < MIN_LINES || (pairs.len() as f64) < SONG_SHARE * expected as f64 {
        return None;
    }

    let usual = |some: &[Found]| median(some.iter().map(|f| f.late).collect());
    let first = usual(&found[..MIN_LINES]);
    let last = usual(&found[found.len() - MIN_LINES..]);
    let late = |line: usize| -> f64 {
        let after = found.partition_point(|f| f.line < line);
        let (late, fine) = match (after.checked_sub(1).map(|i| found[i]), found.get(after)) {
            (_, Some(this)) if this.line == line => (this.late, this.fine),
            (None, _) => (first, FINE_SECS),
            (_, None) => (last, FINE_SECS),
            // Not recognized: like the lines around it.
            (Some(a), Some(b)) => {
                let t = |line: usize| lines[line].t_ms as f64;
                let way = (t(line) - t(a.line)) / (t(b.line) - t(a.line)).max(1.0);
                (a.late + (b.late - a.late) * way, a.fine.max(b.fine))
            }
        };
        if late.abs() < fine { 0.0 } else { late }
    };
    let mut times = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        let time = line.t_ms + (late(index) * 1000.0).round() as i64;
        // Lines stay in order.
        times.push(time.max(times.last().copied().unwrap_or(0)));
    }
    Some(times)
}

/// When each of `lines` is sung, for lyrics without times, or `None` if too little of them was
/// heard. All of the song must have been listened to. `heard` is in order.
pub fn place(lines: &[&str], heard: &[Letter]) -> Option<Vec<i64>> {
    let written: Vec<Vec<Letter>> = lines.iter().map(|line| spread(line, 0.0, 0.0)).collect();
    let owned = |(line, letters): (usize, &Vec<Letter>)| vec![line; letters.len()];
    let owners: Vec<usize> = written.iter().enumerate().flat_map(owned).collect();
    let letters: Vec<Letter> = written.iter().flatten().copied().collect();
    let pairs = pairs(&letters, heard, None);
    if (pairs.len() as f64) < SONG_SHARE * letters.len() as f64 {
        return None;
    }
    // Time to sing up to each line, and how long a letter takes in it.
    let sung = |line: &str| secs(line.chars().map(char_ms).sum());
    let mut before = vec![0.0];
    for line in lines {
        before.push(before[before.len() - 1] + sung(line));
    }
    let mut found: Vec<(usize, f64)> = Vec::new();
    let mut first = 0;
    for run in pairs.chunk_by(|a, b| owners[a.0] == owners[b.0]) {
        let line = owners[run[0].0];
        let start = owners.partition_point(|owner| *owner < line);
        let total = written[line].len();
        if total < MIN_LETTERS || (run.len() as f64) < LINE_SHARE * total as f64 {
            continue;
        }
        // Its start may be misheard: back from the first letter that was not.
        let skipped = (run[0].0 - start) as f64 / total as f64;
        let back = skipped * sung(lines[line]);
        // Not before what was heard of the lines before it.
        let earliest = found.last().map_or(0.0, |(_, at)| *at);
        let at = (heard[run[0].1].at - back).max(earliest);
        // A breath in between: it starts after that.
        let from = heard[first..=run[0].1]
            .iter()
            .rev()
            .take_while(|l| l.at >= at);
        let at = from.last().map_or(at, |letter| letter.at);
        first = run[0].1;
        found.push((line, at));
    }
    if found.len() < MIN_LINES {
        return None;
    }
    let time = |line: usize| {
        let after = found.partition_point(|(other, _)| *other < line);
        match (after.checked_sub(1).map(|i| found[i]), found.get(after)) {
            (_, Some((this, at))) if *this == line => *at,
            (None, Some((b, at))) => at - (before[*b] - before[line]),
            (Some((a, at)), None) => at + before[line] - before[a],
            // Not recognized: between the lines around it.
            (Some((a, from)), Some((b, to))) => {
                let way = (before[line] - before[a]) / (before[*b] - before[a]).max(0.001);
                // Sung right after the one before, if there is time for more.
                (from + (to - from) * way).min(from + (before[line] - before[a]) * 2.0)
            }
            (None, None) => 0.0,
        }
    };
    let mut times: Vec<i64> = Vec::with_capacity(lines.len());
    for line in 0..lines.len() {
        let at = (time(line) * 1000.0).round() as i64;
        times.push(at.max(times.last().copied().unwrap_or(0)));
    }
    Some(times)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::LyricWord;

    const SONG: [(i64, &str); 8] = [
        (10_000, "ลมอ่อนพัดโชยมา"),
        (15_000, "เหลือเพียงกลิ่นหัวใจ"),
        (20_000, "รักยังไม่จางไป"),
        (25_000, "ยังหอมรัญจวนชวนให้ฝัน"),
        (30_000, "ซ่อนเธอไว้ในใจ"),
        (45_000, "เจ้าดอกไม้ซ่อนกลิ่น"),
        (50_000, "ทัดเธอไว้ในใจ"),
        (55_000, "ซ่อนเธอไว้ในใจ"),
    ];

    fn song() -> Vec<LyricLine> {
        SONG.map(|(t, text)| LyricLine::new(t, text)).to_vec()
    }

    /// What is heard when each line is sung `late(line)` seconds after it is written.
    fn sung(late: impl Fn(usize) -> f64) -> Vec<Letter> {
        let lines = SONG.iter().enumerate().flat_map(|(i, (t, text))| {
            let start = secs(*t) + late(i) + LATE_SECS;
            spread(text, start, start + 3.0)
        });
        lines.collect()
    }

    fn off(times: &[i64]) -> Vec<i64> {
        times
            .iter()
            .zip(SONG)
            .map(|(t, (was, _))| t - was)
            .collect()
    }

    #[test]
    fn a_shift_of_the_whole_song_is_found() {
        for late in [-7.0, 2.5, 12.0] {
            let times = line_times(&song(), &sung(|_| late), |_| true).unwrap();
            assert_eq!(off(&times), [(late * 1000.0) as i64; 8]);
        }
    }

    #[test]
    fn good_lyrics_stay_as_they_are() {
        let times = line_times(&song(), &sung(|i| [0.3, -0.2][i % 2]), |_| true);
        assert_eq!(off(&times.unwrap()), [0; 8]);
    }

    #[test]
    fn each_part_of_a_song_can_be_off_differently() {
        let late = |i: usize| if i < 5 { 1.0 } else { 3.0 };
        let times = line_times(&song(), &sung(late), |_| true).unwrap();
        assert_eq!(off(&times)[..2], [1000; 2]);
        assert_eq!(off(&times)[6..], [3000; 2]);
    }

    #[test]
    fn what_was_not_heard_follows_the_rest() {
        // Only the first half so far, without its third line.
        let heard: Vec<Letter> = sung(|_| 2.0)
            .into_iter()
            .filter(|l| l.at < 35.0 && !(21.0..26.0).contains(&l.at))
            .collect();
        let times = line_times(&song(), &heard, |at| at < 36.0).unwrap();
        assert_eq!(off(&times), [2000; 8]);
    }

    #[test]
    fn lyrics_of_another_song_are_left_alone() {
        let mut heard = Vec::new();
        for (i, text) in ["Look at the stars", "look how they shine", "for you"]
            .iter()
            .enumerate()
        {
            let start = 10.0 + 5.0 * i as f64;
            heard.extend(spread(text, start, start + 3.0));
        }
        assert!(line_times(&song(), &heard, |_| true).is_none());
        assert!(line_times(&song(), &[], |_| true).is_none());
        // One line in common is not enough.
        let one: Vec<Letter> = sung(|_| 0.0).into_iter().take(12).collect();
        assert!(line_times(&song(), &one, |_| true).is_none());
    }

    #[test]
    fn misheard_words_do_not_matter() {
        let wrong = [
            "ลมอ่อนพัดช้อยมา",
            "เลือกเพียงกลิ่นหัวใจ",
            "รับยังไม่จ้างไป",
            "ยังหอมรันชวนชวนให้ฟัง",
            "สอนเธอไว้ในใจ",
            "เจ้าดอกไม้ซ่อนเกร็ง",
            "ทักเธอไว้ในใจ",
            "ซ้อนเธอไว้ในใจ",
        ];
        let mut heard = Vec::new();
        for ((t, _), text) in SONG.iter().zip(wrong) {
            let start = secs(*t) + 2.0 + LATE_SECS;
            heard.extend(spread(text, start, start + 3.0));
        }
        let times = line_times(&song(), &heard, |_| true).unwrap();
        for off in off(&times) {
            assert!((off - 2000).abs() <= 300, "{off}");
        }
    }

    #[test]
    fn word_times_are_compared_too_and_order_is_kept() {
        let mut lines = song();
        for line in &mut lines {
            let text = line.text.clone();
            line.words = vec![LyricWord {
                start_ms: 0,
                end_ms: 3000,
                text,
            }];
        }
        let times = line_times(&lines, &sung(|_| -1.0), |_| true).unwrap();
        assert_eq!(off(&times), [-1000; 8]);
        let early = line_times(&lines, &sung(|i| -4.0 * (i % 2) as f64), |_| true);
        assert!(early.is_none_or(|times| times.is_sorted()));
    }
}
