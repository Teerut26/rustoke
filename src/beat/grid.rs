//! Turns the model's frame-by-frame guesses into a steady count: beats that keep
//! a tempo through quiet parts, and bars that keep their length.

use super::{Beat, Beats, FPS};

/// Distance between beats that is looked for, in frames: 50 to 214 a minute.
const SHORTEST: usize = 14;
const LONGEST: usize = 60;
/// How easily the tempo changes from one beat to the next.
const LOOSE: f32 = 0.04;
const MOST: f32 = 0.15;
/// Limits of what one frame can say for or against a beat.
const AGAINST: f32 = -1.0;
const FOR: f32 = 4.0;
/// The same for the first beat of a bar.
const DOWN_AGAINST: f32 = -3.0;
/// Cost of a bar cut short.
const CUT: f32 = 8.0;
/// Bars that are looked for, the usual one first.
const BARS: [usize; 3] = [4, 3, 6];
/// Fewer beats than this in a part of the song are not a count.
const FEWEST: usize = 8;
/// Least average score of a beat. Below it the tempo is a guess, often a wrong one:
/// an intro too short or too free to tell.
const SURE: f32 = 1.5;
/// How much better another bar than the usual one has to fit.
const UNUSUAL: f32 = 8.0;

/// Beats of the known parts of a song: the first frame of each, and how likely
/// its frames are a beat and the first of a bar.
pub fn count(parts: &[(usize, &[f32], &[f32])]) -> Beats {
    let mut runs = Vec::new();
    for (start, beat, down) in parts {
        let (score, frames) = steady_beats(beat);
        if frames.len() >= FEWEST && score >= SURE * frames.len() as f32 {
            let downs: Vec<f32> = frames.iter().map(|&at| around(down, at)).collect();
            let secs: Vec<f64> = frames
                .iter()
                .map(|&at| (*start as f64 + centre(beat, at)) / FPS)
                .collect();
            runs.push((secs, downs));
        }
    }
    let mut best: Option<(f32, usize, Vec<Vec<usize>>)> = None;
    for bar in BARS {
        let (scores, places): (Vec<f32>, Vec<_>) =
            runs.iter().map(|(_, downs)| places(downs, bar)).unzip();
        let handicap = if bar == BARS[0] { 0.0 } else { UNUSUAL };
        let score = scores.iter().sum::<f32>() - handicap;
        if best.as_ref().is_none_or(|(most, ..)| score > *most) {
            best = Some((score, bar, places));
        }
    }
    let Some((_, bar, places)) = best.filter(|_| !runs.is_empty()) else {
        return Beats::default();
    };
    let bpm = usual_tempo(runs.iter().map(|(secs, _)| secs.as_slice()));
    let beats = runs
        .iter()
        .zip(places)
        .flat_map(|((secs, _), places)| {
            let beats = secs.iter().zip(places);
            beats.map(|(&secs, place)| Beat { secs, place })
        })
        .collect();
    Beats { beats, bar, bpm }
}

/// The best row of beats through `beat` whose distance changes only little by
/// little.
fn steady_beats(beat: &[f32]) -> (f32, Vec<usize>) {
    const TEMPOS: usize = LONGEST - SHORTEST + 1;
    /// No beat before this one.
    const FIRST: u8 = u8::MAX;
    // What it costs to go from one distance to another.
    let changes: Vec<Vec<(usize, f32)>> = (0..TEMPOS)
        .map(|to| {
            let ratio = |from: usize| ((to + SHORTEST) as f32 / (from + SHORTEST) as f32).ln();
            (0..TEMPOS)
                .filter(|&from| ratio(from).abs() < MOST)
                .map(|from| (from, 0.5 * (ratio(from) / LOOSE).powi(2)))
                .collect()
        })
        .collect();
    // For a beat at each frame, by its distance from the one before.
    let mut scores = vec![[0f32; TEMPOS]; beat.len()];
    let mut before = vec![[FIRST; TEMPOS]; beat.len()];
    let mut best = (0.0, None);
    for at in 0..beat.len() {
        let here = beat[at].clamp(AGAINST, FOR);
        for tempo in 0..TEMPOS {
            let (mut score, mut from) = (0.0, FIRST);
            if let Some(last) = at.checked_sub(tempo + SHORTEST) {
                for &(old, cost) in &changes[tempo] {
                    let other = scores[last][old] - cost;
                    if other > score {
                        (score, from) = (other, old as u8);
                    }
                }
            }
            scores[at][tempo] = score + here;
            before[at][tempo] = from;
            if score + here > best.0 {
                best = (score + here, Some((at, tempo)));
            }
        }
    }
    let mut beats = Vec::new();
    let mut next = best.1;
    while let Some((at, tempo)) = next {
        beats.push(at);
        next = match before[at][tempo] {
            FIRST => None,
            old => Some((at - tempo - SHORTEST, usize::from(old))),
        };
    }
    beats.reverse();
    (best.0, beats)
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

/// Beats a minute, from the distances that are about as long as most are.
fn usual_tempo<'a>(runs: impl Iterator<Item = &'a [f64]>) -> f64 {
    let mut gaps: Vec<f64> = runs
        .flat_map(|secs| secs.windows(2).map(|w| w[1] - w[0]))
        .collect();
    gaps.sort_by(f64::total_cmp);
    let middle = gaps[gaps.len() / 2];
    gaps.retain(|gap| (gap / middle - 1.0).abs() < 0.1);
    60.0 * gaps.len() as f64 / gaps.iter().sum::<f64>()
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
        for (gap, bar, up) in [(23.7, 4, 2), (31.3, 3, 1), (18.2, 6, 5), (50.0, 4, 0)] {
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
