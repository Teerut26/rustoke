//! Small songs, SoundFonts and folders made up for tests.

use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use rustysynth::SoundFont;

use super::emk::KEY;
use crate::audio::StereoFrame;
use crate::model::Lyrics;

/// The files of an NCN song.
pub struct Parts {
    pub mid: Vec<u8>,
    pub lyr: Vec<u8>,
    pub cur: Vec<u8>,
}

impl Parts {
    /// Two lines over four seconds: a melody on channel 9 with a bass on channel 1.
    pub fn sample() -> Self {
        let melody = [
            0x60, 0x98, 69, 100, 0x60, 69, 0, 0, 72, 100, 0x81, 0x40, 72, 0, 0, 69, 100, 0x81,
            0x40, 69, 0,
        ];
        let bass = [0, 0x90, 45, 100, 0x86, 0x00, 0x80, 45, 0];
        Self {
            mid: smf(96, &[&bass, &melody]),
            lyr: cp874("รัก\r\nนักร้อง\r\nC\r\n\r\nกา มี\r\nรัก\r\n"),
            // 24 to a beat; six for the first line, four for the second.
            cur: cursor(&[24, 24, 36, 48, 60, 72, 96, 96, 96, 144]),
        }
    }

    pub fn emk(&self) -> Vec<u8> {
        let info = "CODE=X1\r\nTITLE=INFO TITLE\r\nARTIST=INFO ARTIST\r\nVOCAL_CHANNEL=9\r\n";
        pack(&[
            ("SONG_INFO", info.as_bytes()),
            ("MIDI_DATA", &self.mid),
            ("LYRIC_DATA", &self.lyr),
            ("CURSOR_DATA", &self.cur),
        ])
    }
}

pub fn cp874(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| match c {
            '\u{0E00}'..='\u{0E7F}' => (c as u32 - 0x0E00 + 0xA0) as u8,
            _ => u8::try_from(c).unwrap(),
        })
        .collect()
}

pub fn cursor(ticks: &[u16]) -> Vec<u8> {
    ticks.iter().flat_map(|tick| tick.to_le_bytes()).collect()
}

/// A MIDI file of these tracks.
pub fn smf(division: u16, tracks: &[&[u8]]) -> Vec<u8> {
    let mut file = b"MThd\0\0\0\x06\0\x01".to_vec();
    file.extend((tracks.len() as u16).to_be_bytes());
    file.extend(division.to_be_bytes());
    for track in tracks {
        file.extend(b"MTrk");
        file.extend((track.len() as u32).to_be_bytes());
        file.extend(*track);
    }
    file
}

/// An EMK file of these sections.
pub fn pack(sections: &[(&str, &[u8])]) -> Vec<u8> {
    let mut file = vec![0; 0x32];
    file[..5].copy_from_slice(b".SFDS");
    let mut directory = Vec::new();
    for (name, bytes) in sections {
        let start = file.len() as u32;
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(bytes).unwrap();
        file.extend(encoder.finish().unwrap());
        directory.extend(b"SFDS\x06");
        directory.push(name.len() as u8);
        directory.extend(name.as_bytes());
        for value in [bytes.len() as u32, 0, start, file.len() as u32] {
            directory.push(4);
            directory.extend(value.to_le_bytes());
        }
        directory.extend([2, 0, 3, 0, 0]);
        directory.extend([0; 16]);
        directory.extend([2, 0, 2, 0]);
    }
    let start = file.len() as u64;
    file[0x22..0x2A].copy_from_slice(&start.to_le_bytes());
    file[0x2A..0x32].copy_from_slice(&(start + directory.len() as u64).to_le_bytes());
    file.extend(directory);
    file.iter()
        .zip(KEY.iter().cycle())
        .map(|(b, k)| b ^ k)
        .collect()
}

/// Every word with its times in the song.
pub fn flat(lyrics: &Lyrics) -> Vec<(i64, i64, String)> {
    (lyrics.synced.iter())
        .flat_map(|line| {
            (line.words.iter())
                .map(|w| (line.t_ms + w.start_ms, line.t_ms + w.end_ms, w.text.clone()))
        })
        .collect()
}

/// A SoundFont whose only instrument is a sine wave that goes on for as long as it is held.
pub fn soundfont() -> Arc<SoundFont> {
    // A period of 100 samples is 441 Hz, close to key 69.
    let wave = (0..2000).map(|i| (f64::from(i) / 100.0 * std::f64::consts::TAU).sin() * 12000.0);
    let mut samples: Vec<u8> = wave.flat_map(|v| (v as i16).to_le_bytes()).collect();
    samples.resize(samples.len() + 92, 0);

    let name = |text: &str| {
        let mut name = text.as_bytes().to_vec();
        name.resize(20, 0);
        name
    };
    let words = |values: &[u16]| -> Vec<u8> { cursor(values) };
    let longs =
        |values: &[u32]| -> Vec<u8> { values.iter().flat_map(|v| v.to_le_bytes()).collect() };
    let mut header = [
        name("sine"),
        longs(&[0, 2000, 100, 1900, 44100]),
        vec![69, 0],
    ]
    .concat();
    header.extend(words(&[0, 1]));
    let instrument = |text: &str, bag: u16| [name(text), words(&[bag])].concat();
    let preset = |text: &str, bag: u16| [name(text), words(&[0, 0, bag]), vec![0; 12]].concat();
    let pdta = [
        chunk(b"phdr", &[preset("sine", 0), preset("EOP", 1)].concat()),
        chunk(b"pbag", &words(&[0, 0, 1, 0])),
        chunk(b"pmod", &[0; 10]),
        // 41: the instrument.
        chunk(b"pgen", &words(&[41, 0, 0, 0])),
        chunk(
            b"inst",
            &[instrument("sine", 0), instrument("EOI", 1)].concat(),
        ),
        chunk(b"ibag", &words(&[0, 0, 2, 0])),
        chunk(b"imod", &[0; 10]),
        // 54: loop, 53: the sample.
        chunk(b"igen", &words(&[54, 1, 53, 0, 0, 0])),
        chunk(b"shdr", &[header, vec![0; 46]].concat()),
    ];
    let list = |kind: &[u8], chunks: &[u8]| chunk(b"LIST", &[kind, chunks].concat());
    let body = [
        b"sfbk".to_vec(),
        list(b"INFO", &chunk(b"ifil", &words(&[2, 1]))),
        list(b"sdta", &chunk(b"smpl", &samples)),
        list(b"pdta", &pdta.concat()),
    ];
    let file = chunk(b"RIFF", &body.concat());
    Arc::new(SoundFont::new(&mut Cursor::new(file)).unwrap())
}

fn chunk(id: &[u8; 4], data: &[u8]) -> Vec<u8> {
    [id, &(data.len() as u32).to_le_bytes()[..], data].concat()
}

/// A WAV file with 16 bits a sample.
pub fn wav(sound: &[StereoFrame], rate: u32) -> Vec<u8> {
    let samples = sound.iter().flatten();
    let samples: Vec<u8> = samples
        .flat_map(|v| ((v.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16).to_le_bytes())
        .collect();
    let mut format = [1_u16, 2]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect::<Vec<u8>>();
    format.extend(rate.to_le_bytes());
    format.extend((rate * 4).to_le_bytes());
    format.extend([4, 0, 16, 0]);
    let body = [
        b"WAVE".to_vec(),
        chunk(b"fmt ", &format),
        chunk(b"data", &samples),
    ];
    chunk(b"RIFF", &body.concat())
}

/// A folder that is gone after the test.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("rustoke-midi-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Write a file, along with the folders it is in.
    pub fn write(&self, path: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
