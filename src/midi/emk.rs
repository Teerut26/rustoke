//! EMK: the three files of an NCN song and some info, packed into one and scrambled.

use std::io::Read;
use std::ops::Range;

use flate2::read::ZlibDecoder;

use super::lyrics::decode_cp874;
use super::{DRUM_CHANNEL, MAX_BYTES, MELODY_CHANNEL, take};

pub(super) const KEY: [u8; 8] = [0xAF, 0xF2, 0x4C, 0x9C, 0xE9, 0xEA, 0x99, 0x43];
/// Where the header says from where to where the directory reaches.
const DIRECTORY_AT: usize = 0x22;
const BROKEN: &str = "ไฟล์ EMK เสียหรือไม่สมบูรณ์";

/// An EMK file, unscrambled.
pub(super) struct Pack {
    data: Vec<u8>,
    sections: Vec<(String, Range<usize>)>,
}

/// A value of the directory.
enum Value<'a> {
    Number(u64),
    Text(&'a [u8]),
}

impl Pack {
    pub fn open(file: &[u8]) -> Result<Self, String> {
        let data: Vec<u8> = file
            .iter()
            .zip(KEY.iter().cycle())
            .map(|(b, k)| b ^ k)
            .collect();
        if !data.starts_with(b".SFDS") {
            return Err("ไฟล์นี้ไม่ใช่เพลง EMK".to_string());
        }
        let sections = directory(&data).ok_or(BROKEN)?;
        Ok(Self { data, sections })
    }

    pub fn has(&self, name: &str) -> bool {
        self.sections.iter().any(|(section, _)| section == name)
    }

    /// Unpack a section.
    pub fn section(&self, name: &str) -> Result<Vec<u8>, String> {
        let (_, range) = (self.sections.iter())
            .find(|(section, _)| section == name)
            .ok_or_else(|| format!("ไฟล์ EMK ไม่มีส่วน {name}"))?;
        let packed = self.data.get(range.clone()).ok_or(BROKEN)?;
        let mut bytes = Vec::new();
        ZlibDecoder::new(packed)
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| BROKEN)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("ข้อมูลในไฟล์ EMK ใหญ่เกินไป".to_string());
        }
        Ok(bytes)
    }

    /// What the file says about the song. Empty when it is missing, as a song does without.
    pub fn info(&self) -> Info {
        let bytes = self.section("SONG_INFO").unwrap_or_default();
        let text = decode_cp874(&bytes);
        let pairs = text.lines().filter_map(|line| line.split_once('='));
        Info(
            pairs
                .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
                .collect(),
        )
    }
}

/// The `KEY=value` lines of an EMK.
#[derive(Default)]
pub(super) struct Info(Vec<(String, String)>);

impl Info {
    /// Blank when it is not there.
    pub fn get(&self, key: &str) -> &str {
        let found = self.0.iter().find(|(name, _)| name == key);
        found.map_or("", |(_, value)| value)
    }

    /// The channel of the guide melody, counted from 0.
    pub fn melody_channel(&self) -> u8 {
        let named = self.get("VOCAL_CHANNEL").parse::<u8>().ok();
        named
            .and_then(|channel| channel.checked_sub(1))
            .filter(|channel| *channel < 16 && *channel != DRUM_CHANNEL)
            .unwrap_or(MELODY_CHANNEL)
    }
}

/// The name and place of every section. `None` when it does not add up.
fn directory(data: &[u8]) -> Option<Vec<(String, Range<usize>)>> {
    let place = |at: usize| {
        let bytes = data.get(at..)?.get(..8)?;
        usize::try_from(u64::from_le_bytes(bytes.try_into().ok()?)).ok()
    };
    let mut rest = data.get(place(DIRECTORY_AT)?..place(DIRECTORY_AT + 8)?)?;
    let mut sections = Vec::new();
    while !rest.is_empty() {
        if take(&mut rest, 4)? != b"SFDS" {
            return None;
        }
        let Value::Text(name) = value(&mut rest)? else {
            return None;
        };
        // The unpacked size and something unknown.
        value(&mut rest)?;
        value(&mut rest)?;
        let (Value::Number(start), Value::Number(end)) = (value(&mut rest)?, value(&mut rest)?)
        else {
            return None;
        };
        value(&mut rest)?;
        value(&mut rest)?;
        take(&mut rest, 16)?;
        value(&mut rest)?;
        value(&mut rest)?;
        let range = usize::try_from(start).ok()?..usize::try_from(end).ok()?;
        sections.push((String::from_utf8_lossy(name).into_owned(), range));
    }
    Some(sections)
}

/// Read a value, which starts with its type.
fn value<'a>(rest: &mut &'a [u8]) -> Option<Value<'a>> {
    let size = match take(rest, 1)?[0] {
        2 => 1,
        3 => 2,
        4 => 4,
        6 => {
            let len = take(rest, 1)?[0];
            return take(rest, usize::from(len)).map(Value::Text);
        }
        _ => return None,
    };
    let bytes = take(rest, size)?;
    let number = (bytes.iter().rev()).fold(0, |number, byte| number << 8 | u64::from(*byte));
    Some(Value::Number(number))
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Parts, cp874, pack};
    use super::*;

    #[test]
    fn unpacks_every_section() {
        let parts = Parts::sample();
        let pack = Pack::open(&parts.emk()).unwrap();
        assert_eq!(pack.section("MIDI_DATA").unwrap(), parts.mid);
        assert_eq!(pack.section("LYRIC_DATA").unwrap(), parts.lyr);
        assert_eq!(pack.section("CURSOR_DATA").unwrap(), parts.cur);
        assert_eq!(pack.info().get("TITLE"), "INFO TITLE");
        assert!(pack.section("OTHER").is_err());
    }

    #[test]
    fn unpacking_stops_at_the_limit() {
        let huge = vec![0; MAX_BYTES as usize + 1];
        let pack = Pack::open(&pack(&[("MIDI_DATA", &huge)])).unwrap();
        assert!(pack.section("MIDI_DATA").unwrap_err().contains("ใหญ่เกินไป"));
    }

    #[test]
    fn the_melody_is_on_channel_9_unless_said_otherwise() {
        let channel = |info: &str| {
            let file = pack(&[("SONG_INFO", &cp874(info))]);
            Pack::open(&file).unwrap().info().melody_channel()
        };
        assert_eq!(channel("VOCAL_CHANNEL=4\r\n"), 3);
        for info in [
            "",
            "VOCAL_CHANNEL=0",
            "VOCAL_CHANNEL=10",
            "VOCAL_CHANNEL=17",
            "VOCAL_CHANNEL=x",
        ] {
            assert_eq!(channel(info), 8, "{info}");
        }
    }
}
