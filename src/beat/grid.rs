//! Turns the model's frame-by-frame guesses into a steady count: beats that keep
//! a tempo through quiet parts, and bars that keep their length.

use super::{Beat, Beats, FPS};

/// Distance between beats that is looked for, in frames: 50 to 214 a minute.
const SHORTEST: f32 = 14.0;
const LONGEST: f32 = 60.0;
/// Step from one tempo that is tried to the next.
const NEXT_TEMPO: f32 = 1.07;
/// A slower tempo is taken when it fits this well, compared to the best.
const SLOWER: f32 = 0.9;
/// How far beats may be from the tempo of the song, how easily they leave it,
/// and how easily the tempo changes from one beat to the next.
const REACH: f32 = 0.12;
const PULL: f32 = 0.08;
const LOOSE: f32 = 0.04;
/// Limits of what one frame can say for or against a beat.
const AGAINST: f32 = -1.0;
const FOR: f32 = 4.0;
/// The same for the first beat of a bar.
const DOWN_AGAINST: f32 = -3.0;
/// A beat this likely is really heard. The others are only counted.
const HEARD: f32 = 1.0;
/// Cost of a bar cut short.
const CUT: f32 = 8.0;
/// Bars that are looked for, the usual one first.
const BARS: [usize; 3] = [4, 3, 6];
/// Fewer beats than this are not a count.
const FEWEST: usize = 8;
/// Least average score of a beat. Below it the tempo is a guess, often a wrong one:
/// an intro too short or too free to tell.
const SURE: f32 = 1.5;
/// How much better another bar than the usual one has to fit.
const UNUSUAL: f32 = 8.0;
/// Beats closer than this, in frames, are not what a foot taps: in bars of six
/// and of three, every third one is.
const QUICK_SIX: f64 = 20.0;
const QUICK_THREE: f64 = 15.8;

/// A part of a song: its first frame, and how likely its frames are a beat and
/// the first of a bar.
pub type Part<'a> = (usize, &'a [f32], &'a [f32]);

/// Beats of the known parts of a song. All have one tempo, that of the song.
pub fn count(parts: &[Part]) -> Beats {
    let beats: Vec<Vec<f32>> = parts.iter().map(|(_, beat, _)| beat.to_vec()).collect();
    let (score, found, gap) = follow(parts, &beats, song_gap(&beats));
    let number: usize = found.iter().map(Vec::len).sum();
    if number < FEWEST || score < SURE * number as f32 {
        return Beats::default();
    }
    let runs = runs(parts, &found, gap);
    let (bar, places) = best_bar(&runs, &BARS);
    if !(bar == 6 && gap < QUICK_SIX || bar == 3 && gap < QUICK_THREE) {
        return beats_of(runs, places, bar, gap);
    }
    // Every third beat, beginning with those that start a bar.
    let taps: Vec<Vec<f32>> = parts
        .iter()
        .map(|(_, beat, down)| tapped(beat, down))
        .collect();
    let (_, found, gap) = follow(parts, &taps, 3.0 * gap);
    let runs = self::runs(parts, &found, gap);
    let (bar, places) = best_bar(&runs, &BARS[..2]);
    beats_of(runs, places, bar, gap)
}

fn beats_of(runs: Vec<Run>, places: Vec<Vec<usize>>, bar: usize, gap: f64) -> Beats {
    let beats = runs.into_iter().zip(places).flat_map(|(run, places)| {
        let beats = run.secs.into_iter().zip(places);
        beats.map(|(secs, place)| Beat { secs, place })
    });
    Beats {
        beats: beats.collect(),
        bar,
        bpm: 60.0 * FPS / gap,
    }
}

/// How likely a frame is a beat that starts a bar, or at least a beat.
fn tapped(beat: &[f32], down: &[f32]) -> Vec<f32> {
    let both = beat.iter().zip(down).map(|(&beat, down)| {
        let down = if beat > 0.0 {
            down.clamp(0.0, FOR)
        } else {
            0.0
        };
        (beat.clamp(AGAINST, FOR) + down) / 2.0
    });
    both.collect()
}

/// About how far apart the beats of the song are, in frames.
fn song_gap(parts: &[Vec<f32>]) -> f64 {
    let tempos = std::iter::successors(Some(SHORTEST), |gap| Some(gap * NEXT_TEMPO));
    let tried: Vec<(f32, f32)> = tempos
        .take_while(|gap| *gap <= LONGEST)
        .map(|gap| {
            (
                gap,
                parts.iter().map(|beat| steady_beats(beat, gap).0).sum(),
            )
        })
        .collect();
    let most = tried.iter().map(|(_, score)| *score).fold(0.0, f32::max);
    let slowest = tried.iter().rfind(|(_, score)| *score >= SLOWER * most);
    f64::from(slowest.map_or(SHORTEST, |(gap, _)| *gap))
}

/// The beats of all parts, first about `gap` apart, then as far as that showed
/// they are. Returns their score, their frames and that distance.
fn follow(parts: &[Part], values: &[Vec<f32>], gap: f64) -> (f32, Vec<Vec<usize>>, f64) {
    let all = |gap: f64| -> (Vec<f32>, Vec<Vec<usize>>) {
        let found = values.iter().map(|values| steady_beats(values, gap as f32));
        found.unzip()
    };
    let (_, found) = all(gap);
    let exact = parts.iter().zip(&found).map(|((_, beat, _), frames)| {
        let exact = frames.iter().map(|&at| centre(beat, at));
        exact.collect::<Vec<_>>()
    });
    let gap = usual_gap(&exact.collect::<Vec<_>>()).unwrap_or(gap);
    let (scores, found) = all(gap);
    (scores.iter().sum(), found, gap)
}

/// The best row of beats through `beat` that stay about `gap` frames apart.
fn steady_beats(beat: &[f32], gap: f32) -> (f32, Vec<usize>) {
    /// No beat before this one.
    const FIRST: u8 = u8::MAX;
    let shortest = (gap * (1.0 - REACH)).floor().max(1.0) as usize;
    let longest = (gap * (1.0 + REACH)).ceil() as usize;
    let tempos = longest - shortest + 1;
    // What it costs to go from one distance to another.
    let cost = |ratio: f32, ease: f32| 0.5 * (ratio.ln() / ease).powi(2);
    let costs: Vec<Vec<f32>> = (shortest..=longest)
        .map(|to| {
            let leave = cost(to as f32 / gap, PULL);
            (shortest..=longest)
                .map(|from| leave + cost(to as f32 / from as f32, LOOSE))
                .collect()
        })
        .collect();
    // For a beat at each frame, by its distance from the one before.
    let mut scores = vec![0f32; beat.len() * tempos];
    let mut before = vec![FIRST; beat.len() * tempos];
    let mut best = (0.0, None);
    for at in 0..beat.len() {
        let here = beat[at].clamp(AGAINST, FOR);
        let (known, rest) = scores.split_at_mut(at * tempos);
        for tempo in 0..tempos {
            let (mut score, mut from) = (0.0, FIRST);
            if let Some(last) = at.checked_sub(tempo + shortest) {
                let last = &known[last * tempos..][..tempos];
                for (old, (other, cost)) in last.iter().zip(&costs[tempo]).enumerate() {
                    if other - cost > score {
                        (score, from) = (other - cost, old as u8);
                    }
                }
            }
            rest[tempo] = score + here;
            before[at * tempos + tempo] = from;
            if score + here > best.0 {
                best = (score + here, Some((at, tempo)));
            }
        }
    }
    let mut beats = Vec::new();
    let mut next = best.1;
    while let Some((at, tempo)) = next {
        beats.push(at);
        next = match before[at * tempos + tempo] {
            FIRST => None,
            old => Some((at - tempo - shortest, usize::from(old))),
        };
    }
    beats.reverse();
    (best.0, beats)
}

/// A row of beats in one part of the song.
struct Run {
    secs: Vec<f64>,
    /// How likely each is the first of a bar.
    downs: Vec<f32>,
}

fn runs(parts: &[Part], found: &[Vec<usize>], gap: f64) -> Vec<Run> {
    let runs = parts
        .iter()
        .zip(found)
        .map(|((start, beat, down), frames)| {
            let beats = even(beat, frames, gap);
            let last = down.len().saturating_sub(1);
            let down = |at: &f64| around(down, (at.round() as usize).min(last));
            Run {
                downs: beats.iter().map(down).collect(),
                secs: beats.iter().map(|at| (*start as f64 + at) / FPS).collect(),
            }
        });
    runs.filter(|run| !run.secs.is_empty()).collect()
}

/// The beats that are heard, and evenly between them and up to the end those that
/// are not: the count goes on at the same pace where the music has no beat.
fn even(beat: &[f32], frames: &[usize], gap: f64) -> Vec<f64> {
    let heard = frames.iter().filter(|&&at| around(beat, at) >= HEARD);
    let mut beats: Vec<f64> = Vec::with_capacity(frames.len());
    for at in heard.map(|&at| centre(beat, at)) {
        if let Some(&last) = beats.last() {
            let steps = ((at - last) / gap).round().max(1.0);
            let between = (1..steps as usize).map(|i| last + (at - last) * i as f64 / steps);
            beats.extend(between);
        }
        beats.push(at);
    }
    while let Some(next) = beats.last().map(|last| last + gap)
        && next < beat.len() as f64
    {
        beats.push(next);
    }
    // A beat played early or late does not make the count stumble.
    let mut smooth = beats.clone();
    for (value, near) in smooth.iter_mut().skip(1).zip(beats.windows(3)) {
        *value = (near[0] + 2.0 * near[1] + near[2]) / 4.0;
    }
    smooth
}

/// The one of `bars` that fits best, and the place of each beat in it.
fn best_bar(runs: &[Run], bars: &[usize]) -> (usize, Vec<Vec<usize>>) {
    let mut best: Option<(f32, usize, Vec<Vec<usize>>)> = None;
    for &bar in bars {
        let (scores, places): (Vec<f32>, Vec<_>) =
            runs.iter().map(|run| places(&run.downs, bar)).unzip();
        let handicap = if bar == BARS[0] { 0.0 } else { UNUSUAL };
        let score = scores.iter().sum::<f32>() - handicap;
        if best.as_ref().is_none_or(|(most, ..)| score > *most) {
            best = Some((score, bar, places));
        }
    }
    best.map_or((BARS[0], Vec::new()), |(_, bar, places)| (bar, places))
}

fn near(length: usize, at: usize) -> std::ops::Range<usize> {
    at.saturating_sub(2)..(at + 3).min(length)
}

/// The strongest value next to frame `at`.
fn around(values: &[f32], at: usize) -> f32 {
    let near = &values[near(values.len(), at)];
    near.iter().copied().fold(f32::MIN, f32::max)
}

/// Where between the frames next to `at` the beat is.
fn centre(beat: &[f32], at: usize) -> f64 {
    let (mut sum, mut weights) = (0.0, 0.0);
    for i in near(beat.len(), at) {
        let weight = f64::from(beat[i].max(0.0));
        sum += weight * i as f64;
        weights += weight;
    }
    if weights > 0.0 {
        sum / weights
    } else {
        at as f64
    }
}

/// The place of each beat in bars of `bar` beats, and how well that fits.
fn places(downs: &[f32], bar: usize) -> (f32, Vec<usize>) {
    let mut scores = vec![0f32; bar];
    let mut cuts = Vec::with_capacity(downs.len());
    for (i, down) in downs.iter().enumerate() {
        let down = down.clamp(DOWN_AGAINST, FOR);
        if i == 0 {
            scores[0] = down;
            cuts.push(bar - 1);
            continue;
        }
        // A new bar begins after a whole one, or cuts one short.
        let (mut last, mut score) = (bar - 1, scores[bar - 1]);
        for (place, old) in scores.iter().enumerate() {
            if old - CUT > score {
                (last, score) = (place, old - CUT);
            }
        }
        scores.rotate_right(1);
        scores[0] = score + down;
        cuts.push(last);
    }
    let end = (0..bar).max_by(|a, b| scores[*a].total_cmp(&scores[*b]));
    let mut place = end.unwrap_or(0);
    let score = scores[place];
    let mut places = vec![0; downs.len()];
    for i in (0..downs.len()).rev() {
        places[i] = place;
        place = place.checked_sub(1).unwrap_or(cuts[i]);
    }
    (score, places)
}

/// The usual distance between beats: the average of those about as long as most are.
fn usual_gap(runs: &[Vec<f64>]) -> Option<f64> {
    let gaps = runs.iter().flat_map(|beats| beats.windows(2));
    let mut gaps: Vec<f64> = gaps.map(|w| w[1] - w[0]).collect();
    gaps.sort_by(f64::total_cmp);
    let middle = *gaps.get(gaps.len() / 2)?;
    gaps.retain(|gap| (gap / middle - 1.0).abs() < 0.1);
    Some(gaps.iter().sum::<f64>() / gaps.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Guesses of a song with a beat every `gap` frames from `first` on, and a bar
    /// every `bar` beats beginning with beat `up`.
    fn song(frames: usize, first: f64, gap: f64, bar: usize, up: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut beat, mut down) = (vec![-8.0; frames], vec![-8.0; frames]);
        for i in 0.. {
            let at = (first + gap * i as f64).round() as usize;
            if at >= frames {
                break;
            }
            beat[at] = 5.0;
            if i % bar == up {
                down[at] = 5.0;
            }
        }
        (beat, down)
    }

    #[test]
    fn tempo_and_bars_are_found() {
        for (gap, bar, up) in [(23.7, 4, 2), (31.3, 3, 1), (22.2, 6, 5), (50.0, 4, 0)] {
            let (beat, down) = song(6000, 100.0, gap, bar, up);
            let beats = count(&[(1000, &beat, &down)]);
            assert_eq!(beats.bar, bar, "{gap}");
            assert!((beats.bpm / (3000.0 / gap) - 1.0).abs() < 0.005);
            for (i, b) in beats.beats.iter().enumerate() {
                let secs = (1100.0 + gap * i as f64) / FPS;
                assert!((b.secs - secs).abs() < 0.021, "{i}: {} {secs}", b.secs);
                assert_eq!(b.place, (i + bar - up) % bar);
            }
        }
    }

    #[test]
    fn the_count_goes_on_through_a_quiet_part() {
        let (mut beat, mut down) = song(5000, 20.0, 25.0, 4, 0);
        beat[2000..2600].fill(-8.0);
        down[2000..2600].fill(-8.0);
        let beats = count(&[(0, &beat, &down)]);
        for (i, b) in beats.beats.iter().enumerate() {
            assert!((b.secs - (0.4 + i as f64 * 0.5)).abs() < 0.021);
            assert_eq!(b.place, i % 4);
        }
        assert_eq!(beats.beats.len(), 200);
    }

    #[test]
    fn quick_threes_are_counted_as_a_foot_taps() {
        // Twelve quick beats in a bar, the seventh nearly as strong as the first.
        let (mut beat, down) = song(6000, 30.0, 14.6, 6, 0);
        // Later only every third is played, then none.
        let third = |at: usize| ((at as f64 - 30.0) / 43.8).fract();
        for (at, value) in beat.iter_mut().enumerate().skip(3000) {
            let between = (0.1..0.9).contains(&third(at));
            if at >= 5000 || between {
                *value = -8.0;
            }
        }
        let beats = count(&[(0, &beat, &down)]);
        assert_eq!(beats.bar, 4);
        assert!((beats.bpm - 3000.0 / 43.8).abs() < 0.5, "{}", beats.bpm);
        // One pace all the way to the end.
        assert_eq!(beats.beats.len(), 137);
        for (i, b) in beats.beats.iter().enumerate() {
            let secs = (30.0 + 43.8 * i as f64) / FPS;
            assert!((b.secs - secs).abs() < 0.08, "{i}: {} {secs}", b.secs);
            assert_eq!(b.place, (i + beats.beats[0].place) % 4);
        }
    }

    #[test]
    fn parts_share_the_tempo_of_the_song() {
        let (beat, down) = song(4000, 0.0, 25.0, 4, 0);
        // Twice as fast for a while.
        let (fast, fast_down) = song(1000, 0.0, 12.5, 8, 0);
        let beats = count(&[(0, &beat, &down), (5000, &fast, &fast_down)]);
        assert_eq!(beats.bar, 4);
        assert!((beats.bpm - 120.0).abs() < 0.5);
        let gaps = beats.beats.windows(2).map(|w| w[1].secs - w[0].secs);
        assert!(gaps.filter(|gap| (gap - 0.5).abs() > 0.03).count() <= 1);
    }

    #[test]
    fn a_bar_cut_short_starts_a_new_one() {
        let (beat, _) = song(4000, 0.0, 25.0, 4, 0);
        let mut down = vec![-8.0; 4000];
        for i in (0..80).step_by(4).chain((82..160).step_by(4)) {
            down[i * 25] = 5.0;
        }
        let places: Vec<usize> = count(&[(0, &beat, &down)])
            .beats
            .iter()
            .map(|b| b.place)
            .collect();
        // Either of the two bars around the cut may be the short one.
        assert_eq!((places[76], &places[82..88]), (0, &[0, 1, 2, 3, 0, 1][..]));
        assert_eq!(places.iter().filter(|p| **p == 0).count(), 41);
    }

    #[test]
    fn too_little_to_tell_is_not_counted() {
        let (beat, down) = song(200, 10.0, 28.0, 4, 0);
        assert_eq!(count(&[(0, &beat, &down)]).bar, 0);
        let faint = vec![0.5; 900];
        assert_eq!(count(&[(0, &faint, &faint)]).bar, 0);
        assert_eq!(count(&[]).bar, 0);
        assert_eq!(count(&[(0, &[-8.0; 900], &[-8.0; 900])]).bar, 0);
    }
}
