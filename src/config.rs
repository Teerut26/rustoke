//! Command-line options, environment overrides and saved settings.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::video::VideoQuality;

pub const DEFAULT_PORT: u16 = 8787;
/// Songs one phone may have waiting; 0 is unlimited.
pub const DEFAULT_QUEUE_LIMIT: usize = 0;
pub const DEFAULT_SEARCH_LIMIT: usize = 8;
/// Program names looked up on PATH when nothing else is configured.
pub const FFMPEG_DEFAULT: &str = "ffmpeg";
pub const DEMUCS_DEFAULT: &str = "demucs";
pub const CLOUDFLARED_DEFAULT: &str = "cloudflared";
pub const MAX_SONG_DURATION_SECS: f64 = 20.0 * 60.0;

/// Default separation model on first launch.
pub const DEFAULT_SEPARATION_MODEL: &str = SPLEETER_2STEMS_MODEL;
pub const SPLEETER_2STEMS_MODEL: &str = "spleeter-2stems";
pub const UVR_MDXNET_9482_MODEL: &str = "uvr-mdxnet-9482";

/// Models handled by the bundled Sherpa-ONNX source-separation runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SherpaModel {
    Spleeter2Stems,
    UvrMdxnet9482,
}

impl SherpaModel {
    pub fn id(self) -> &'static str {
        match self {
            SherpaModel::Spleeter2Stems => SPLEETER_2STEMS_MODEL,
            SherpaModel::UvrMdxnet9482 => UVR_MDXNET_9482_MODEL,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SherpaModel::Spleeter2Stems => "Spleeter 2-stems",
            SherpaModel::UvrMdxnet9482 => "UVR_MDXNET_9482",
        }
    }
}

/// Resolve a model name (including common aliases) to a Sherpa-ONNX model.
pub fn sherpa_model(raw: &str) -> Option<SherpaModel> {
    let key = raw.trim().to_ascii_lowercase().replace(['_', ' '], "-");
    match key.as_str() {
        "spleeter-2stems" | "spleeter-2-stems" => Some(SherpaModel::Spleeter2Stems),
        "uvr-mdxnet-9482" | "uvr-mdxnet-9482.onnx" => Some(SherpaModel::UvrMdxnet9482),
        _ => None,
    }
}

/// Human-readable label for a stored model name.
pub fn model_display_name(name: &str) -> String {
    sherpa_model(name)
        .map(|m| m.label().to_string())
        .unwrap_or_else(|| name.to_string())
}

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub queue_limit: usize,
    pub search_limit: usize,
    pub ffmpeg: String,
    pub demucs: String,
    pub cloudflared: String,
    pub demucs_model: String,
    pub no_tunnel: bool,
    pub headless: bool,
    pub cache_root: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            queue_limit: DEFAULT_QUEUE_LIMIT,
            search_limit: DEFAULT_SEARCH_LIMIT,
            ffmpeg: FFMPEG_DEFAULT.to_string(),
            demucs: DEMUCS_DEFAULT.to_string(),
            cloudflared: CLOUDFLARED_DEFAULT.to_string(),
            demucs_model: DEFAULT_SEPARATION_MODEL.to_string(),
            no_tunnel: false,
            headless: false,
            cache_root: std::env::temp_dir().join("rustoke").join("cache"),
        }
    }
}

#[derive(Default, Debug, Serialize, Deserialize)]
struct SavedSettings {
    #[serde(default)]
    demucs_model: Option<String>,
    #[serde(default)]
    use_lan_link: bool,
    #[serde(default)]
    reactions_off: bool,
    parallel_separations: Option<usize>,
    queue_limit: Option<usize>,
    /// Picture height.
    video_quality: Option<u32>,
}

pub fn saved_settings_path() -> PathBuf {
    crate::installer::app_data_dir().join("settings.json")
}

/// Trim and validate a separation model name typed by the user.
pub fn validate_demucs_model(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("กรุณาเลือกหรือพิมพ์ชื่อโมเดลแยกเสียง".to_string());
    }
    if let Some(model) = sherpa_model(name) {
        return Ok(model.id().to_string());
    }
    if name.chars().count() > 80 {
        return Err("ชื่อโมเดลยาวเกินไป (สูงสุด 80 ตัวอักษร)".to_string());
    }
    if name.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("ชื่อโมเดลต้องไม่มีช่องว่างหรืออักขระควบคุม".to_string());
    }
    Ok(name.to_string())
}

/// Load the model saved from the desktop GUI, if any.
pub fn load_saved_demucs_model() -> Option<String> {
    load_demucs_model_from(&saved_settings_path())
}

fn read_settings(path: &Path) -> Option<SavedSettings> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn load_demucs_model_from(path: &Path) -> Option<String> {
    read_settings(path)?
        .demucs_model
        .as_deref()
        .and_then(|m| validate_demucs_model(m).ok())
}

/// Persist the selected model for future launches (keeps any other settings fields).
pub fn save_demucs_model(raw: &str) -> Result<String, String> {
    save_demucs_model_to(&saved_settings_path(), raw)
}

fn save_demucs_model_to(path: &Path, raw: &str) -> Result<String, String> {
    let model = validate_demucs_model(raw)?;
    write_setting(path, "demucs_model", model.clone().into())
        .map_err(|e| format!("บันทึกการตั้งค่าโมเดลไม่สำเร็จ: {e}"))?;
    Ok(model)
}

/// Whether the phone remote link was last switched to Wi-Fi / LAN.
pub fn load_saved_use_lan_link() -> bool {
    load_use_lan_link_from(&saved_settings_path())
}

fn load_use_lan_link_from(path: &Path) -> bool {
    read_settings(path).is_some_and(|s| s.use_lan_link)
}

/// Persist the choice between the Wi-Fi / LAN and Cloudflare links.
pub fn save_use_lan_link(use_lan: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "use_lan_link", use_lan.into())
        .map_err(|e| format!("บันทึกการตั้งค่าลิงก์ไม่สำเร็จ: {e}"))
}

/// Whether the host turned phone cheers off.
pub fn load_saved_reactions_off() -> bool {
    read_settings(&saved_settings_path()).is_some_and(|s| s.reactions_off)
}

pub fn save_reactions_off(off: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "reactions_off", off.into())
        .map_err(|e| format!("บันทึกการตั้งค่าอีโมจิไม่สำเร็จ: {e}"))
}

pub const DEFAULT_PARALLEL_SEPARATIONS: usize = 2;
pub const MAX_PARALLEL_SEPARATIONS: usize = 4;

/// How many songs to separate at once, as chosen in the desktop GUI.
pub fn load_saved_parallel_separations() -> usize {
    load_parallel_separations_from(&saved_settings_path())
}

fn load_parallel_separations_from(path: &Path) -> usize {
    read_settings(path)
        .and_then(|s| s.parallel_separations)
        .map_or(DEFAULT_PARALLEL_SEPARATIONS, clamp_parallel_separations)
}

fn clamp_parallel_separations(count: usize) -> usize {
    count.clamp(1, MAX_PARALLEL_SEPARATIONS)
}

/// Persist the separation limit and return the value actually saved.
pub fn save_parallel_separations(count: usize) -> Result<usize, String> {
    let count = clamp_parallel_separations(count);
    write_setting(&saved_settings_path(), "parallel_separations", count.into())
        .map_err(|e| format!("บันทึกการตั้งค่าจำนวนเพลงไม่สำเร็จ: {e}"))?;
    Ok(count)
}

/// Per-phone queue limit chosen in the desktop GUI (0 is unlimited).
fn load_queue_limit_from(path: &Path) -> Option<usize> {
    read_settings(path)?.queue_limit
}

pub fn save_queue_limit(limit: usize) -> Result<(), String> {
    write_setting(&saved_settings_path(), "queue_limit", limit.into())
        .map_err(|e| format!("บันทึกการตั้งค่าโควตาคิวไม่สำเร็จ: {e}"))
}

/// Video size, as chosen in the desktop GUI.
pub fn load_saved_video_quality() -> VideoQuality {
    load_video_quality_from(&saved_settings_path())
}

fn load_video_quality_from(path: &Path) -> VideoQuality {
    read_settings(path)
        .and_then(|s| VideoQuality::from_height(s.video_quality?))
        .unwrap_or_default()
}

pub fn save_video_quality(quality: VideoQuality) -> Result<(), String> {
    write_setting(
        &saved_settings_path(),
        "video_quality",
        quality.height().into(),
    )
    .map_err(|e| format!("บันทึกการตั้งค่าความละเอียดวิดีโอไม่สำเร็จ: {e}"))
}

/// Set one field of the settings file, keeping the others.
fn write_setting(path: &Path, key: &str, value: serde_json::Value) -> std::io::Result<()> {
    let mut settings = std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Map<_, _>>(&s).ok())
        .unwrap_or_default();
    settings.insert(key.to_string(), value);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(&settings)?)
}

/// Version of this build, without the leading `v`. Set by `build.rs` from the release tag.
pub const VERSION: &str = env!("RUSTOKE_VERSION");

pub fn help_text() -> &'static str {
    "Rustoke — คาราโอเกะบนเดสก์ท็อป (Rust + egui)

การใช้งาน:
  rustoke [ตัวเลือก]

ตัวเลือก:
  --headless          รันเฉพาะเซิร์ฟเวอร์เว็บ/คิวเพลง (ไม่เปิดหน้าต่าง egui)
  --no-tunnel         ไม่เปิด Cloudflare Quick Tunnel (ใช้ LAN/localhost)
  --port <PORT>       พอร์ตเว็บรีโมต (ค่าเริ่มต้น: 8787)
  --version, -V       แสดงเลขเวอร์ชัน
  --help, -h          แสดงข้อความนี้

ตัวแปรสภาพแวดล้อม:
  RUSTOKE_PORT, RUSTOKE_QUEUE_LIMIT, RUSTOKE_FFMPEG, RUSTOKE_DEMUCS,
  RUSTOKE_CLOUDFLARED, RUSTOKE_DEMUCS_MODEL, RUSTOKE_NO_TUNNEL=1,
  RUSTOKE_DATA_DIR, RUSTOKE_RENDERER=wgpu|glow (บังคับระบบแสดงผล)
  โมเดลแยกเสียง: htdemucs, htdemucs_ft, ... (Demucs), spleeter-2stems,
  uvr-mdxnet-9482 (Sherpa-ONNX)
"
}

impl Config {
    /// Parse CLI arguments + environment overrides. Returns Err(message) for invalid args
    /// (including `--help`, which the caller should print and exit successfully).
    pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Self, String> {
        let mut cfg = Config::default();
        if let Some(model) = load_saved_demucs_model() {
            cfg.demucs_model = model;
        }
        if let Some(limit) = load_queue_limit_from(&saved_settings_path()) {
            cfg.queue_limit = limit;
        }
        cfg.apply_env();

        let mut iter = args.into_iter().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--help" | "-h" => return Err(help_text().to_string()),
                "--headless" => cfg.headless = true,
                "--no-tunnel" => cfg.no_tunnel = true,
                "--port" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| "--port ต้องระบุหมายเลขพอร์ต".to_string())?;
                    cfg.port = parse_port(&value)?;
                }
                other => match other.strip_prefix("--port=") {
                    Some(value) => cfg.port = parse_port(value)?,
                    None => {
                        return Err(format!("ไม่รู้จักตัวเลือก: {other}\n\n{}", help_text()));
                    }
                },
            }
        }
        // Scope the ephemeral cache by port so multiple instances don't clash.
        cfg.cache_root = std::env::temp_dir()
            .join("rustoke")
            .join(format!("p{}", cfg.port))
            .join("cache");
        Ok(cfg)
    }

    /// Apply `RUSTOKE_*` variables; blank or invalid values are ignored.
    fn apply_env(&mut self) {
        if let Some(port) = env_value("RUSTOKE_PORT").and_then(|v| v.trim().parse().ok()) {
            self.port = port;
        }
        if let Some(limit) = env_value("RUSTOKE_QUEUE_LIMIT").and_then(|v| v.trim().parse().ok()) {
            self.queue_limit = limit;
        }
        for (name, field) in [
            ("RUSTOKE_FFMPEG", &mut self.ffmpeg),
            ("RUSTOKE_DEMUCS", &mut self.demucs),
            ("RUSTOKE_CLOUDFLARED", &mut self.cloudflared),
            ("RUSTOKE_DEMUCS_MODEL", &mut self.demucs_model),
        ] {
            if let Some(value) = env_value(name) {
                *field = value;
            }
        }
        if env_value("RUSTOKE_NO_TUNNEL")
            .is_some_and(|v| matches!(v.trim(), "1" | "true" | "yes" | "on"))
        {
            self.no_tunnel = true;
        }
    }
}

/// Environment variable, unless unset or blank.
fn env_value(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn parse_port(value: &str) -> Result<u16, String> {
    value.parse().map_err(|_| format!("พอร์ตไม่ถูกต้อง: {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let c = Config::default();
        assert_eq!(c.port, DEFAULT_PORT);
        assert_eq!(c.queue_limit, 0);
        assert_eq!(c.demucs_model, DEFAULT_SEPARATION_MODEL);
        assert_eq!(c.demucs_model, SPLEETER_2STEMS_MODEL);
    }

    #[test]
    fn parse_port_flag() {
        let c = Config::parse_args(vec!["rustoke".into(), "--port".into(), "9999".into()]).unwrap();
        assert_eq!(c.port, 9999);
        assert!(c.cache_root.ends_with("p9999/cache"));
        let c = Config::parse_args(vec!["rustoke".into(), "--port=7000".into()]).unwrap();
        assert_eq!(c.port, 7000);
        assert!(c.cache_root.ends_with("p7000/cache"));
    }

    #[test]
    fn validate_model_names() {
        assert_eq!(validate_demucs_model(" htdemucs ").unwrap(), "htdemucs");
        assert!(validate_demucs_model("").is_err());
        assert!(validate_demucs_model("ht demucs").is_err());
        assert_eq!(
            validate_demucs_model(" Spleeter 2-stems ").unwrap(),
            SPLEETER_2STEMS_MODEL
        );
        assert_eq!(
            validate_demucs_model("UVR_MDXNET_9482").unwrap(),
            UVR_MDXNET_9482_MODEL
        );
    }

    #[test]
    fn sherpa_model_aliases() {
        assert_eq!(
            sherpa_model("spleeter-2stems"),
            Some(SherpaModel::Spleeter2Stems)
        );
        assert_eq!(
            sherpa_model("UVR_MDXNET_9482"),
            Some(SherpaModel::UvrMdxnet9482)
        );
        assert_eq!(sherpa_model("htdemucs"), None);
        assert_eq!(
            model_display_name(SPLEETER_2STEMS_MODEL),
            "Spleeter 2-stems"
        );
        assert_eq!(model_display_name("htdemucs"), "htdemucs");
    }

    #[test]
    fn saved_model_roundtrip() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_demucs_model_from(&path), None);
        assert_eq!(
            save_demucs_model_to(&path, " mdx_extra_q ").unwrap(),
            "mdx_extra_q"
        );
        assert_eq!(
            load_demucs_model_from(&path).as_deref(),
            Some("mdx_extra_q")
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_link_choice_keeps_other_settings() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert!(!load_use_lan_link_from(&path));
        save_demucs_model_to(&path, "htdemucs").unwrap();
        write_setting(&path, "use_lan_link", true.into()).unwrap();
        assert!(load_use_lan_link_from(&path));
        assert_eq!(load_demucs_model_from(&path).as_deref(), Some("htdemucs"));
        write_setting(&path, "use_lan_link", false.into()).unwrap();
        assert!(!load_use_lan_link_from(&path));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_queue_limit_roundtrip() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_queue_limit_from(&path), None);
        write_setting(&path, "queue_limit", 5.into()).unwrap();
        assert_eq!(load_queue_limit_from(&path), Some(5));
        write_setting(&path, "queue_limit", 0.into()).unwrap();
        assert_eq!(load_queue_limit_from(&path), Some(0));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_video_quality_defaults_to_360p() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_video_quality_from(&path), VideoQuality::P360);
        write_setting(&path, "video_quality", 720.into()).unwrap();
        assert_eq!(load_video_quality_from(&path), VideoQuality::P720);
        write_setting(&path, "video_quality", 999.into()).unwrap();
        assert_eq!(load_video_quality_from(&path), VideoQuality::P360);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn parse_headless_no_tunnel() {
        let c = Config::parse_args(vec![
            "rustoke".into(),
            "--headless".into(),
            "--no-tunnel".into(),
        ])
        .unwrap();
        assert!(c.headless);
        assert!(c.no_tunnel);
    }
}
