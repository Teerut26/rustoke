//! The TinyASR models, each pinned to its SHA-256. `installer::lyric_sync` downloads them.

use std::path::PathBuf;

use super::Tongue;
use crate::installer::app_data_dir;

/// A gzipped file to download.
#[derive(Debug)]
pub struct Asset {
    /// Its name once unpacked.
    pub file: &'static str,
    pub url: &'static str,
    /// Of the download.
    pub sha256: &'static str,
    /// Unpacked.
    pub size: u64,
}

macro_rules! tinyasr {
    ($file:literal) => {
        concat!(
            "https://huggingface.co/TelegramMessenger/TinyASR/resolve/688bb321efd4609a4ff1378647faba0a6ce4e48e/models/",
            $file,
            ".gz"
        )
    };
}

/// Tells singing from silence.
pub const VOICE: Asset = Asset {
    file: "silero_vad.onnx",
    url: tinyasr!("silero_vad.onnx"),
    sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
    size: 2_204_103,
};
const THAI: Asset = Asset {
    file: "th-lo.tzf",
    url: tinyasr!("th-lo.tzf"),
    sha256: "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8",
    size: 41_183_271,
};
const ENGLISH: Asset = Asset {
    file: "en-ru-uk.tzf",
    url: tinyasr!("en-ru-uk.tzf"),
    sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
    size: 38_257_705,
};

impl Asset {
    pub fn path(&self) -> PathBuf {
        app_data_dir().join("lyric-sync").join(self.file)
    }

    /// The file is there at its size. Its hash is checked as it is downloaded.
    pub fn in_place(&self) -> bool {
        let found = self.path().metadata();
        found.is_ok_and(|m| m.is_file() && m.len() == self.size)
    }
}

/// Tells languages apart.
pub const LANGUAGE: Asset = Asset {
    file: "tinylid.bin",
    url: tinyasr!("tinylid.bin"),
    sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
    size: 4_443_098,
};

/// What understands `tongue`.
pub fn words(tongue: Tongue) -> &'static Asset {
    match tongue {
        Tongue::Thai => &THAI,
        Tongue::English => &ENGLISH,
    }
}

/// What is needed to understand `tongue`, or to find out which language is sung.
pub fn plan(tongue: Option<Tongue>) -> [&'static Asset; 2] {
    [&VOICE, tongue.map_or(&LANGUAGE, words)]
}

pub fn installed(tongue: Option<Tongue>) -> bool {
    plan(tongue).into_iter().all(Asset::in_place)
}

/// Delete the files, so that they are downloaded again.
pub fn remove(tongue: Option<Tongue>) {
    for asset in plan(tongue) {
        let _ = std::fs::remove_file(asset.path());
    }
}
