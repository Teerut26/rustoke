//! Standard MIDI files: what is played, and when.

use super::take;

/// Microseconds a beat until the file says otherwise: 120 beats a minute.
const DEFAULT_TEMPO: u32 = 500_000;

/// The music of a MIDI file.
pub(super) struct Smf {
    /// Ticks a beat.
    pub division: u16,
    /// What the channels are told, in order.
    pub events: Vec<Event>,
    /// Where the tempo changes, in order; the first is at tick 0.
    tempos: Vec<Tempo>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Event {
    pub secs: f64,
    /// Counted from 0.
    pub channel: u8,
    /// The kind of message, as in the high half of its first byte.
    pub command: u8,
    pub data: [u8; 2],
}

impl Event {
    pub fn is_note_on(&self) -> bool {
        self.command == 0x90 && self.data[1] > 0
    }

    pub fn is_note_off(&self) -> bool {
        self.command == 0x80 || self.command == 0x90 && self.data[1] == 0
    }
}

struct Tempo {
    tick: f64,
    secs: f64,
    secs_per_tick: f64,
}

/// Messages with their ticks, before the tempo is known.
#[derive(Default)]
struct Tracks {
    messages: Vec<(u64, u8, [u8; 2])>,
    tempos: Vec<(u64, u32)>,
}

impl Smf {
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let broken = || "ไฟล์ MIDI เสียหรือไม่สมบูรณ์".to_string();
        let mut chunks = Chunks(data);
        let (_, header) = chunks
            .next()
            .filter(|(id, _)| *id == b"MThd")
            .ok_or_else(broken)?;
        let division = match header.get(4..6) {
            Some(&[high, low]) => u16::from_be_bytes([high, low]),
            _ => return Err(broken()),
        };
        // The high bit marks time in film frames, which has no beats to sing to.
        if division == 0 || division >= 0x8000 {
            return Err("ไฟล์ MIDI นี้ใช้ระบบเวลาที่ไม่รองรับ".to_string());
        }
        let mut tracks = Tracks::default();
        for (id, track) in chunks {
            if id == b"MTrk" {
                // What came before the damage can still be played.
                let _ = tracks.read(track);
            }
        }
        // Sorting is stable, so messages of one tick stay in the order of the file.
        tracks.messages.sort_by_key(|(tick, ..)| *tick);
        tracks.tempos.sort_by_key(|(tick, _)| *tick);
        let mut smf = Self {
            division,
            events: Vec::new(),
            tempos: tempo_map(division, &tracks.tempos),
        };
        smf.events = (tracks.messages.iter())
            .map(|&(tick, status, data)| Event {
                secs: smf.secs(tick as f64),
                channel: status & 0x0F,
                command: status & 0xF0,
                data,
            })
            .collect();
        if !smf.events.iter().any(Event::is_note_on) {
            return Err("ไฟล์ MIDI นี้ไม่มีโน้ตเพลง".to_string());
        }
        Ok(smf)
    }

    /// When a tick is, in seconds from the start.
    pub fn secs(&self, tick: f64) -> f64 {
        let index = self.tempos.partition_point(|tempo| tempo.tick <= tick);
        let tempo = &self.tempos[index.saturating_sub(1)];
        tempo.secs + (tick - tempo.tick) * tempo.secs_per_tick
    }

    /// When the last note is over. Whatever else comes later makes no sound.
    pub fn end_secs(&self) -> f64 {
        let mut sounding = [[false; 128]; 16];
        let mut end = 0.0;
        for event in &self.events {
            let key =
                &mut sounding[usize::from(event.channel & 15)][usize::from(event.data[0] & 127)];
            if event.is_note_on() {
                *key = true;
                end = event.secs;
            } else if event.is_note_off() && std::mem::take(key) {
                end = event.secs;
            }
        }
        end
    }
}

fn tempo_map(division: u16, changes: &[(u64, u32)]) -> Vec<Tempo> {
    let per_tick = |tempo: u32| f64::from(tempo) / 1e6 / f64::from(division);
    let mut now = Tempo {
        tick: 0.0,
        secs: 0.0,
        secs_per_tick: per_tick(DEFAULT_TEMPO),
    };
    let mut map = Vec::with_capacity(changes.len() + 1);
    for &(tick, tempo) in changes {
        let next = Tempo {
            tick: tick as f64,
            secs: now.secs + (tick as f64 - now.tick) * now.secs_per_tick,
            secs_per_tick: per_tick(tempo),
        };
        map.push(std::mem::replace(&mut now, next));
    }
    map.push(now);
    map
}

/// The chunks of a file. One that claims to be longer than the file ends with it.
struct Chunks<'a>(&'a [u8]);

impl<'a> Iterator for Chunks<'a> {
    type Item = (&'a [u8], &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let (id, rest) = self.0.split_at_checked(4)?;
        let (len, rest) = rest.split_first_chunk::<4>()?;
        let len = usize::try_from(u32::from_be_bytes(*len)).unwrap_or(usize::MAX);
        let (chunk, rest) = rest.split_at(len.min(rest.len()));
        self.0 = rest;
        Some((id, chunk))
    }
}

impl Tracks {
    /// Add a track. `None` when it breaks off or makes no sense from some point on.
    fn read(&mut self, mut track: &[u8]) -> Option<()> {
        let rest = &mut track;
        let mut tick = 0;
        let mut running = 0;
        while !rest.is_empty() {
            tick += u64::from(length(rest)?);
            let first = byte(rest)?;
            match first {
                0xFF => {
                    let kind = byte(rest)?;
                    let len = length(rest)?;
                    let data = take(rest, len as usize)?;
                    match (kind, data) {
                        (0x2F, _) => return Some(()),
                        (0x51, &[a, b, c]) if data != [0; 3] => {
                            self.tempos.push((tick, u32::from_be_bytes([0, a, b, c])));
                        }
                        _ => {}
                    }
                }
                0xF0 | 0xF7 => {
                    let len = length(rest)?;
                    take(rest, len as usize)?;
                }
                0xF1..=0xFE => return None,
                _ => {
                    // The status is left out when it is the same as before.
                    let one = if first >= 0x80 {
                        running = first;
                        byte(rest)?
                    } else {
                        first
                    };
                    // Program change and channel pressure have a single value.
                    let two = match running & 0xF0 {
                        0 => return None,
                        0xC0 | 0xD0 => 0,
                        _ => byte(rest)?,
                    };
                    if one >= 0x80 || two >= 0x80 {
                        return None;
                    }
                    self.messages.push((tick, running, [one, two]));
                }
            }
        }
        Some(())
    }
}

fn byte(rest: &mut &[u8]) -> Option<u8> {
    take(rest, 1).map(|bytes| bytes[0])
}

/// A number of up to four bytes, seven bits in each.
fn length(rest: &mut &[u8]) -> Option<u32> {
    let mut value = 0;
    for _ in 0..4 {
        let next = byte(rest)?;
        value = value << 7 | u32::from(next & 0x7F);
        if next < 0x80 {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::testing::smf;
    use super::*;

    fn times(smf: &Smf) -> Vec<f64> {
        smf.events.iter().map(|event| event.secs).collect()
    }

    #[test]
    fn ticks_follow_the_tempo() {
        // A beat at 120, one at 60 beats a minute, set by another track.
        let tempo = [0x60, 0xFF, 0x51, 3, 0x0F, 0x42, 0x40];
        let notes = [0, 0x98, 60, 100, 0x60, 60, 0, 0x60, 62, 100, 0x30, 62, 0];
        let smf = Smf::parse(&smf(96, &[&tempo, &notes])).unwrap();
        assert_eq!(times(&smf), [0.0, 0.5, 1.5, 2.0]);
        assert_eq!(smf.secs(48.0), 0.25);
        assert_eq!(smf.end_secs(), 2.0);
        assert!(smf.events.iter().all(|event| event.channel == 8));
    }

    #[test]
    fn what_makes_no_sound_does_not_make_the_song_longer() {
        let notes = [
            0, 0x90, 60, 100, 0x60, 0x80, 60, 0, 0xFF, 0x7F, 0x80, 61, 0, 0, 0xB0, 7, 100, 0xFF,
            0x7F, 0xFF, 0x2F, 0,
        ];
        let smf = Smf::parse(&smf(96, &[&notes])).unwrap();
        assert_eq!(smf.events.len(), 4);
        assert_eq!(smf.end_secs(), 0.5);
    }

    #[test]
    fn a_track_that_claims_too_much_is_played_to_its_end() {
        let mut file = smf(96, &[&[0, 0x90, 60, 100, 0x60, 0x80, 60, 0]]);
        file[18..22].copy_from_slice(&[0xFF; 4]);
        assert_eq!(Smf::parse(&file).unwrap().events.len(), 2);
    }

    #[test]
    fn refuses_what_it_cannot_time_or_play() {
        let note: &[u8] = &[0, 0x90, 60, 100];
        assert!(Smf::parse(&smf(0, &[note])).is_err());
        assert!(Smf::parse(&smf(0xE728, &[note])).is_err());
        assert!(Smf::parse(&smf(96, &[])).is_err());
        assert!(Smf::parse(b"RIFF").is_err());
    }
}
