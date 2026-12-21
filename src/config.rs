use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const DEFAULT_PORT: u16 = 8787;
pub const DEFAULT_QUEUE_LIMIT: usize = 3;
pub const DEFAULT_SEARCH_LIMIT: usize = 8;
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
    let key = raw
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-")
        .replace(' ', "-");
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
            ffmpeg: "ffmpeg".to_string(),
            demucs: "demucs".to_string(),
            cloudflared: "cloudflared".to_string(),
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

fn load_demucs_model_from(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let settings: SavedSettings = serde_json::from_str(&text).ok()?;
    settings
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
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("บันทึกการตั้งค่าโมเดลไม่สำเร็จ: {e}"))?;
    }
    let mut obj = std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    obj.insert(
        "demucs_model".to_string(),
        serde_json::Value::String(model.clone()),
    );
    let json = serde_json::to_string_pretty(&serde_json::Value::Object(obj))
        .map_err(|e| format!("บันทึกการตั้งค่าโมเดลไม่สำเร็จ: {e}"))?;
    std::fs::write(path, json)
        .map_err(|e| format!("บันทึกการตั้งค่าโมเดลไม่สำเร็จ: {e}"))?;
    Ok(model)
}

pub fn help_text() -> &'static str {
    "Rustoke — คาราโอเกะบนเดสก์ท็อป (Rust + egui)

การใช้งาน:
  rustoke [ตัวเลือก]

ตัวเลือก:
  --headless          รันเฉพาะเซิร์ฟเวอร์เว็บ/คิวเพลง (ไม่เปิดหน้าต่าง egui)
  --no-tunnel         ไม่เปิด Cloudflare Quick Tunnel (ใช้ LAN/localhost)
  --port <PORT>       พอร์ตเว็บรีโมต (ค่าเริ่มต้น: 8787)
  --help, -h          แสดงข้อความนี้

ตัวแปรสภาพแวดล้อม:
  RUSTOKE_PORT, RUSTOKE_QUEUE_LIMIT, RUSTOKE_FFMPEG, RUSTOKE_DEMUCS,
  RUSTOKE_CLOUDFLARED, RUSTOKE_DEMUCS_MODEL, RUSTOKE_NO_TUNNEL=1,
  RUSTOKE_DATA_DIR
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

        if let Ok(v) = std::env::var("RUSTOKE_PORT") {
            if let Ok(p) = v.trim().parse::<u16>() {
                cfg.port = p;
            }
        }
        if let Ok(v) = std::env::var("RUSTOKE_QUEUE_LIMIT") {
            if let Ok(n) = v.trim().parse::<usize>() {
                if n > 0 {
                    cfg.queue_limit = n;
                }
            }
        }
        if let Ok(v) = std::env::var("RUSTOKE_FFMPEG") {
            if !v.trim().is_empty() {
                cfg.ffmpeg = v;
            }
        }
        if let Ok(v) = std::env::var("RUSTOKE_DEMUCS") {
            if !v.trim().is_empty() {
                cfg.demucs = v;
            }
        }
        if let Ok(v) = std::env::var("RUSTOKE_CLOUDFLARED") {
            if !v.trim().is_empty() {
                cfg.cloudflared = v;
            }
        }
        if let Ok(v) = std::env::var("RUSTOKE_DEMUCS_MODEL") {
            if !v.trim().is_empty() {
                cfg.demucs_model = v;
            }
        }
        if let Ok(v) = std::env::var("RUSTOKE_NO_TUNNEL") {
            if matches!(v.trim(), "1" | "true" | "yes" | "on") {
                cfg.no_tunnel = true;
            }
        }

        let mut iter = args.into_iter().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--help" | "-h" => return Err(help_text().to_string()),
                "--headless" => cfg.headless = true,
                "--no-tunnel" => cfg.no_tunnel = true,
                "--port" => {
                    let val = iter
                        .next()
                        .ok_or_else(|| "--port ต้องระบุหมายเลขพอร์ต".to_string())?;
                    cfg.port = val
                        .parse::<u16>()
                        .map_err(|_| format!("พอร์ตไม่ถูกต้อง: {val}"))?;
                }
                other => {
                    if let Some(val) = other.strip_prefix("--port=") {
                        cfg.port = val
                            .parse::<u16>()
                            .map_err(|_| format!("พอร์ตไม่ถูกต้อง: {val}"))?;
                    } else {
                        return Err(format!("ไม่รู้จักตัวเลือก: {other}\n\n{}", help_text()));
                    }
                }
            }
        }
        // Scope the ephemeral cache by port so multiple instances don't clash.
        cfg.cache_root = std::env::temp_dir()
            .join("rustoke")
            .join(format!("p{}", cfg.port))
            .join("cache");
        Ok(cfg)
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let c = Config::default();
        assert_eq!(c.port, DEFAULT_PORT);
        assert_eq!(c.queue_limit, 3);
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
        assert_eq!(sherpa_model("spleeter-2stems"), Some(SherpaModel::Spleeter2Stems));
        assert_eq!(sherpa_model("UVR_MDXNET_9482"), Some(SherpaModel::UvrMdxnet9482));
        assert_eq!(sherpa_model("htdemucs"), None);
        assert_eq!(model_display_name(SPLEETER_2STEMS_MODEL), "Spleeter 2-stems");
        assert_eq!(model_display_name("htdemucs"), "htdemucs");
    }

    #[test]
    fn saved_model_roundtrip() {
        let path = std::env::temp_dir()
            .join(format!("rustoke-settings-test-{}.json", uuid::Uuid::new_v4()));
        assert_eq!(load_demucs_model_from(&path), None);
        assert_eq!(save_demucs_model_to(&path, " mdx_extra_q ").unwrap(), "mdx_extra_q");
        assert_eq!(load_demucs_model_from(&path).as_deref(), Some("mdx_extra_q"));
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
