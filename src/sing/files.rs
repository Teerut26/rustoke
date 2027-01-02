//! The files separation needs: ONNX Runtime (with DirectML on Windows) and the
//! models, each pinned to its SHA-256. `installer::sing` downloads them.

use std::path::{Path, PathBuf};

use super::Model;
use crate::installer::app_data_dir;

/// A file separation needs.
#[derive(Clone, Copy, Debug)]
pub struct Asset {
    pub file: &'static str,
    pub url: &'static str,
    /// The file inside the zip at `url`; `None`: `url` is the file.
    pub entry: Option<&'static str>,
    pub size: u64,
    /// Bytes to download for it.
    pub download: u64,
    pub sha256: &'static str,
}

struct Runtime {
    dir: &'static str,
    assets: &'static [Asset],
}

macro_rules! nuget {
    ($id:literal, $version:literal) => {
        concat!(
            "https://api.nuget.org/v3-flatcontainer/",
            $id,
            "/",
            $version,
            "/",
            $id,
            ".",
            $version,
            ".nupkg"
        )
    };
}

#[cfg(all(windows, target_arch = "x86_64"))]
const RUNTIME: Option<Runtime> = Some(Runtime {
    dir: "onnxruntime-1.24.4-dml",
    assets: &[
        Asset {
            file: RUNTIME_LIB,
            url: nuget!("microsoft.ml.onnxruntime.directml", "1.24.4"),
            entry: Some("runtimes/win-x64/native/onnxruntime.dll"),
            size: 17_328_152,
            download: 6_039_111,
            sha256: "e7eedec6a6f26dc39dc948276a75ef6d2bee3fff944d874ceed0bbd3b97bff40",
        },
        Asset {
            file: "DirectML.dll",
            url: nuget!("microsoft.ai.directml", "1.15.4"),
            entry: Some("bin/x64-win/DirectML.dll"),
            size: 18_527_776,
            download: 9_332_741,
            sha256: "9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1",
        },
    ],
});
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const RUNTIME: Option<Runtime> = Some(Runtime {
    dir: "onnxruntime-1.24.4",
    assets: &[Asset {
        file: RUNTIME_LIB,
        url: nuget!("microsoft.ml.onnxruntime", "1.24.4"),
        entry: Some("runtimes/linux-x64/native/libonnxruntime.so"),
        size: 22_159_232,
        download: 7_950_245,
        sha256: "d132535d051344ff5c64c9c200004150559049a81ed330eb4422c1962fb6b7e4",
    }],
});
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const RUNTIME: Option<Runtime> = Some(Runtime {
    dir: "onnxruntime-1.24.4",
    assets: &[Asset {
        file: RUNTIME_LIB,
        url: nuget!("microsoft.ml.onnxruntime", "1.24.4"),
        entry: Some("runtimes/linux-arm64/native/libonnxruntime.so"),
        size: 18_625_376,
        download: 6_977_175,
        sha256: "52b2a0e75e79468404284fec38ad5ee1a7a996232274f5e1b84f3e793fb07554",
    }],
});
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const RUNTIME: Option<Runtime> = Some(Runtime {
    dir: "onnxruntime-1.24.4",
    assets: &[Asset {
        file: RUNTIME_LIB,
        url: nuget!("microsoft.ml.onnxruntime", "1.24.4"),
        entry: Some("runtimes/osx-arm64/native/libonnxruntime.dylib"),
        size: 35_451_632,
        download: 9_742_969,
        sha256: "0db33e160224e480c17932799d1dfaea59853b8e722b57bf61932c87e03586f0",
    }],
});
// The last release built for Intel Macs.
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
const RUNTIME: Option<Runtime> = Some(Runtime {
    dir: "onnxruntime-1.23.2",
    assets: &[Asset {
        file: RUNTIME_LIB,
        url: nuget!("microsoft.ml.onnxruntime", "1.23.2"),
        entry: Some("runtimes/osx-x64/native/libonnxruntime.dylib"),
        size: 39_742_608,
        download: 11_498_106,
        sha256: "8c9c78de65ea3786f987c0d980e9c1b13a3a5fbc6b3e2965ba05b450e6e4c054",
    }],
});
#[cfg(not(any(
    all(windows, target_arch = "x86_64"),
    all(
        any(target_os = "linux", target_os = "macos"),
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
)))]
const RUNTIME: Option<Runtime> = None;

pub const RUNTIME_LIB: &str = if cfg!(windows) {
    "onnxruntime.dll"
} else if cfg!(target_os = "macos") {
    "libonnxruntime.dylib"
} else {
    "libonnxruntime.so"
};

/// Everything separation puts on disk outside the song cache.
pub fn dir() -> PathBuf {
    app_data_dir().join("sing")
}

pub fn runtime_dir() -> PathBuf {
    dir().join(RUNTIME.as_ref().map_or("onnxruntime", |r| r.dir))
}

pub fn model_path(model: &Model) -> PathBuf {
    dir().join("models").join(model.file)
}

/// Whether there is an ONNX Runtime for this computer.
pub fn supported() -> bool {
    RUNTIME.is_some()
}

/// The small model of "Beat This!", for the beat counter. MIT licence.
const BEAT_MODEL: Asset = Asset {
    file: "beat_this_small0.onnx",
    url: "https://huggingface.co/jenila-ai/beat-this-small0-onnx/resolve/a1e1e4a99a55e167f4a7dc2df254ae404c2729ec/beat_this_small0.onnx",
    entry: None,
    size: 10_401_066,
    download: 10_401_066,
    sha256: "1dbbac9e2410debf083d4002f2c2b12b61a42b3cde9b0f6fb27cc9e1b61e7517",
};

pub fn beat_model_path() -> PathBuf {
    dir().join("models").join(BEAT_MODEL.file)
}

/// Every file the beat counter needs, and where it goes.
pub fn beat_plan() -> Vec<(PathBuf, Asset)> {
    with_runtime([(beat_model_path(), BEAT_MODEL)])
}

/// Every file `model` needs, and where it goes.
pub fn plan(model: &Model) -> Vec<(PathBuf, Asset)> {
    let weights = Asset {
        file: model.file,
        url: model.url,
        entry: None,
        size: model.size,
        download: model.size,
        sha256: model.sha256,
    };
    with_runtime([(model_path(model), weights)])
}

/// What a model needs, whose own files are `model`.
pub fn with_runtime(model: impl IntoIterator<Item = (PathBuf, Asset)>) -> Vec<(PathBuf, Asset)> {
    let Some(runtime) = &RUNTIME else {
        return Vec::new();
    };
    let runtime = runtime.assets.iter();
    runtime
        .map(|asset| (runtime_dir().join(asset.file), *asset))
        .chain(model)
        .collect()
}

/// The file is there at its size. Its hash is checked as it is downloaded.
pub fn in_place(path: &Path, asset: &Asset) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.len() == asset.size)
}

pub fn installed(model: &Model) -> bool {
    all_in_place(&plan(model))
}

pub fn beat_installed() -> bool {
    all_in_place(&beat_plan())
}

pub fn all_in_place(plan: &[(PathBuf, Asset)]) -> bool {
    supported() && plan.iter().all(|(path, asset)| in_place(path, asset))
}

#[cfg(test)]
mod tests {
    use super::super::MODELS;
    use super::*;

    #[test]
    fn the_plan_covers_the_runtime_and_the_model() {
        assert!(supported(), "every released platform has a runtime");
        for model in &MODELS {
            let plan = plan(model);
            let has = |path: PathBuf| plan.iter().any(|(p, _)| *p == path);
            assert!(has(model_path(model)));
            assert!(has(runtime_dir().join(RUNTIME_LIB)));
            assert!(plan.iter().all(|(_, a)| a.sha256.len() == 64));
        }
        // Both use the same runtime.
        let beat = beat_plan();
        assert_eq!(beat.len(), plan(&MODELS[0]).len());
        assert!(beat.iter().any(|(p, _)| *p == beat_model_path()));
    }
}
