//! Device output through cpal, with a silent real-time fallback.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};

use super::consumer::{AudioChunk, AudioConsumer};
use super::engine::EngineHandle;
use super::snapshot::SnapshotShared;

/// Device buffer size. The real-time callback only copies pre-rendered chunks,
/// so a moderate period keeps latency + position updates responsive while still
/// giving the OS enough deadline slack.
const PREFERRED_BUFFER_FRAMES: u32 = 2048;
const XRUN_LOG_INTERVAL: Duration = Duration::from_secs(2);
const NULL_AUDIO_RATE: u32 = 44_100;
const NULL_AUDIO_FRAMES: usize = 882; // 20 ms at 44.1 kHz

/// Keeps the output (device stream or null-audio thread) alive.
pub struct AudioHost {
    _output: Output,
    pub info: String,
}

enum Output {
    Device { _stream: cpal::Stream },
    Null { _thread: NullOutput },
}

struct NullOutput {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl AudioHost {
    pub fn is_null(&self) -> bool {
        matches!(self._output, Output::Null { .. })
    }
}

impl Drop for NullOutput {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

/// Initialize the audio output. Falls back to a real-time null output thread when
/// no audio device is usable (or RUSTOKE_NULL_AUDIO=1), so the queue still advances.
pub fn init_audio() -> (EngineHandle, AudioHost) {
    let force_null =
        std::env::var("RUSTOKE_NULL_AUDIO").is_ok_and(|v| matches!(v.trim(), "1" | "true" | "yes"));
    if force_null {
        return init_null_audio(None);
    }
    init_device_audio().unwrap_or_else(|reason| {
        eprintln!("[audio] {reason}");
        init_null_audio(Some(reason))
    })
}

pub(crate) fn init_null_audio(reason: Option<String>) -> (EngineHandle, AudioHost) {
    let engine = EngineHandle::new(NULL_AUDIO_RATE, true);
    let rx = engine.new_output_receiver();
    let snap = engine.snap.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_thread = stop.clone();
    let thread = thread::Builder::new()
        .name("rustoke-null-audio".to_string())
        .spawn(move || {
            let mut consumer = AudioConsumer::new(rx, NULL_AUDIO_RATE as f64);
            let mut buf = vec![0.0f32; NULL_AUDIO_FRAMES];
            let period = Duration::from_secs_f64(NULL_AUDIO_FRAMES as f64 / NULL_AUDIO_RATE as f64);
            let mut next = Instant::now();
            while !stop_thread.load(Ordering::Relaxed) {
                consumer.fill_f32(&mut buf, 1, &snap);
                next += period;
                let now = Instant::now();
                if next > now {
                    thread::sleep(next - now);
                } else if now.duration_since(next) > Duration::from_millis(200) {
                    next = now;
                }
            }
        })
        .expect("spawn null audio thread");
    let mut info = "โหมดทดสอบเสียง (Null audio)".to_string();
    if let Some(reason) = reason {
        info = format!("{info} — {reason}");
    }
    let host = AudioHost {
        _output: Output::Null {
            _thread: NullOutput {
                stop,
                thread: Some(thread),
            },
        },
        info,
    };
    (engine, host)
}

fn init_device_audio() -> Result<(EngineHandle, AudioHost), String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or_else(|| "ไม่พบอุปกรณ์ส่งเสียงออก".to_string())?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("อ่านค่าอุปกรณ์เสียงไม่สำเร็จ: {e}"))?;
    let sample_format = supported.sample_format();
    let mut config: StreamConfig = supported.config();
    // Request a moderately larger device buffer when the backend exposes a
    // range; this gives the audio callback more slack during CPU-heavy work.
    if let cpal::SupportedBufferSize::Range { min, max } = *supported.buffer_size() {
        let target = PREFERRED_BUFFER_FRAMES.clamp(min, max);
        config.buffer_size = cpal::BufferSize::Fixed(target);
    }
    let rate = config.sample_rate;
    let channels = config.channels;
    let engine = EngineHandle::new(rate, false);

    let stream = match open_stream(&device, config, sample_format, &engine) {
        Err(err) if matches!(config.buffer_size, cpal::BufferSize::Fixed(_)) => {
            eprintln!("[audio] ใช้ขนาดบัฟเฟอร์ที่กำหนดไม่ได้ ลองค่าเริ่มต้น: {err}");
            config.buffer_size = cpal::BufferSize::Default;
            open_stream(&device, config, sample_format, &engine)?
        }
        result => result?,
    };
    stream
        .play()
        .map_err(|e| format!("เริ่มเล่นเสียงออกไม่สำเร็จ: {e}"))?;
    let device_name = device
        .description()
        .map(|d| d.to_string())
        .unwrap_or_else(|_| "audio output".to_string());
    let host = AudioHost {
        _output: Output::Device { _stream: stream },
        info: format!("{device_name} — {rate} Hz, {channels} ch"),
    };
    Ok((engine, host))
}

fn open_stream(
    device: &cpal::Device,
    config: StreamConfig,
    sample_format: SampleFormat,
    engine: &EngineHandle,
) -> Result<cpal::Stream, String> {
    let build = match sample_format {
        SampleFormat::F32 => build_stream::<f32>,
        SampleFormat::F64 => build_stream::<f64>,
        SampleFormat::I8 => build_stream::<i8>,
        SampleFormat::I16 => build_stream::<i16>,
        SampleFormat::I32 => build_stream::<i32>,
        SampleFormat::U8 => build_stream::<u8>,
        SampleFormat::U16 => build_stream::<u16>,
        other => return Err(format!("ไม่รองรับรูปแบบเสียงอุปกรณ์: {other:?}")),
    };
    build(
        device,
        config,
        engine.snap.clone(),
        engine.new_output_receiver(),
    )
}

/// Build a typed cpal output stream for sample format T.
fn build_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    snap: Arc<SnapshotShared>,
    rx: Receiver<AudioChunk>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let err_snap = snap.clone();
    let last_xrun_log = Mutex::new(None::<Instant>);
    let mut consumer = AudioConsumer::new(rx, config.sample_rate as f64);
    let mut scratch = vec![0.0f32; 8192];
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _info: &cpal::OutputCallbackInfo| {
                let len = data.len();
                if scratch.len() < len {
                    scratch.resize(len, 0.0);
                }
                consumer.fill_f32(&mut scratch[..len], channels, &snap);
                for (dst, src) in data.iter_mut().zip(&scratch) {
                    *dst = T::from_sample(*src);
                }
            },
            move |err| {
                if !matches!(err.kind(), cpal::ErrorKind::Xrun) {
                    eprintln!("[audio] stream error: {err}");
                    err_snap.set_device_error(err.to_string());
                    return;
                }
                // Buffer underrun/overrun is usually a transient CPU spike
                // (e.g. while Demucs separates stems). Rate-limit the log
                // and never surface it as a device failure.
                let mut last = last_xrun_log.lock().unwrap_or_else(|e| e.into_inner());
                if last.is_none_or(|t| t.elapsed() >= XRUN_LOG_INTERVAL) {
                    eprintln!("[audio] stream warning (buffer overload, continuing): {err}");
                    *last = Some(Instant::now());
                }
            },
            None,
        )
        .map_err(|e| format!("เปิดอุปกรณ์เสียงไม่สำเร็จ: {e}"))
}
