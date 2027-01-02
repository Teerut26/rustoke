//! Command-line options, environment overrides and saved settings.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::audio::{EQ_RANGE_DB, EqPreset, EqSetting, MicDevice, Normalize, OutputDevice};
use crate::lyric_style::{LyricStyle, TRANSLATION_SIZE, TRANSLATION_SIZE_RANGE};
use crate::lyric_sync::Writer;
use crate::lyrics::Language;
use crate::model::{LyricFont, ThemeChoice};
use crate::score::SHOW_CHOICES;
use crate::sing::{self, MODELS, Model};
use crate::state::TranslationSetting;
use crate::video::VideoQuality;

pub const DEFAULT_PORT: u16 = 8787;
/// Songs one phone may have waiting; 0 is unlimited.
pub const DEFAULT_QUEUE_LIMIT: usize = 0;
pub const DEFAULT_SEARCH_LIMIT: usize = 8;
/// Program names looked up on PATH when nothing else is configured.
pub const FFMPEG_DEFAULT: &str = "ffmpeg";
pub const CLOUDFLARED_DEFAULT: &str = "cloudflared";
pub const MAX_SONG_DURATION_SECS: f64 = 20.0 * 60.0;

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub queue_limit: usize,
    pub search_limit: usize,
    pub ffmpeg: String,
    pub cloudflared: String,
    pub separation_model: &'static Model,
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
            cloudflared: CLOUDFLARED_DEFAULT.to_string(),
            separation_model: &MODELS[0],
            no_tunnel: false,
            headless: false,
            cache_root: std::env::temp_dir().join("rustoke").join("cache"),
        }
    }
}

#[derive(Default, Debug, Serialize, Deserialize)]
struct SavedSettings {
    separation_model: Option<String>,
    #[serde(default)]
    use_lan_link: bool,
    #[serde(default)]
    reactions_off: bool,
    queue_limit: Option<usize>,
    /// Picture height.
    video_quality: Option<u32>,
    #[serde(default)]
    translate_lyrics: bool,
    /// Language code.
    translate_to: Option<String>,
    /// Percent.
    translation_size: Option<u16>,
    lyric_font: Option<String>,
    /// A `LyricStyle`, read on its own so that an unknown name in it does not
    /// lose the other settings.
    lyric_style: Option<serde_json::Value>,
    theme: Option<String>,
    #[serde(default)]
    beat_counter_off: bool,
    #[serde(default)]
    lyric_sync_off: bool,
    #[serde(default)]
    lyric_writing_off: bool,
    /// What writes Thai lyrics.
    lyric_writer: Option<String>,
    #[serde(default)]
    stage_qr: bool,
    #[serde(default)]
    auto_queue: bool,
    #[serde(default)]
    scoring_off: bool,
    /// Seconds; 0 waits for someone to go on.
    score_secs: Option<u32>,
    equalizer: Option<SavedEqualizer>,
    /// Level that songs are brought to.
    normalize: Option<String>,
    output_device: Option<SavedDevice>,
    microphone: Option<SavedDevice>,
    /// Folder of the MIDI karaoke library.
    midi_folder: Option<PathBuf>,
    /// SoundFont picked by the host; the downloaded one otherwise.
    soundfont: Option<PathBuf>,
}

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(default)]
struct SavedEqualizer {
    on: bool,
    preset: String,
    /// Gain of each band in dB, lowest first.
    custom: Vec<f32>,
}

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(default)]
struct SavedDevice {
    id: String,
    name: String,
}

pub fn saved_settings_path() -> PathBuf {
    crate::installer::app_data_dir().join("settings.json")
}

fn read_settings(path: &Path) -> Option<SavedSettings> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// The separation model chosen in the desktop GUI, if any.
fn load_separation_model_from(path: &Path) -> Option<&'static Model> {
    sing::model(&read_settings(path)?.separation_model?)
}

pub fn save_separation_model(model: &Model) -> Result<(), String> {
    write_setting(&saved_settings_path(), "separation_model", model.id.into())
        .map_err(|e| format!("บันทึกการตั้งค่าโมเดลไม่สำเร็จ: {e}"))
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

/// What Thai lyrics look like, as chosen in the desktop GUI.
pub fn load_saved_lyric_font() -> LyricFont {
    load_lyric_font_from(&saved_settings_path())
}

fn load_lyric_font_from(path: &Path) -> LyricFont {
    read_settings(path)
        .and_then(|s| LyricFont::from_key(&s.lyric_font?))
        .unwrap_or_default()
}

pub fn save_lyric_font(font: LyricFont) -> Result<(), String> {
    write_setting(&saved_settings_path(), "lyric_font", font.key().into())
        .map_err(|e| format!("บันทึกการตั้งค่าฟอนต์เนื้อเพลงไม่สำเร็จ: {e}"))
}

/// Look of the synced lyrics, as chosen in the desktop GUI.
pub fn load_saved_lyric_style() -> LyricStyle {
    load_lyric_style_from(&saved_settings_path())
}

fn load_lyric_style_from(path: &Path) -> LyricStyle {
    read_settings(path)
        .and_then(|s| serde_json::from_value::<LyricStyle>(s.lyric_style?).ok())
        .unwrap_or_default()
        .clamped()
}

pub fn save_lyric_style(style: LyricStyle) -> Result<(), String> {
    save_lyric_style_to(&saved_settings_path(), style)
        .map_err(|e| format!("บันทึกการตั้งค่ารูปแบบเนื้อเพลงไม่สำเร็จ: {e}"))
}

fn save_lyric_style_to(path: &Path, style: LyricStyle) -> std::io::Result<()> {
    write_setting(path, "lyric_style", serde_json::to_value(style)?)
}

/// Colours of the desktop window, as chosen in the desktop GUI.
pub fn load_saved_theme() -> ThemeChoice {
    load_theme_from(&saved_settings_path())
}

fn load_theme_from(path: &Path) -> ThemeChoice {
    read_settings(path)
        .and_then(|s| ThemeChoice::from_key(&s.theme?))
        .unwrap_or_default()
}

pub fn save_theme(theme: ThemeChoice) -> Result<(), String> {
    write_setting(&saved_settings_path(), "theme", theme.key().into())
        .map_err(|e| format!("บันทึกการตั้งค่าธีมไม่สำเร็จ: {e}"))
}

/// Whether the host turned the beat counter off.
pub fn load_saved_beat_counter_off() -> bool {
    read_settings(&saved_settings_path()).is_some_and(|s| s.beat_counter_off)
}

pub fn save_beat_counter_off(off: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "beat_counter_off", off.into())
        .map_err(|e| format!("บันทึกการตั้งค่าตัวนับจังหวะไม่สำเร็จ: {e}"))
}

/// Whether the host turned off timing the lyrics by the vocal.
pub fn load_saved_lyric_sync_off() -> bool {
    read_settings(&saved_settings_path()).is_some_and(|s| s.lyric_sync_off)
}

pub fn save_lyric_sync_off(off: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "lyric_sync_off", off.into())
        .map_err(|e| format!("บันทึกการตั้งค่าปรับเวลาเนื้อเพลงไม่สำเร็จ: {e}"))
}

/// Whether the host turned off making lyrics, or their times, by listening to the vocal.
pub fn load_saved_lyric_writing_off() -> bool {
    read_settings(&saved_settings_path()).is_some_and(|s| s.lyric_writing_off)
}

pub fn save_lyric_writing_off(off: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "lyric_writing_off", off.into())
        .map_err(|e| format!("บันทึกการตั้งค่าทำเนื้อเพลงไม่สำเร็จ: {e}"))
}

/// What writes Thai lyrics by listening to the vocal.
pub fn load_saved_lyric_writer() -> Writer {
    load_lyric_writer_from(&saved_settings_path())
}

fn load_lyric_writer_from(path: &Path) -> Writer {
    read_settings(path)
        .and_then(|s| Writer::from_key(&s.lyric_writer?))
        .unwrap_or_default()
}

pub fn save_lyric_writer(writer: Writer) -> Result<(), String> {
    write_setting(&saved_settings_path(), "lyric_writer", writer.key().into())
        .map_err(|e| format!("บันทึกการตั้งค่าโมเดลทำเนื้อเพลงไม่สำเร็จ: {e}"))
}

/// Whether the host wants the QR code on the stage while a song plays.
pub fn load_saved_stage_qr() -> bool {
    load_stage_qr_from(&saved_settings_path())
}

fn load_stage_qr_from(path: &Path) -> bool {
    read_settings(path).is_some_and(|s| s.stage_qr)
}

pub fn save_stage_qr(on: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "stage_qr", on.into())
        .map_err(|e| format!("บันทึกการตั้งค่า QR Code บนจอไม่สำเร็จ: {e}"))
}

/// Whether songs like the queued ones are added by themselves.
pub fn load_saved_auto_queue() -> bool {
    read_settings(&saved_settings_path()).is_some_and(|s| s.auto_queue)
}

pub fn save_auto_queue(on: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "auto_queue", on.into())
        .map_err(|e| format!("บันทึกการตั้งค่าคิวอัตโนมัติไม่สำเร็จ: {e}"))
}

/// Whether the host turned the singing score off.
pub fn load_saved_scoring_off() -> bool {
    read_settings(&saved_settings_path()).is_some_and(|s| s.scoring_off)
}

pub fn save_scoring_off(off: bool) -> Result<(), String> {
    write_setting(&saved_settings_path(), "scoring_off", off.into())
        .map_err(|e| format!("บันทึกการตั้งค่าคะแนนร้องเพลงไม่สำเร็จ: {e}"))
}

/// Seconds a finished score stays on the stage; 0 waits for someone to go on.
pub fn load_saved_score_secs() -> u32 {
    load_score_secs_from(&saved_settings_path())
}

fn load_score_secs_from(path: &Path) -> u32 {
    read_settings(path)
        .and_then(|s| s.score_secs)
        .filter(|secs| SHOW_CHOICES.contains(secs))
        .unwrap_or(SHOW_CHOICES[0])
}

pub fn save_score_secs(secs: u32) -> Result<(), String> {
    write_setting(&saved_settings_path(), "score_secs", secs.into())
        .map_err(|e| format!("บันทึกเวลาแสดงคะแนนไม่สำเร็จ: {e}"))
}

/// Folder of the MIDI karaoke library.
pub fn load_saved_midi_folder() -> Option<PathBuf> {
    read_settings(&saved_settings_path())?.midi_folder
}

pub fn save_midi_folder(folder: Option<&Path>) -> Result<(), String> {
    write_setting(&saved_settings_path(), "midi_folder", path_value(folder))
        .map_err(|e| format!("บันทึกโฟลเดอร์เพลง MIDI ไม่สำเร็จ: {e}"))
}

/// The SoundFont picked by the host, if not the downloaded one.
pub fn load_saved_soundfont() -> Option<PathBuf> {
    read_settings(&saved_settings_path())?.soundfont
}

pub fn save_soundfont(file: Option<&Path>) -> Result<(), String> {
    write_setting(&saved_settings_path(), "soundfont", path_value(file))
        .map_err(|e| format!("บันทึกชุดเสียงไม่สำเร็จ: {e}"))
}

fn path_value(path: Option<&Path>) -> serde_json::Value {
    path.map(|path| path.to_string_lossy().into_owned()).into()
}

/// Tone of the music, as chosen in the desktop GUI.
pub fn load_saved_equalizer() -> EqSetting {
    load_equalizer_from(&saved_settings_path())
}

fn load_equalizer_from(path: &Path) -> EqSetting {
    let Some(saved) = read_settings(path).and_then(|s| s.equalizer) else {
        return EqSetting::default();
    };
    let mut setting = EqSetting {
        on: saved.on,
        preset: EqPreset::from_key(&saved.preset).unwrap_or_default(),
        ..EqSetting::default()
    };
    for (gain, saved) in setting.custom.iter_mut().zip(saved.custom) {
        *gain = saved.clamp(-EQ_RANGE_DB, EQ_RANGE_DB);
    }
    setting
}

pub fn save_equalizer(setting: EqSetting) -> Result<(), String> {
    save_equalizer_to(&saved_settings_path(), setting)
        .map_err(|e| format!("บันทึกการตั้งค่า EQ ไม่สำเร็จ: {e}"))
}

fn save_equalizer_to(path: &Path, setting: EqSetting) -> std::io::Result<()> {
    let saved = SavedEqualizer {
        on: setting.on,
        preset: setting.preset.key().to_string(),
        custom: setting.custom.to_vec(),
    };
    write_setting(path, "equalizer", serde_json::to_value(saved)?)
}

/// The level every song is brought to.
pub fn load_saved_normalize() -> Normalize {
    load_normalize_from(&saved_settings_path())
}

fn load_normalize_from(path: &Path) -> Normalize {
    read_settings(path)
        .and_then(|s| Normalize::from_key(&s.normalize?))
        .unwrap_or_default()
}

pub fn save_normalize(level: Normalize) -> Result<(), String> {
    write_setting(&saved_settings_path(), "normalize", level.key().into())
        .map_err(|e| format!("บันทึกระดับความดังเพลงไม่สำเร็จ: {e}"))
}

/// The speakers chosen in the desktop GUI; `None` follows the system.
pub fn load_saved_output_device() -> Option<OutputDevice> {
    load_output_device_from(&saved_settings_path())
}

fn load_output_device_from(path: &Path) -> Option<OutputDevice> {
    let saved = read_settings(path)?.output_device?;
    (!saved.id.is_empty()).then_some(OutputDevice {
        id: saved.id,
        name: saved.name,
    })
}

pub fn save_output_device(device: Option<&OutputDevice>) -> Result<(), String> {
    save_output_device_to(&saved_settings_path(), device)
        .map_err(|e| format!("บันทึกการตั้งค่าอุปกรณ์เสียงออกไม่สำเร็จ: {e}"))
}

fn save_output_device_to(path: &Path, device: Option<&OutputDevice>) -> std::io::Result<()> {
    let saved = device.map(|device| SavedDevice {
        id: device.id.clone(),
        name: device.name.clone(),
    });
    write_setting(path, "output_device", serde_json::to_value(saved)?)
}

/// The microphone picked in the desktop GUI; `None` leaves it to the program.
pub fn load_saved_microphone() -> Option<MicDevice> {
    load_microphone_from(&saved_settings_path())
}

fn load_microphone_from(path: &Path) -> Option<MicDevice> {
    let saved = read_settings(path)?.microphone?;
    (!saved.id.is_empty()).then_some(MicDevice {
        id: saved.id,
        name: saved.name,
    })
}

pub fn save_microphone(device: Option<&MicDevice>) -> Result<(), String> {
    save_microphone_to(&saved_settings_path(), device)
        .map_err(|e| format!("บันทึกการตั้งค่าไมค์ไม่สำเร็จ: {e}"))
}

fn save_microphone_to(path: &Path, device: Option<&MicDevice>) -> std::io::Result<()> {
    let saved = device.map(|device| SavedDevice {
        id: device.id.clone(),
        name: device.name.clone(),
    });
    write_setting(path, "microphone", serde_json::to_value(saved)?)
}

/// Whether lyrics are translated, and to what.
pub fn load_saved_translation() -> TranslationSetting {
    load_translation_from(&saved_settings_path())
}

fn load_translation_from(path: &Path) -> TranslationSetting {
    let Some(saved) = read_settings(path) else {
        return TranslationSetting::default();
    };
    let language = saved.translate_to.as_deref().and_then(Language::from_code);
    TranslationSetting {
        on: saved.translate_lyrics,
        language: language.unwrap_or_default(),
    }
}

pub fn save_translation(setting: TranslationSetting) -> Result<(), String> {
    save_translation_to(&saved_settings_path(), setting)
        .map_err(|e| format!("บันทึกการตั้งค่าแปลเนื้อเพลงไม่สำเร็จ: {e}"))
}

fn save_translation_to(path: &Path, setting: TranslationSetting) -> std::io::Result<()> {
    write_setting(path, "translate_to", setting.language.code().into())?;
    write_setting(path, "translate_lyrics", setting.on.into())
}

/// Size of the translation under the lyrics, in percent.
pub fn load_saved_translation_size() -> u16 {
    load_translation_size_from(&saved_settings_path())
}

fn load_translation_size_from(path: &Path) -> u16 {
    read_settings(path)
        .and_then(|s| s.translation_size)
        .unwrap_or(TRANSLATION_SIZE)
        .clamp(
            *TRANSLATION_SIZE_RANGE.start(),
            *TRANSLATION_SIZE_RANGE.end(),
        )
}

pub fn save_translation_size(size: u16) -> Result<(), String> {
    write_setting(&saved_settings_path(), "translation_size", size.into())
        .map_err(|e| format!("บันทึกการตั้งค่าขนาดคำแปลไม่สำเร็จ: {e}"))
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
  RUSTOKE_PORT, RUSTOKE_QUEUE_LIMIT, RUSTOKE_FFMPEG,
  RUSTOKE_CLOUDFLARED, RUSTOKE_SEPARATION_MODEL, RUSTOKE_NO_TUNNEL=1,
  RUSTOKE_DATA_DIR, RUSTOKE_RENDERER=wgpu|glow (บังคับระบบแสดงผล)
  โมเดลแยกเสียง: Kim_Vocal_2 (ตัดเสียงร้องทั้งหมด),
  UVR_MDXNET_KARA_2 (ตัดเฉพาะเสียงร้องนำ)
"
}

impl Config {
    /// Parse CLI arguments + environment overrides. Returns Err(message) for invalid args
    /// (including `--help`, which the caller should print and exit successfully).
    pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Self, String> {
        let mut cfg = Config::default();
        if let Some(model) = load_separation_model_from(&saved_settings_path()) {
            cfg.separation_model = model;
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
            ("RUSTOKE_CLOUDFLARED", &mut self.cloudflared),
        ] {
            if let Some(value) = env_value(name) {
                *field = value;
            }
        }
        if let Some(model) = env_value("RUSTOKE_SEPARATION_MODEL").and_then(|v| sing::model(&v)) {
            self.separation_model = model;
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
        assert_eq!(c.separation_model.id, "Kim_Vocal_2");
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
    fn stage_qr_is_off_until_turned_on() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert!(!load_stage_qr_from(&path));
        write_setting(&path, "use_lan_link", true.into()).unwrap();
        assert!(!load_stage_qr_from(&path));
        write_setting(&path, "stage_qr", true.into()).unwrap();
        assert!(load_stage_qr_from(&path));
        write_setting(&path, "stage_qr", false.into()).unwrap();
        assert!(!load_stage_qr_from(&path));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn saved_choices_keep_each_other_and_old_models_are_ignored() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        let model = || load_separation_model_from(&path).map(|m| m.id);
        assert_eq!(model(), None);
        assert!(!load_use_lan_link_from(&path));
        write_setting(&path, "demucs_model", "htdemucs".into()).unwrap();
        write_setting(&path, "separation_model", "htdemucs".into()).unwrap();
        assert_eq!(model(), None);
        write_setting(&path, "separation_model", "uvr_mdxnet_kara_2".into()).unwrap();
        write_setting(&path, "use_lan_link", true.into()).unwrap();
        assert!(load_use_lan_link_from(&path));
        assert_eq!(model(), Some("UVR_MDXNET_KARA_2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_lyric_writer_defaults_to_openthai() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_lyric_writer_from(&path), Writer::OpenThai);
        for writer in Writer::ALL {
            write_setting(&path, "lyric_writer", writer.key().into()).unwrap();
            assert_eq!(load_lyric_writer_from(&path), writer);
        }
        write_setting(&path, "lyric_writer", "gone".into()).unwrap();
        assert_eq!(load_lyric_writer_from(&path), Writer::OpenThai);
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
    fn saved_lyric_font_falls_back_to_the_standard_one() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_lyric_font_from(&path), LyricFont::Standard);
        for font in LyricFont::ALL {
            write_setting(&path, "lyric_font", font.key().into()).unwrap();
            assert_eq!(load_lyric_font_from(&path), font);
        }
        write_setting(&path, "lyric_font", "unknown".into()).unwrap();
        assert_eq!(load_lyric_font_from(&path), LyricFont::Standard);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_lyric_style_survives_bad_values() {
        use crate::lyric_style::{LyricPreset, SIZE_RANGE};
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_lyric_style_from(&path), LyricStyle::default());
        for preset in LyricPreset::ALL {
            save_lyric_style_to(&path, preset.style()).unwrap();
            assert_eq!(load_lyric_style_from(&path), preset.style());
        }
        write_setting(&path, "queue_limit", 3.into()).unwrap();
        let unknown = serde_json::json!({ "sung": "plaid" });
        write_setting(&path, "lyric_style", unknown).unwrap();
        assert_eq!(load_lyric_style_from(&path), LyricStyle::default());
        assert_eq!(load_queue_limit_from(&path), Some(3));
        // What is missing is as usual, and what is absurd is not taken.
        let huge = serde_json::json!({ "size": 9000 });
        write_setting(&path, "lyric_style", huge).unwrap();
        let expected = LyricStyle {
            size: *SIZE_RANGE.end(),
            ..LyricStyle::default()
        };
        assert_eq!(load_lyric_style_from(&path), expected);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_translation_size_is_kept_in_range() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_translation_size_from(&path), TRANSLATION_SIZE);
        for (saved, expected) in [(150, 150), (1, 60), (9000, 200)] {
            write_setting(&path, "translation_size", saved.into()).unwrap();
            assert_eq!(load_translation_size_from(&path), expected);
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_theme_falls_back_to_dark() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_theme_from(&path), ThemeChoice::Dark);
        for theme in ThemeChoice::ALL {
            write_setting(&path, "theme", theme.key().into()).unwrap();
            assert_eq!(load_theme_from(&path), theme);
        }
        write_setting(&path, "theme", "unknown".into()).unwrap();
        assert_eq!(load_theme_from(&path), ThemeChoice::Dark);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_score_time_is_one_of_the_choices() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_score_secs_from(&path), 7);
        for secs in SHOW_CHOICES {
            write_setting(&path, "score_secs", secs.into()).unwrap();
            assert_eq!(load_score_secs_from(&path), secs);
        }
        write_setting(&path, "score_secs", 1.into()).unwrap();
        assert_eq!(load_score_secs_from(&path), 7);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_sound_choices_roundtrip() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        assert_eq!(load_equalizer_from(&path), EqSetting::default());
        assert_eq!(load_output_device_from(&path), None);
        let mut setting = EqSetting::default();
        setting.set_band(3, -4.5);
        save_equalizer_to(&path, setting).unwrap();
        let device = OutputDevice {
            id: "coreaudio:abc".to_string(),
            name: "ลำโพง".to_string(),
        };
        save_output_device_to(&path, Some(&device)).unwrap();
        assert_eq!(load_equalizer_from(&path), setting);
        assert_eq!(load_output_device_from(&path), Some(device));
        save_output_device_to(&path, None).unwrap();
        assert_eq!(load_output_device_from(&path), None);

        assert_eq!(load_microphone_from(&path), None);
        let mic = MicDevice {
            id: "coreaudio:mic".to_string(),
            name: "ไมค์".to_string(),
        };
        save_microphone_to(&path, Some(&mic)).unwrap();
        assert_eq!(load_microphone_from(&path), Some(mic));
        save_microphone_to(&path, None).unwrap();
        assert_eq!(load_microphone_from(&path), None);

        assert_eq!(load_normalize_from(&path), Normalize::Normal);
        for level in Normalize::ALL {
            write_setting(&path, "normalize", level.key().into()).unwrap();
            assert_eq!(load_normalize_from(&path), level);
        }
        write_setting(&path, "normalize", "?".into()).unwrap();
        assert_eq!(load_normalize_from(&path), Normalize::Normal);

        // Unknown presets, missing bands and wild gains do not break the rest.
        let odd = serde_json::json!({"on": true, "preset": "?", "custom": [99.0]});
        write_setting(&path, "equalizer", odd).unwrap();
        let loaded = load_equalizer_from(&path);
        assert!(loaded.on && loaded.preset == EqPreset::Flat);
        assert_eq!(loaded.custom[..2], [EQ_RANGE_DB, 0.0]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn translation_is_off_until_chosen_and_remembers_the_language() {
        let path = std::env::temp_dir().join(format!(
            "rustoke-settings-test-{}.json",
            uuid::Uuid::new_v4()
        ));
        let fresh = load_translation_from(&path);
        assert!(!fresh.on);
        assert_eq!(fresh.language, Language::Thai);
        write_setting(&path, "queue_limit", 5.into()).unwrap();
        assert!(!load_translation_from(&path).on);
        for on in [true, false] {
            for language in Language::ALL {
                let setting = TranslationSetting { on, language };
                save_translation_to(&path, setting).unwrap();
                assert_eq!(load_translation_from(&path), setting);
            }
        }
        assert_eq!(load_queue_limit_from(&path), Some(5));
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
