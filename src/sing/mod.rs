//! Live vocal separation, adapted from the Sing feature of ytm-rs
//! (<https://github.com/grapedjuice/ytm-rs>, GPL-3.0-only).
//!
//! An MDX-Net model in a worker process (`worker`) separates a song one segment
//! at a time while it plays; `client` starts and talks to that process. `stems`
//! holds what has been separated so far, for the audio engine to subtract.
//! `state::separation` decides which segment comes next.

pub mod client;
pub mod files;
mod proto;
pub mod stems;
pub mod worker;

pub use stems::{Guide, Length, Stems};

/// Sample rate and STFT hop of the MDX-Net models.
pub const MODEL_RATE: u32 = 44_100;
const HOP: usize = 1024;
/// STFT frames the models take at once.
const DIM_T: usize = 256;
/// One segment, in samples at `MODEL_RATE`. The same for every model.
const SEGMENT: usize = HOP * (DIM_T - 1);

#[derive(Debug)]
pub struct Model {
    pub id: &'static str,
    /// What it does to a song, for the settings.
    pub label: &'static str,
    pub description: &'static str,
    file: &'static str,
    url: &'static str,
    size: u64,
    sha256: &'static str,
    n_fft: usize,
    dim_f: usize,
    compensate: f32,
    /// The model gives the vocal; otherwise the instrumental (the vocal is what's left).
    primary_vocals: bool,
}

macro_rules! uvr {
    ($file:literal) => {
        concat!(
            "https://github.com/TRvlvr/model_repo/releases/download/all_public_uvr_models/",
            $file
        )
    };
}

/// The first is the default: it works on every song, where the lead-only model
/// misses some.
pub static MODELS: [Model; 2] = [
    Model {
        id: "Kim_Vocal_2",
        label: "ตัดเสียงร้องทั้งหมด",
        description: "เอาเสียงร้องออกทุกเสียง รวมเสียงประสานด้วย",
        file: "Kim_Vocal_2.onnx",
        url: uvr!("Kim_Vocal_2.onnx"),
        size: 66_759_214,
        sha256: "ce74ef3b6a6024ce44211a07be9cf8bc6d87728cc852a68ab34eb8e58cde9c8b",
        n_fft: 7680,
        dim_f: 3072,
        compensate: 1.009,
        primary_vocals: true,
    },
    Model {
        id: "UVR_MDXNET_KARA_2",
        label: "ตัดเฉพาะเสียงร้องนำ",
        description: "เก็บเสียงประสานไว้ แต่บางเพลงที่ร้องนำซ้อนหลายเสียงอาจตัดไม่หมด",
        file: "UVR_MDXNET_KARA_2.onnx",
        url: uvr!("UVR_MDXNET_KARA_2.onnx"),
        size: 52_786_726,
        sha256: "bf32e15105a09c0f7dddd2b67346146334d6f3ecb399ed7638eba2ab07cbf5f4",
        n_fft: 5120,
        dim_f: 2048,
        compensate: 1.065,
        primary_vocals: false,
    },
];

pub fn model(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id.eq_ignore_ascii_case(id.trim()))
}
