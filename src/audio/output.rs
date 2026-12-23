//! Device output through rodio, with a silent real-time fallback.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rodio::cpal::traits::{DeviceTrait, HostTrait};
use rodio::cpal::{self, BufferSize, SupportedBufferSize};
use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};

use super::consumer::AudioConsumer;
use super::engine::EngineHandle;
use super::snapshot::SnapshotShared;

/// Device buffer size. The real-time callback only copies pre-rendered chunks,
/// so a moderate period keeps latency + position updates responsive while still
/// giving the OS enough deadline slack.
const PREFERRED_BUFFER_FRAMES: u32 = 2048;
/// Taken at a time when the device chooses its own buffer size.
const FALLBACK_BLOCK_FRAMES: u32 = 512;
const XRUN_LOG_INTERVAL: Duration = Duration::from_secs(2);
const NULL_AUDIO_RATE: u32 = 44_100;
const NULL_AUDIO_FRAMES: usize = 882; // 20 ms at 44.1 kHz

/// Keeps the output (device stream or null-audio thread) alive.
pub struct AudioHost {
    _output: Output,
    pub info: String,
}

enum Output {
    Device { _sink: MixerDeviceSink },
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
    let engine = EngineHandle::new(supported.sample_rate(), false);
    let open = |buffer| open_sink(device.clone(), buffer, &engine);
    let sink = match *supported.buffer_size() {
        // A moderately larger buffer gives the audio callback more slack during
        // CPU-heavy work.
        SupportedBufferSize::Range { min, max } => {
            let frames = PREFERRED_BUFFER_FRAMES.clamp(min, max);
            open(BufferSize::Fixed(frames)).or_else(|e| {
                eprintln!("[audio] ใช้ขนาดบัฟเฟอร์ที่กำหนดไม่ได้ ลองค่าเริ่มต้น: {e}");
                open(BufferSize::Default)
            })
        }
        SupportedBufferSize::Unknown => open(BufferSize::Default),
    }?;
    let device_name = device
        .description()
        .map(|d| d.to_string())
        .unwrap_or_else(|_| "audio output".to_string());
    let config = sink.config();
    let info = format!(
        "{device_name} — {} Hz, {} ch",
        config.sample_rate(),
        config.channel_count()
    );
    let host = AudioHost {
        _output: Output::Device { _sink: sink },
        info,
    };
    Ok((engine, host))
}

/// Open the device with rodio and play the engine's sound on it.
fn open_sink(
    device: cpal::Device,
    buffer: BufferSize,
    engine: &EngineHandle,
) -> Result<MixerDeviceSink, String> {
    let failed = |e| format!("เปิดอุปกรณ์เสียงไม่สำเร็จ: {}", with_cause(&e));
    let snap = engine.snap.clone();
    let mut last_xrun_log = None::<Instant>;
    let mut sink = DeviceSinkBuilder::from_device(device)
        .map_err(failed)?
        .with_buffer_size(buffer)
        .with_error_callback(move |err: cpal::Error| {
            if !matches!(err.kind(), cpal::ErrorKind::Xrun) {
                eprintln!("[audio] stream error: {err}");
                snap.set_device_error(err.to_string());
                return;
            }
            // Buffer underrun/overrun is usually a transient CPU spike
            // (e.g. while vocals are separated). Rate-limit the log
            // and never surface it as a device failure.
            if last_xrun_log.is_none_or(|t| t.elapsed() >= XRUN_LOG_INTERVAL) {
                eprintln!("[audio] stream warning (buffer overload, continuing): {err}");
                last_xrun_log = Some(Instant::now());
            }
        })
        .open_stream()
        .map_err(failed)?;
    sink.log_on_drop(false);
    let (channels, rate) = (sink.config().channel_count(), sink.config().sample_rate());
    if rate.get() != engine.output_rate() {
        return Err(format!("อุปกรณ์เสียงเปลี่ยนไปใช้ {rate} Hz"));
    }
    let frames = match buffer {
        BufferSize::Fixed(frames) => frames,
        BufferSize::Default => FALLBACK_BLOCK_FRAMES,
    };
    sink.mixer().add(EngineSource {
        consumer: AudioConsumer::new(engine.new_output_receiver(), f64::from(rate.get())),
        snap: engine.snap.clone(),
        block: vec![0.0; frames as usize * usize::from(channels.get())],
        next: 0,
        filled: false,
        channels,
        rate,
    });
    Ok(sink)
}

/// rodio's errors keep what went wrong in their source.
fn with_cause(e: &dyn std::error::Error) -> String {
    match e.source() {
        Some(cause) => format!("{e}: {cause}"),
        None => e.to_string(),
    }
}

/// The engine's sound as an endless rodio source: silence while nothing plays.
/// Takes it one device buffer at a time, which also keeps the position right.
struct EngineSource {
    consumer: AudioConsumer,
    snap: Arc<SnapshotShared>,
    block: Vec<f32>,
    next: usize,
    filled: bool,
    channels: ChannelCount,
    rate: SampleRate,
}

impl Iterator for EngineSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if !self.filled || self.next == self.block.len() {
            let channels = usize::from(self.channels.get());
            self.consumer
                .fill_f32(&mut self.block, channels, &self.snap);
            (self.next, self.filled) = (0, true);
        }
        self.next += 1;
        Some(self.block[self.next - 1])
    }
}

impl Source for EngineSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::sine;
    use super::*;

    #[test]
    fn the_source_never_ends_and_plays_what_is_loaded() {
        let rate = 44_100;
        let engine = EngineHandle::new(rate, true);
        let mut source = EngineSource {
            consumer: AudioConsumer::new(engine.new_output_receiver(), f64::from(rate)),
            snap: engine.snap.clone(),
            block: vec![0.0; 512 * 2],
            next: 0,
            filled: false,
            channels: ChannelCount::new(2).unwrap(),
            rate: SampleRate::new(rate).unwrap(),
        };
        assert!(source.by_ref().take(5000).all(|s| s == 0.0));
        engine.load_pcm(sine(rate, 0.3)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut peak = 0.0f32;
        while !engine.snapshot().ended && Instant::now() < deadline {
            peak = source.by_ref().take(1024).fold(peak, |p, s| p.max(s.abs()));
            thread::sleep(Duration::from_millis(1));
        }
        assert!(peak > 0.05 && engine.snapshot().ended);
        assert!(source.next().is_some());
    }
}
