//! Plays a song into memory with a SoundFont, as loud as recorded songs are.

use std::sync::Arc;

use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};

use super::smf::{Event, Smf};
use super::{DRUM_CHANNEL, Rendered};
use crate::audio::StereoFrame;
use crate::config::MAX_SONG_DURATION_SECS;

/// Frames rendered at a time. The synthesizer only heeds events between such blocks.
const BLOCK: usize = 64;
/// Blocks between looks at whether to give up.
const CANCEL_BLOCKS: usize = 512;
/// The most notes at once; more cut the oldest short.
const POLYPHONY: usize = 256;
/// How long the last notes may ring.
const TAIL_SECS: f64 = 4.0;
const FADE_SECS: f64 = 0.3;
/// Below this nothing is heard any more.
const SILENCE: f32 = 0.001;

/// Loudness aimed at: -16 dBFS.
const TARGET_RMS: f64 = 0.158;
/// A song that is hardly there is not blown up beyond this.
const MAX_GAIN: f64 = 30.0;
const PEAK: f32 = 0.97;
/// Loudness is measured over pieces this long, leaving out those that are quieter than the
/// average by `QUIET`, in power: 20 dB.
const LOUDNESS_SECS: f64 = 0.4;
const QUIET: f64 = 0.01;
/// The limiter works on steps of this many frames, and starts this many ahead of a peak.
const STEP: usize = 32;
const LOOK_AHEAD: usize = 8;
/// How long the limiter takes to let go.
const RELEASE_SECS: f64 = 0.12;

pub(super) fn render(
    music: &Smf,
    melody_channel: u8,
    font: &Arc<SoundFont>,
    rate: u32,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Rendered, String> {
    let end = music.end_secs();
    if end > MAX_SONG_DURATION_SECS {
        return Err("เพลงนี้ยาวเกินไป".to_string());
    }
    let frames = (end + TAIL_SECS).min(MAX_SONG_DURATION_SECS) * f64::from(rate);
    let frames = frames as usize;
    let part = |melody: bool| {
        let plays = move |event: &&Event| (event.channel == melody_channel) == melody;
        let events = music.events.iter().filter(plays);
        play(events, end, frames, font, rate, cancelled)
    };
    let has_melody =
        (music.events.iter()).any(|event| event.channel == melody_channel && event.is_note_on());
    // The two are apart from the start: what the melody adds, its echo included, can then
    // be taken out of the mix again without a trace.
    let (mut mix, mut melody) = std::thread::scope(|scope| {
        let melody = has_melody.then(|| scope.spawn(|| part(true)));
        let mix = scope.spawn(|| part(false));
        // The synthesizer does not check everything a SoundFont says.
        let broken = |_| Err("เล่นเพลงด้วยชุดเสียงนี้ไม่ได้ ลองเปลี่ยนไฟล์ชุดเสียง".to_string());
        let mix = mix.join().unwrap_or_else(broken);
        let melody = melody.map(|melody| melody.join().unwrap_or_else(broken));
        Ok::<_, String>((mix?, melody.transpose()?))
    })?;
    if cancelled() {
        return Err(stopped());
    }
    level(&mut mix, melody.as_deref_mut(), end, rate);
    let heard = |frame: &StereoFrame| frame.iter().any(|v| v.abs() > SILENCE);
    let last = mix.iter().rposition(heard).unwrap_or(0);
    let length = (last + 1).max((end * f64::from(rate)) as usize).min(frames);
    mix.truncate(length);
    if let Some(melody) = &mut melody {
        melody.truncate(length);
    }
    Ok(Rendered { mix, melody })
}

fn stopped() -> String {
    "ยกเลิกแล้ว".to_string()
}

/// Play these events. Notes still held at `end` are let go of.
fn play<'a>(
    events: impl Iterator<Item = &'a Event>,
    end: f64,
    frames: usize,
    font: &Arc<SoundFont>,
    rate: u32,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Vec<StereoFrame>, String> {
    let failed = |e: &dyn std::fmt::Display| format!("เริ่มเล่นชุดเสียงไม่ได้: {e}");
    let mut settings = SynthesizerSettings::new(i32::try_from(rate).map_err(|e| failed(&e))?);
    settings.block_size = BLOCK;
    settings.maximum_polyphony = POLYPHONY;
    let mut synth = Synthesizer::new(font, &settings).map_err(|e| failed(&e))?;

    let mut events = events.peekable();
    let mut sound = Vec::with_capacity(frames);
    let (mut left, mut right) = ([0.0; BLOCK], [0.0; BLOCK]);
    let mut ended = false;
    for block in 0..frames.div_ceil(BLOCK) {
        if block % CANCEL_BLOCKS == 0 && cancelled() {
            return Err(stopped());
        }
        // An event goes to the block that starts nearest to it.
        let until = (block as f64 + 0.5) * BLOCK as f64 / f64::from(rate);
        while let Some(event) = events.next_if(|event| event.secs < until && event.secs <= end) {
            send(&mut synth, event);
        }
        if !ended && end < until {
            ended = true;
            for channel in 0..16 {
                // The pedal would hold them.
                synth.process_midi_message(channel, 0xB0, 0x40, 0);
            }
            synth.note_off_all(false);
        }
        synth.render(&mut left, &mut right);
        let count = BLOCK.min(frames - sound.len());
        // A damaged SoundFont must not get further than this.
        let safe = |v: f32| if v.is_finite() { v } else { 0.0 };
        sound.extend((left.iter().zip(&right).take(count)).map(|(l, r)| [safe(*l), safe(*r)]));
    }
    Ok(sound)
}

fn send(synth: &mut Synthesizer, event: &Event) {
    let [one, two] = event.data.map(i32::from);
    let mut value = two;
    if event.command == 0xB0 && one == 0 {
        // Drum kits are all in bank 128, where the drum channel is already. XG has other
        // channels play drums by asking for bank 126 or 127.
        if event.channel == DRUM_CHANNEL {
            return;
        }
        if two >= 126 {
            value = 128;
        }
    }
    let channel = i32::from(event.channel);
    synth.process_midi_message(channel, i32::from(event.command), one, value);
}

/// Add the melody to the music and bring the two to the loudness of recorded songs. Both get
/// the very same gain, so that their difference is still the music.
fn level(mix: &mut [StereoFrame], melody: Option<&mut [StereoFrame]>, end: f64, rate: u32) {
    // The music alone must stay below the peak as well, for when the melody is taken out.
    let peak = |frame: &StereoFrame| frame[0].abs().max(frame[1].abs());
    let mut peaks: Vec<f32> = (mix.chunks(STEP))
        .map(|step| step.iter().map(peak).fold(0.0, f32::max))
        .collect();
    if let Some(melody) = &melody {
        for (frame, add) in mix.iter_mut().zip(melody.iter()) {
            *frame = [frame[0] + add[0], frame[1] + add[1]];
        }
        for (most, step) in peaks.iter_mut().zip(mix.chunks(STEP)) {
            *most = step.iter().map(peak).fold(*most, f32::max);
        }
    }
    let gain = (TARGET_RMS / loudness(mix, rate).max(1e-9)).min(MAX_GAIN) as f32;
    let curve = limit(&peaks, gain, rate);

    let fade = (FADE_SECS * f64::from(rate)) as usize;
    let fade_from = mix
        .len()
        .saturating_sub(fade)
        .max((end * f64::from(rate)) as usize);
    let fade_len = (mix.len().saturating_sub(fade_from)).max(1) as f32;
    let at = |index: usize| {
        let (step, within) = (index / STEP, (index % STEP) as f32 / STEP as f32);
        let gain = curve[step] + (curve[step + 1] - curve[step]) * within;
        gain * (1.0 - index.saturating_sub(fade_from) as f32 / fade_len)
    };
    let apply = |sound: &mut [StereoFrame]| {
        for (index, frame) in sound.iter_mut().enumerate() {
            let gain = at(index);
            *frame = frame.map(|v| v * gain);
        }
    };
    apply(mix);
    if let Some(melody) = melody {
        apply(melody);
    }
}

/// RMS of what is not silent or nearly so.
fn loudness(sound: &[StereoFrame], rate: u32) -> f64 {
    let piece = ((LOUDNESS_SECS * f64::from(rate)) as usize).max(1);
    let power = |frame: &StereoFrame| f64::from(frame[0] * frame[0] + frame[1] * frame[1]) / 2.0;
    let powers: Vec<f64> = (sound.chunks(piece))
        .map(|piece| piece.iter().map(power).sum::<f64>() / piece.len() as f64)
        .collect();
    let mean_above = |least: f64| {
        let (sum, count) = (powers.iter().filter(|power| **power > least))
            .fold((0.0, 0), |(sum, count), power| (sum + power, count + 1));
        sum / f64::from(count.max(1))
    };
    mean_above(mean_above(1e-10) * QUIET).sqrt()
}

/// The gain at the start of every step and at the end of the last: `gain`, but less around
/// peaks that would go over `PEAK`. In between it is to run straight.
fn limit(peaks: &[f32], gain: f32, rate: u32) -> Vec<f32> {
    let allowed: Vec<f32> = (peaks.iter())
        .map(|peak| gain.min(PEAK / peak.max(1e-9)))
        .collect();
    let least = |steps: &[f32]| steps.iter().copied().fold(gain, f32::min);
    let release = 1.0 - (-(STEP as f64) / (RELEASE_SECS * f64::from(rate))).exp() as f32;
    let mut held = gain;
    // The least of the steps on both sides of a point and of those coming up.
    let floor: Vec<f32> = (0..=allowed.len())
        .map(|at| {
            let until = (at + LOOK_AHEAD).min(allowed.len());
            held = least(&allowed[at.saturating_sub(1)..until]).min(held + (gain - held) * release);
            held
        })
        .collect();
    // All values averaged here had both sides of `at` in view, so the average is safe, too.
    (0..floor.len())
        .map(|at| {
            let recent = &floor[at.saturating_sub(LOOK_AHEAD - 1)..=at];
            recent.iter().sum::<f32>() / recent.len() as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::super::testing::{Parts, smf, soundfont};
    use super::*;

    const RATE: u32 = 22_050;

    fn play_sample(melody_channel: u8) -> Rendered {
        let music = Smf::parse(&Parts::sample().mid).unwrap();
        render(&music, melody_channel, &soundfont(), RATE, &|| false).unwrap()
    }

    fn rms(sound: &[StereoFrame], from: f64, to: f64) -> f64 {
        let at = |secs: f64| (secs * f64::from(RATE)) as usize;
        let part = &sound[at(from)..at(to)];
        let power: f64 = part.iter().map(|f| f64::from(f[0]).powi(2)).sum();
        (power / part.len() as f64).sqrt()
    }

    #[test]
    fn plays_the_melody_apart_and_in_the_mix() {
        let sound = play_sample(8);
        let melody = sound.melody.unwrap();
        assert_eq!(sound.mix.len(), melody.len());
        // It starts after half a second and ends with the song, at 3 s.
        assert!(rms(&melody, 0.0, 0.49) < 1e-6);
        assert!(rms(&melody, 0.51, 0.6) > 0.02);
        let secs = sound.mix.len() as f64 / f64::from(RATE);
        assert!((3.0..7.1).contains(&secs), "{secs}");
        let loud = 20.0 * loudness(&sound.mix, RATE).log10();
        assert!((-17.5..-15.0).contains(&loud), "{loud}");
        assert!(sound.mix.iter().flatten().all(|v| v.abs() <= 0.98));

        // Without the melody only the bass is left, which is as steady as it was played.
        let music: Vec<StereoFrame> = (sound.mix.iter().zip(&melody))
            .map(|(all, melody)| [all[0] - melody[0], all[1] - melody[1]])
            .collect();
        let (alone, with) = (rms(&music, 0.2, 0.45), rms(&music, 1.0, 1.25));
        assert!((alone / with - 1.0).abs() < 0.1, "{alone} {with}");
        assert!(play_sample(5).melody.is_none());
    }

    #[test]
    fn gives_up_when_cancelled() {
        let music = Smf::parse(&Parts::sample().mid).unwrap();
        let asked = AtomicUsize::new(0);
        let cancelled = || asked.fetch_add(1, Ordering::Relaxed) >= 2;
        assert!(render(&music, 8, &soundfont(), RATE, &cancelled).is_err());
        assert!(render(&music, 8, &soundfont(), 100, &|| false).is_err());
    }

    #[test]
    fn refuses_a_song_of_hours() {
        let endless = [0, 0x90, 60, 100, 0xFF, 0xFF, 0x7F, 0x80, 60, 0];
        let music = Smf::parse(&smf(96, &[&endless])).unwrap();
        let error = render(&music, 8, &soundfont(), RATE, &|| false).err();
        assert_eq!(error.as_deref(), Some("เพลงนี้ยาวเกินไป"));
    }

    #[test]
    fn the_limiter_is_smooth_and_holds_the_peak() {
        let mut sound = vec![[0.1, -0.1]; 40_000];
        for (at, value) in [(5_000, 4.0), (5_100, -7.0), (20_000, 2.0), (39_999, 3.0)] {
            sound[at] = [value, 0.5];
        }
        level(&mut sound, None, 10.0, 48_000);
        let most = sound
            .iter()
            .flatten()
            .fold(0.0_f32, |most, v| most.max(v.abs()));
        assert!(most <= PEAK + 1e-5, "{most}");
        let steps = sound
            .windows(2)
            .filter(|pair| pair.iter().all(|f| f[1] < 0.0));
        let jump = steps
            .map(|pair| (pair[0][1] / pair[1][1] - 1.0).abs())
            .fold(0.0, f32::max);
        assert!(jump < 0.05, "{jump}");
    }
}
