use std::path::PathBuf;

pub const DEFAULT_PORT: u16 = 8787;
pub const DEFAULT_QUEUE_LIMIT: usize = 3;
pub const DEFAULT_SEARCH_LIMIT: usize = 8;
pub const MAX_SONG_DURATION_SECS: f64 = 20.0 * 60.0;

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub queue_limit: usize,
    pub search_limit: usize,
    pub yt_dlp: String,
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
            yt_dlp: "yt-dlp".to_string(),
            demucs: "demucs".to_string(),
            cloudflared: "cloudflared".to_string(),
            demucs_model: "htdemucs".to_string(),
            no_tunnel: false,
            headless: false,
            cache_root: std::env::temp_dir().join("rustoke").join("cache"),
        }
    }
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
  RUSTOKE_PORT, RUSTOKE_QUEUE_LIMIT, RUSTOKE_YTDLP, RUSTOKE_DEMUCS,
  RUSTOKE_CLOUDFLARED, RUSTOKE_DEMUCS_MODEL, RUSTOKE_NO_TUNNEL=1,
  RUSTOKE_DATA_DIR
"
}

impl Config {
    /// Parse CLI arguments + environment overrides. Returns Err(message) for invalid args
    /// (including `--help`, which the caller should print and exit successfully).
    pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Self, String> {
        let mut cfg = Config::default();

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
        if let Ok(v) = std::env::var("RUSTOKE_YTDLP") {
            if !v.trim().is_empty() {
                cfg.yt_dlp = v;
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
        assert!(c.demucs_model.contains("htdemucs"));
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
