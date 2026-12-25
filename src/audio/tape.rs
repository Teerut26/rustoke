//! The last seconds of a sound, passed from an audio callback to another thread
//! without locks.

use std::sync::atomic::{AtomicU64, Ordering, fence};

/// Position of a sample at which no song was playing.
pub const NOWHERE: f32 = f32::NAN;

/// Samples kept: more than five seconds at 48 kHz. A power of two.
const CAPACITY: usize = 1 << 18;

/// Written by one audio callback, read by anyone.
pub struct Tape {
    /// Position bits (high half) and sound bits (low half) of each sample, in
    /// one word so that a reader never sees half of one.
    slots: Box<[AtomicU64]>,
    /// Raised before the slots are written, so that a reader can tell that what
    /// it copied may have been replaced meanwhile.
    claimed: AtomicU64,
    /// Samples written since the start; raised after the slots are written.
    written: AtomicU64,
}

/// How far one reader has got.
#[derive(Clone, Copy, Debug, Default)]
pub struct TapeReader {
    pub next: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TapeSample {
    pub sound: f32,
    /// Where in the song it was, in seconds, or `NOWHERE`.
    pub position: f32,
}

impl TapeSample {
    fn to_bits(self) -> u64 {
        u64::from(self.position.to_bits()) << 32 | u64::from(self.sound.to_bits())
    }

    fn from_bits(bits: u64) -> Self {
        Self {
            sound: f32::from_bits(bits as u32),
            position: f32::from_bits((bits >> 32) as u32),
        }
    }
}

impl Default for Tape {
    fn default() -> Self {
        Self::with_capacity(CAPACITY)
    }
}

impl Tape {
    fn with_capacity(capacity: usize) -> Self {
        assert!(capacity.is_power_of_two());
        Self {
            slots: (0..capacity).map(|_| AtomicU64::new(0)).collect(),
            claimed: AtomicU64::new(0),
            written: AtomicU64::new(0),
        }
    }

    fn slot(&self, index: u64) -> &AtomicU64 {
        &self.slots[index as usize & (self.slots.len() - 1)]
    }

    /// Add samples at the end. Only ever called by one thread at a time; neither
    /// waits nor allocates.
    pub(super) fn write(&self, samples: impl ExactSizeIterator<Item = TapeSample>) {
        let start = self.written.load(Ordering::Relaxed);
        let end = start + samples.len() as u64;
        self.claimed.store(end, Ordering::Relaxed);
        // Whoever sees one of the new samples also sees the claim.
        fence(Ordering::Release);
        for (index, sample) in (start..end).zip(samples) {
            self.slot(index).store(sample.to_bits(), Ordering::Relaxed);
        }
        self.written.store(end, Ordering::Release);
    }

    /// A reader that gets what is written from now on.
    pub fn reader(&self) -> TapeReader {
        TapeReader {
            next: self.written.load(Ordering::Acquire),
        }
    }

    /// Append everything new to `out`. Returns false when the reader was too
    /// slow and some samples were lost: it then goes on from the newest, and
    /// nothing is appended.
    pub fn read(&self, reader: &mut TapeReader, out: &mut Vec<TapeSample>) -> bool {
        let start = reader.next;
        let end = self.written.load(Ordering::Acquire);
        let kept = |end: u64| end.wrapping_sub(start) <= self.slots.len() as u64;
        let before = out.len();
        if kept(end) {
            out.extend(
                (start..end).map(|i| TapeSample::from_bits(self.slot(i).load(Ordering::Relaxed))),
            );
            // The writer may have come round while the samples were copied.
            fence(Ordering::Acquire);
            if kept(self.claimed.load(Ordering::Relaxed)) {
                reader.next = end;
                return true;
            }
            out.truncate(before);
        }
        *reader = self.reader();
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(tape: &Tape, numbers: std::ops::Range<u32>) {
        let samples: Vec<_> = numbers.map(sample).collect();
        tape.write(samples.into_iter());
    }

    fn sample(number: u32) -> TapeSample {
        TapeSample {
            sound: number as f32,
            position: number as f32 * 0.5,
        }
    }

    fn read(tape: &Tape, reader: &mut TapeReader) -> Option<Vec<TapeSample>> {
        let mut out = Vec::new();
        let whole = tape.read(reader, &mut out);
        assert!(whole || out.is_empty());
        whole.then_some(out)
    }

    fn samples(numbers: std::ops::Range<u32>) -> Option<Vec<TapeSample>> {
        Some(numbers.map(sample).collect())
    }

    #[test]
    fn a_reader_gets_what_is_written_after_it_once() {
        let tape = Tape::with_capacity(8);
        write(&tape, 0..3);
        let mut reader = tape.reader();
        assert_eq!(read(&tape, &mut reader), samples(0..0));
        write(&tape, 3..6);
        let mut out = vec![sample(99)];
        assert!(tape.read(&mut reader, &mut out));
        assert_eq!(out, [sample(99), sample(3), sample(4), sample(5)]);
        assert_eq!(read(&tape, &mut reader), samples(0..0));
    }

    #[test]
    fn nowhere_survives_the_tape() {
        let tape = Tape::with_capacity(8);
        let mut reader = tape.reader();
        tape.write(std::iter::once(TapeSample {
            sound: -0.5,
            position: NOWHERE,
        }));
        let out = read(&tape, &mut reader).unwrap();
        assert!(out[0].sound == -0.5 && out[0].position.is_nan());
    }

    #[test]
    fn the_tape_goes_round() {
        let tape = Tape::with_capacity(8);
        let mut reader = tape.reader();
        for start in (0..50).step_by(5) {
            write(&tape, start..start + 5);
            assert_eq!(read(&tape, &mut reader), samples(start..start + 5));
        }
        write(&tape, 50..58);
        assert_eq!(read(&tape, &mut reader), samples(50..58));
    }

    #[test]
    fn a_slow_reader_goes_on_from_the_newest() {
        let tape = Tape::with_capacity(8);
        let mut reader = tape.reader();
        write(&tape, 0..5);
        write(&tape, 5..9);
        let mut out = vec![sample(99)];
        assert!(!tape.read(&mut reader, &mut out));
        assert_eq!(out, [sample(99)]);
        write(&tape, 9..11);
        assert_eq!(read(&tape, &mut reader), samples(9..11));
    }

    #[test]
    fn readers_do_not_disturb_each_other() {
        let tape = Tape::with_capacity(8);
        let (mut quick, mut slow) = (tape.reader(), tape.reader());
        write(&tape, 0..4);
        assert_eq!(read(&tape, &mut quick), samples(0..4));
        write(&tape, 4..7);
        assert_eq!(read(&tape, &mut quick), samples(4..7));
        assert_eq!(read(&tape, &mut slow), samples(0..7));
    }

    #[test]
    fn samples_replaced_while_reading_are_never_returned() {
        const LAST: u32 = 200_000;
        let tape = Tape::with_capacity(64);
        let mut reader = tape.reader();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                for start in (0..LAST).step_by(20) {
                    tape.write(
                        (start..start + 20)
                            .map(sample)
                            .collect::<Vec<_>>()
                            .into_iter(),
                    );
                }
            });
            while reader.next < u64::from(LAST) {
                let start = reader.next as u32;
                if let Some(out) = read(&tape, &mut reader) {
                    assert_eq!(Some(out), samples(start..reader.next as u32));
                }
            }
        });
    }
}
