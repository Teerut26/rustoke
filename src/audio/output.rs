//! Sound output: the device the user picked or the system's default through
//! rodio, or silence in real time while there is no device.
//!
//! A thread of its own opens and closes the devices, because that can take a
//! while. All of them take the sound from the same consumer, so that a song goes
//! on where it was when the device changes.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rodio::cpal::traits::{DeviceTrait, HostTrait};
use rodio::cpal::{self, BufferSize, ErrorKind, SupportedBufferSize};
use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};

use super::consumer::AudioConsumer;
use super::engine::EngineHandle;
use super::resample::BlockResampler;
use super::snapshot::SnapshotShared;

/// Device buffer size. The real-time callback only copies pre-rendered chunks,
/// so a moderate period keeps latency + position updates responsive while still
/// giving the OS enough deadline slack.
const PREFERRED_BUFFER_FRAMES: u32 = 2048;
/// Taken at a time when the device chooses its own buffer size.
const FALLBACK_BLOCK_FRAMES: u32 = 512;
const XRUN_LOG_INTERVAL: Duration = Duration::from_secs(2);
const NULL_AUDIO_RATE: u32 = 44_100;
const NULL_AUDIO_PERIOD: Duration = Duration::from_millis(20);
/// Songs are prepared at this rate when the first device has less than CD
/// quality, like a Bluetooth headset during a call: a better one may follow.
const GOOD_RATE: u32 = 48_000;
const LOWEST_GOOD_RATE: u32 = 44_100;
/// How often to look for devices that came, went or became the default.
const LOOK_INTERVAL: Duration = Duration::from_millis(1500);
/// The list of devices is on screen if it was asked for this recently.
const WATCH_LINGER: Duration = Duration::from_secs(4);
/// A device that stops sooner than this after it was opened is not working.
const STEADY_AFTER: Duration = Duration::from_secs(5);
const LONGEST_RETRY_WAIT: Duration = Duration::from_secs(30);

/// A device that sound can be sent to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputDevice {
    /// The same every time the program runs.
    pub id: String,
    pub name: String,
}

/// Where the sound goes, for the settings to show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutputStatus {
    /// Devices connected now.
    pub devices: Vec<OutputDevice>,
    /// The device the user picked; `None` follows the system.
    pub chosen: Option<OutputDevice>,
    /// Name of the device playing now; `None` when there is none.
    pub active: Option<String>,
    /// The picked device is missing, so another one plays until it is back.
    pub fallback: bool,
}

/// Keeps the output (device stream or null-audio thread) alive.
pub struct AudioHost {
    published: Arc<Mutex<Published>>,
    backend: Backend,
}

/// What the output thread tells the others. Never locked during a device call.
#[derive(Default)]
struct Published {
    status: OutputStatus,
    null: bool,
    info: String,
    /// When the list of devices was last on screen.
    watched: Option<Instant>,
}

enum Backend {
    Thread {
        messages: Sender<Message>,
        thread: Option<JoinHandle<()>>,
    },
    /// Silent for the whole run.
    Null { _output: NullOutput },
}

enum Message {
    Choose(Option<OutputDevice>),
    /// Something may have changed: look at the devices now.
    Look,
    /// The stream with this number does not play any more.
    Failed(u64),
    Stop,
}

impl AudioHost {
    pub fn status(&self) -> OutputStatus {
        locked(&self.published).status.clone()
    }

    /// Send the sound to this device from now on; `None` follows the system.
    pub fn choose(&self, device: Option<OutputDevice>) {
        {
            let status = &mut locked(&self.published).status;
            status.chosen = device.clone();
            // Not known before it was tried.
            status.fallback = false;
        }
        self.send(Message::Choose(device));
    }

    /// Keep the list of devices current. Called on every frame that shows it.
    pub fn watch(&self) {
        let before = locked(&self.published).watched.replace(Instant::now());
        if before.is_none_or(|t| t.elapsed() >= WATCH_LINGER) {
            self.send(Message::Look);
        }
    }

    pub fn is_null(&self) -> bool {
        locked(&self.published).null
    }

    /// The output in words, for the log.
    pub fn info(&self) -> String {
        locked(&self.published).info.clone()
    }

    fn send(&self, message: Message) {
        if let Backend::Thread { messages, .. } = &self.backend {
            let _ = messages.send(message);
        }
    }
}

impl Drop for AudioHost {
    fn drop(&mut self) {
        self.send(Message::Stop);
        if let Backend::Thread { thread, .. } = &mut self.backend
            && let Some(thread) = thread.take()
        {
            let _ = thread.join();
        }
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Initialize the audio output. Plays silence in real time while no audio device
/// is usable (or always with RUSTOKE_NULL_AUDIO=1), so the queue still advances.
pub fn init_audio(chosen: Option<OutputDevice>) -> (EngineHandle, AudioHost) {
    let force_null =
        std::env::var("RUSTOKE_NULL_AUDIO").is_ok_and(|v| matches!(v.trim(), "1" | "true" | "yes"));
    if force_null {
        return init_null_audio(None);
    }
    init_device_audio(chosen).unwrap_or_else(|reason| {
        eprintln!("[audio] {reason}");
        init_null_audio(Some(reason))
    })
}

/// Silence for the whole run, without ever touching a device.
pub(crate) fn init_null_audio(reason: Option<String>) -> (EngineHandle, AudioHost) {
    let engine = EngineHandle::new(NULL_AUDIO_RATE, true);
    let output = NullOutput::start(Feed::new(&engine), NULL_AUDIO_RATE);
    let host = AudioHost {
        published: Arc::new(Mutex::new(Published {
            null: true,
            info: null_info(reason.as_deref()),
            ..Published::default()
        })),
        backend: Backend::Null { _output: output },
    };
    (engine, host)
}

fn null_info(reason: Option<&str>) -> String {
    let info = "โหมดทดสอบเสียง (Null audio)";
    match reason {
        Some(reason) => format!("{info} — {reason}"),
        None => info.to_string(),
    }
}

/// Start the output thread and wait until its first output is open.
fn init_device_audio(chosen: Option<OutputDevice>) -> Result<(EngineHandle, AudioHost), String> {
    let published = Arc::new(Mutex::new(Published::default()));
    locked(&published).status.chosen = chosen.clone();
    let (messages, inbox) = mpsc::channel();
    let (ready_tx, ready) = mpsc::channel();
    let thread = {
        let (published, messages) = (published.clone(), messages.clone());
        thread::Builder::new()
            .name("rustoke-output".to_string())
            .spawn(move || {
                let (engine, mut switcher) = Switcher::new(chosen, published, messages);
                switcher.settle();
                switcher.publish();
                let _ = ready_tx.send(engine);
                switcher.run(&inbox);
            })
            .map_err(|e| format!("เริ่มระบบเสียงไม่สำเร็จ: {e}"))?
    };
    let engine = ready
        .recv()
        .map_err(|_| "ระบบเสียงหยุดทำงานตั้งแต่เริ่ม".to_string())?;
    let backend = Backend::Thread {
        messages,
        thread: Some(thread),
    };
    Ok((engine, AudioHost { published, backend }))
}

/// Songs are prepared at one rate for the whole run; other devices get their
/// sound converted from it.
fn session_rate(first_device: Option<u32>) -> u32 {
    match first_device {
        Some(rate) if rate < LOWEST_GOOD_RATE => GOOD_RATE,
        Some(rate) => rate,
        None => NULL_AUDIO_RATE,
    }
}

/// Where the sound goes, or should go.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Route {
    /// The device the user picked, by id.
    Chosen(String),
    /// The default of the system, by id.
    System(String),
    /// Silence, for lack of a device.
    Null,
}

/// A device that could play.
struct Candidate {
    id: String,
    /// It is there and has not just failed.
    ready: bool,
}

/// Which output to open instead of the one playing now; `None` keeps that one.
fn next_route(
    playing: Option<&Route>,
    chosen: Option<Candidate>,
    default: Option<Candidate>,
) -> Option<Route> {
    let wanted = match (chosen, default) {
        (Some(chosen), _) if chosen.ready => Route::Chosen(chosen.id),
        (_, Some(default)) if default.ready => Route::System(default.id),
        // It may play on even if the system names no default for a moment.
        _ if matches!(playing, Some(Route::System(_))) => return None,
        _ => Route::Null,
    };
    (playing != Some(&wanted)).then_some(wanted)
}

/// Keeps a device that does not work from being opened over and over.
#[derive(Default)]
struct Retry {
    id: String,
    failures: u32,
    not_before: Option<Instant>,
}

impl Retry {
    fn is_due(&self, id: &str, now: Instant) -> bool {
        self.id != id || self.not_before.is_none_or(|t| now >= t)
    }

    fn open_failed(&mut self, id: &str, now: Instant) {
        self.count(id);
        self.not_before = Some(now + retry_wait(self.failures));
    }

    /// The first time it is opened again at once: a stream also stops when the
    /// settings of its device change.
    fn stream_failed(&mut self, id: &str, now: Instant, played: Duration) {
        if played >= STEADY_AFTER {
            *self = Self::default();
            return;
        }
        self.count(id);
        self.not_before = Some(now + retry_wait(self.failures - 1));
    }

    fn count(&mut self, id: &str) {
        if self.id != id {
            *self = Self {
                id: id.to_string(),
                ..Self::default()
            };
        }
        self.failures += 1;
    }
}

fn retry_wait(failures: u32) -> Duration {
    match failures {
        0 => Duration::ZERO,
        n => Duration::from_secs(1 << (n - 1).min(8)).min(LONGEST_RETRY_WAIT),
    }
}

/// Devices for the user to pick from: each once, those with the same name
/// numbered. The one that plays is always there, though the system may hide a
/// device that is in use.
fn device_list(found: &[OutputDevice], playing: Option<&OutputDevice>) -> Vec<OutputDevice> {
    let mut unique: Vec<&OutputDevice> = Vec::new();
    for device in found.iter().chain(playing) {
        if unique.iter().all(|known| known.id != device.id) {
            unique.push(device);
        }
    }
    let numbered = unique.iter().enumerate().map(|(i, device)| {
        let same = unique[..i].iter().filter(|d| d.name == device.name).count();
        let name = match same {
            0 => device.name.clone(),
            n => format!("{} ({})", device.name, n + 1),
        };
        OutputDevice {
            id: device.id.clone(),
            name,
        }
    });
    numbered.collect()
}

/// Owns the output on the output thread and moves the sound between devices.
struct Switcher {
    host: cpal::Host,
    feed: Feed,
    engine_rate: u32,
    published: Arc<Mutex<Published>>,
    /// For the streams to report that they stopped.
    messages: Sender<Message>,
    chosen: Option<OutputDevice>,
    /// The user has just picked it, so an interruption is expected.
    just_chosen: bool,
    playing: Option<Playing>,
    /// Number of the last stream, to tell its errors from those of older ones.
    stream: u64,
    chosen_retry: Retry,
    system_retry: Retry,
    /// Why the last device could not be opened.
    error: Option<String>,
    found: Vec<OutputDevice>,
}

struct Playing {
    route: Route,
    /// `None` for silence.
    device: Option<OutputDevice>,
    info: String,
    since: Instant,
    _output: Output,
}

enum Output {
    Device { _sink: MixerDeviceSink },
    Null { _thread: NullOutput },
}

impl Switcher {
    fn new(
        chosen: Option<OutputDevice>,
        published: Arc<Mutex<Published>>,
        messages: Sender<Message>,
    ) -> (EngineHandle, Self) {
        let host = cpal::default_host();
        let rate = |device: cpal::Device| Some(device.default_output_config().ok()?.sample_rate());
        let first_rate = chosen
            .as_ref()
            .and_then(|chosen| find_device(&host, &chosen.id))
            .and_then(rate)
            .or_else(|| host.default_output_device().and_then(rate));
        let engine_rate = session_rate(first_rate);
        let engine = EngineHandle::new(engine_rate, false);
        let switcher = Self {
            host,
            feed: Feed::new(&engine),
            engine_rate,
            published,
            messages,
            chosen,
            just_chosen: true,
            playing: None,
            stream: 0,
            chosen_retry: Retry::default(),
            system_retry: Retry::default(),
            error: None,
            found: Vec::new(),
        };
        (engine, switcher)
    }

    fn run(&mut self, inbox: &Receiver<Message>) {
        loop {
            let first = match inbox.recv_timeout(LOOK_INTERVAL) {
                Ok(message) => Some(message),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            // Of several choices only the last one matters.
            for message in first.into_iter().chain(inbox.try_iter()) {
                match message {
                    Message::Choose(device) => {
                        self.chosen = device;
                        self.chosen_retry = Retry::default();
                        self.just_chosen = true;
                    }
                    Message::Look => {}
                    Message::Failed(stream) => self.stream_failed(stream),
                    Message::Stop => return,
                }
            }
            self.settle();
            let watched = locked(&self.published).watched;
            if watched.is_some_and(|t| t.elapsed() < WATCH_LINGER) {
                self.list_devices();
            }
            self.publish();
        }
    }

    fn stream_failed(&mut self, stream: u64) {
        if stream != self.stream {
            return; // Replaced in the meantime.
        }
        let Some(playing) = self.playing.take() else {
            return;
        };
        let played = playing.since.elapsed();
        match &playing.route {
            Route::Chosen(id) => self.chosen_retry.stream_failed(id, Instant::now(), played),
            Route::System(id) => self.system_retry.stream_failed(id, Instant::now(), played),
            Route::Null => {}
        }
    }

    /// Open other outputs until the best one that works is playing.
    fn settle(&mut self) {
        while let Some(route) = self.next_route() {
            self.switch(route);
        }
        self.just_chosen = false;
    }

    fn next_route(&mut self) -> Option<Route> {
        let chosen = self.chosen.as_ref().map(|chosen| chosen.id.clone());
        let route = self.playing.as_ref().map(|playing| playing.route.clone());
        // While its stream plays, a device is there, whatever the system lists.
        if let (Some(Route::Chosen(id)), Some(chosen)) = (&route, &chosen)
            && id == chosen
        {
            return None;
        }
        let chosen = chosen.map(|id| Candidate {
            ready: self.chosen_is_ready(&id, route.as_ref()),
            id,
        });
        let default = self.host.default_output_device();
        let default = default.and_then(|device| {
            let id = device.id().ok()?.to_string();
            Some(Candidate {
                ready: self.system_retry.is_due(&id, Instant::now()),
                id,
            })
        });
        next_route(route.as_ref(), chosen, default)
    }

    fn chosen_is_ready(&mut self, id: &str, playing: Option<&Route>) -> bool {
        let Some(device) = find_device(&self.host, id) else {
            // Try at once when it is back.
            self.chosen_retry = Retry::default();
            return false;
        };
        if !self.chosen_retry.is_due(id, Instant::now()) {
            return false;
        }
        // Do not interrupt the song for a device that is not usable yet.
        let interrupts = matches!(playing, Some(Route::System(_))) && !self.just_chosen;
        !interrupts || device.default_output_config().is_ok()
    }

    fn switch(&mut self, route: Route) {
        // Some devices cannot be opened twice. Silence can go on until then.
        if !matches!(&self.playing, Some(playing) if playing.route == Route::Null) {
            self.playing = None;
        }
        let device = match &route {
            Route::Chosen(id) => find_device(&self.host, id),
            Route::System(_) => self.host.default_output_device(),
            Route::Null => {
                self.playing = Some(Playing {
                    route,
                    device: None,
                    info: null_info(self.error.as_deref()),
                    since: Instant::now(),
                    _output: Output::Null {
                        _thread: NullOutput::start(self.feed.clone(), self.engine_rate),
                    },
                });
                return;
            }
        };
        let opened = device
            .ok_or_else(|| "ไม่พบอุปกรณ์ส่งเสียงออก".to_string())
            .and_then(|device| self.open(&route, &device));
        match opened {
            Ok(playing) => {
                if self.stream > 1 {
                    eprintln!("[audio] {}", playing.info);
                }
                self.playing = Some(playing);
                self.error = None;
            }
            Err(error) => {
                if self.error.as_ref() != Some(&error) {
                    eprintln!("[audio] {error}");
                }
                self.error = Some(error);
                match &route {
                    Route::Chosen(id) => self.chosen_retry.open_failed(id, Instant::now()),
                    Route::System(id) => self.system_retry.open_failed(id, Instant::now()),
                    Route::Null => {}
                }
            }
        }
    }

    fn open(&mut self, route: &Route, device: &cpal::Device) -> Result<Playing, String> {
        self.stream += 1;
        let supported = device
            .default_output_config()
            .map_err(|e| format!("อ่านค่าอุปกรณ์เสียงไม่สำเร็จ: {e}"))?;
        let open = |buffer| self.open_sink(device.clone(), buffer);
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
        let name = device_name(device);
        let config = sink.config();
        let info = format!(
            "{name} — {} Hz, {} ch",
            config.sample_rate(),
            config.channel_count()
        );
        let (Route::Chosen(id) | Route::System(id)) = route else {
            return Err("ไม่พบอุปกรณ์ส่งเสียงออก".to_string());
        };
        Ok(Playing {
            route: route.clone(),
            device: Some(OutputDevice {
                id: id.clone(),
                name,
            }),
            info,
            since: Instant::now(),
            _output: Output::Device { _sink: sink },
        })
    }

    /// Open the device with rodio and play the engine's sound on it.
    fn open_sink(
        &self,
        device: cpal::Device,
        buffer: BufferSize,
    ) -> Result<MixerDeviceSink, String> {
        let failed = |e| format!("เปิดอุปกรณ์เสียงไม่สำเร็จ: {}", with_cause(&e));
        let (messages, stream) = (self.messages.clone(), self.stream);
        let mut last_xrun_log = None::<Instant>;
        let mut sink = DeviceSinkBuilder::from_device(device)
            .map_err(failed)?
            .with_buffer_size(buffer)
            .with_error_callback(move |err: cpal::Error| match err.kind() {
                // Buffer underrun/overrun is usually a transient CPU spike
                // (e.g. while vocals are separated). Rate-limit the log
                // and never surface it as a device failure.
                ErrorKind::Xrun => {
                    if last_xrun_log.is_none_or(|t| t.elapsed() >= XRUN_LOG_INTERVAL) {
                        eprintln!("[audio] stream warning (buffer overload, continuing): {err}");
                        last_xrun_log = Some(Instant::now());
                    }
                }
                ErrorKind::RealtimeDenied => {}
                // It plays on, on the new default device.
                ErrorKind::DeviceChanged => {
                    let _ = messages.send(Message::Look);
                }
                _ => {
                    eprintln!("[audio] stream error: {err}");
                    let _ = messages.send(Message::Failed(stream));
                }
            })
            .open_stream()
            .map_err(failed)?;
        sink.log_on_drop(false);
        let (channels, rate) = (sink.config().channel_count(), sink.config().sample_rate());
        let frames = match buffer {
            BufferSize::Fixed(frames) => frames,
            BufferSize::Default => FALLBACK_BLOCK_FRAMES,
        };
        sink.mixer().add(EngineSource::new(
            self.feed.clone(),
            self.engine_rate,
            frames as usize,
            channels,
            rate,
        )?);
        Ok(sink)
    }

    fn list_devices(&mut self) {
        // Keep the last list if the system cannot tell right now.
        if let Ok(devices) = self.host.output_devices() {
            self.found = devices
                .filter_map(|device| {
                    Some(OutputDevice {
                        id: device.id().ok()?.to_string(),
                        name: device_name(&device),
                    })
                })
                .collect();
        }
    }

    fn publish(&self) {
        let playing = self.playing.as_ref();
        let device = playing.and_then(|playing| playing.device.as_ref());
        let devices = device_list(&self.found, device);
        let active = device.and_then(|device| devices.iter().find(|d| d.id == device.id));
        let active = active.map(|device| device.name.clone());
        let null = device.is_none();
        self.feed.snap.set_null_output(null);
        self.feed
            .snap
            .set_device_error(self.error.clone().filter(|_| null));

        let mut published = locked(&self.published);
        published.null = null;
        published.info = playing.map(|p| p.info.clone()).unwrap_or_default();
        published.status.devices = devices;
        published.status.active = active;
        published.status.fallback = self.chosen.is_some()
            && !matches!(playing, Some(playing) if matches!(playing.route, Route::Chosen(_)));
    }
}

fn find_device(host: &cpal::Host, id: &str) -> Option<cpal::Device> {
    host.device_by_id(&id.parse().ok()?)
}

fn device_name(device: &cpal::Device) -> String {
    device.description().map_or_else(
        |_| "audio output".to_string(),
        |description| description.name().to_string(),
    )
}

/// rodio's errors keep what went wrong in their source.
fn with_cause(e: &dyn std::error::Error) -> String {
    match e.source() {
        Some(cause) => format!("{e}: {cause}"),
        None => e.to_string(),
    }
}

/// The engine's sound, handed from one output to the next. There is one consumer
/// for the whole run: a new one would start the song over.
#[derive(Clone)]
struct Feed {
    consumer: Arc<Mutex<AudioConsumer>>,
    snap: Arc<SnapshotShared>,
}

impl Feed {
    fn new(engine: &EngineHandle) -> Self {
        let rate = f64::from(engine.output_rate());
        let consumer = AudioConsumer::new(engine.new_output_receiver(), rate);
        Self {
            consumer: Arc::new(Mutex::new(consumer)),
            snap: engine.snap.clone(),
        }
    }

    /// Never waits: the lock is only taken while one output replaces another.
    fn fill(&self, out: &mut [f32], channels: usize) {
        match self.consumer.try_lock() {
            Ok(mut consumer) => consumer.fill_f32(out, channels, &self.snap),
            Err(_) => out.fill(0.0),
        }
    }
}

/// Takes the sound in real time without playing it.
struct NullOutput {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl NullOutput {
    fn start(feed: Feed, rate: u32) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let thread = thread::Builder::new()
            .name("rustoke-null-audio".to_string())
            .spawn(move || {
                let frames = (f64::from(rate) * NULL_AUDIO_PERIOD.as_secs_f64()) as usize;
                let mut buf = vec![0.0f32; frames];
                let period = Duration::from_secs_f64(frames as f64 / f64::from(rate));
                let mut next = Instant::now();
                while !stop_thread.load(Ordering::Relaxed) {
                    feed.fill(&mut buf, 1);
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
        Self {
            stop,
            thread: Some(thread),
        }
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

/// The engine's sound as an endless rodio source: silence while nothing plays.
/// Takes it one device buffer at a time, which also keeps the position right.
struct EngineSource {
    feed: Feed,
    /// Only for a device with another rate than the engine.
    resampler: Option<BlockResampler>,
    block: Vec<f32>,
    next: usize,
    channels: ChannelCount,
    rate: SampleRate,
}

impl EngineSource {
    fn new(
        feed: Feed,
        engine_rate: u32,
        frames: usize,
        channels: ChannelCount,
        rate: SampleRate,
    ) -> Result<Self, String> {
        let width = usize::from(channels.get());
        // Only the first two channels have sound.
        let resampler = (rate.get() != engine_rate)
            .then(|| BlockResampler::new(engine_rate, rate.get(), frames, width.min(2)))
            .transpose()?;
        let block = vec![0.0; frames * width];
        Ok(Self {
            feed,
            resampler,
            next: block.len(),
            block,
            channels,
            rate,
        })
    }

    fn fill_block(&mut self) {
        let channels = usize::from(self.channels.get());
        let Some(resampler) = &mut self.resampler else {
            self.feed.fill(&mut self.block, channels);
            return;
        };
        let width = channels.min(2);
        let sound = resampler.next_block(|input| self.feed.fill(input, width));
        let frames = self.block.chunks_exact_mut(channels);
        for (out, frame) in frames.zip(sound.chunks_exact(width)) {
            for (out, sample) in out.iter_mut().zip(frame) {
                // The filter can overshoot at full volume.
                *out = sample.clamp(-1.0, 1.0);
            }
        }
    }
}

impl Iterator for EngineSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.next == self.block.len() {
            self.fill_block();
            self.next = 0;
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

    fn source(feed: &Feed, engine_rate: u32, rate: u32, channels: u16) -> EngineSource {
        let channels = ChannelCount::new(channels).unwrap();
        let rate = SampleRate::new(rate).unwrap();
        EngineSource::new(feed.clone(), engine_rate, 512, channels, rate).unwrap()
    }

    #[test]
    fn the_source_never_ends_and_plays_what_is_loaded() {
        for device_rate in [44_100, 48_000] {
            let engine = EngineHandle::new(44_100, true);
            let mut source = source(&Feed::new(&engine), 44_100, device_rate, 2);
            assert!(source.by_ref().take(5000).all(|s| s == 0.0));
            engine.load_pcm(sine(44_100, 0.3)).unwrap();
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

    #[test]
    fn the_song_goes_on_where_it_was_on_the_next_output() {
        let engine = EngineHandle::new(44_100, true);
        let feed = Feed::new(&engine);
        engine.load_pcm(sine(44_100, 20.0)).unwrap();
        engine.seek(5.0);
        // Exact while paused: readers do not estimate it then.
        let position = |source: &mut EngineSource| {
            engine.pause();
            let two_blocks = source.block.len() * 2;
            let _ = source.by_ref().take(two_blocks).count();
            let position = engine.snapshot().position_secs;
            engine.toggle_play();
            position
        };
        let mut last = 5.0;
        for (rate, channels) in [(44_100, 2), (48_000, 1), (16_000, 6), (96_000, 2)] {
            let mut source = source(&feed, 44_100, rate, channels);
            let start = position(&mut source);
            assert!((start - last).abs() < 1e-6, "{rate}: {last} {start}");
            // As much as a device would take in half a second.
            let block = source.block.len();
            for _ in 0..rate as usize / 2 / 512 {
                let _ = source.by_ref().take(block).count();
                thread::sleep(Duration::from_millis(2));
            }
            last = position(&mut source);
            assert!(last > start + 0.2 && last < start + 0.55, "{start} {last}");
        }
    }

    #[test]
    fn a_busy_consumer_is_silence_instead_of_a_wait() {
        let engine = EngineHandle::new(44_100, true);
        let feed = Feed::new(&engine);
        let _held = feed.consumer.lock().unwrap();
        let mut out = [1.0; 8];
        feed.fill(&mut out, 2);
        assert_eq!(out, [0.0; 8]);
    }

    #[test]
    fn plays_on_the_best_device_there_is() {
        let device = |id: &str, ready| {
            Some(Candidate {
                id: id.to_string(),
                ready,
            })
        };
        let chosen = |id: &str| Route::Chosen(id.to_string());
        let system = |id: &str| Route::System(id.to_string());

        // At the start.
        assert_eq!(next_route(None, None, device("a", true)), Some(system("a")));
        assert_eq!(
            next_route(None, device("b", true), device("a", true)),
            Some(chosen("b"))
        );
        assert_eq!(next_route(None, None, None), Some(Route::Null));

        // The chosen one is gone or does not open, and comes back later.
        let missing = next_route(None, device("b", false), device("a", true));
        assert_eq!(missing, Some(system("a")));
        let playing = system("a");
        let next = |chosen, default| next_route(Some(&playing), chosen, default);
        assert_eq!(next(device("b", false), device("a", true)), None);
        assert_eq!(
            next(device("b", true), device("a", true)),
            Some(chosen("b"))
        );

        // The system has another default, or does not tell, or it does not work.
        assert_eq!(next(None, device("c", true)), Some(system("c")));
        assert_eq!(next(None, None), None);
        assert_eq!(next(None, device("c", false)), None);

        // Back to following the system, even if it is the same device.
        let playing = chosen("a");
        assert_eq!(
            next_route(Some(&playing), None, device("a", true)),
            Some(system("a"))
        );
        assert_eq!(next_route(Some(&playing), None, None), Some(Route::Null));

        // Silence until any device works.
        let next = |chosen, default| next_route(Some(&Route::Null), chosen, default);
        assert_eq!(next(device("b", false), device("a", false)), None);
        assert_eq!(
            next(device("b", false), device("a", true)),
            Some(system("a"))
        );
        assert_eq!(next(device("b", true), None), Some(chosen("b")));
    }

    #[test]
    fn a_broken_device_is_tried_less_and_less_often() {
        let now = Instant::now();
        let secs = Duration::from_secs;
        let mut retry = Retry::default();
        assert!(retry.is_due("a", now));
        retry.open_failed("a", now);
        assert!(!retry.is_due("a", now) && retry.is_due("a", now + secs(1)));
        assert!(retry.is_due("b", now));
        for _ in 0..40 {
            retry.open_failed("a", now);
        }
        assert!(!retry.is_due("a", now + secs(29)));
        assert!(retry.is_due("a", now + LONGEST_RETRY_WAIT));

        // Playing for a while clears it; stopping early counts, from the second time.
        retry.stream_failed("a", now, secs(60));
        assert!(retry.is_due("a", now));
        retry.stream_failed("a", now, secs(1));
        assert!(retry.is_due("a", now));
        retry.stream_failed("a", now, secs(1));
        assert!(!retry.is_due("a", now));
    }

    #[test]
    fn the_list_has_every_device_once_and_tells_them_apart() {
        let device = |id: &str, name: &str| OutputDevice {
            id: id.to_string(),
            name: name.to_string(),
        };
        let found = [
            device("1", "USB"),
            device("2", "HDMI"),
            device("1", "USB"),
            device("3", "USB"),
        ];
        let listed = [
            device("1", "USB"),
            device("2", "HDMI"),
            device("3", "USB (2)"),
        ];
        assert_eq!(device_list(&found, Some(&found[3])), listed);
        assert_eq!(device_list(&found[..2], Some(&found[3])), listed);
        assert_eq!(device_list(&[], None), []);
    }

    #[test]
    fn a_poor_first_device_does_not_lower_the_quality_for_all() {
        assert_eq!(session_rate(Some(16_000)), 48_000);
        assert_eq!(session_rate(Some(44_100)), 44_100);
        assert_eq!(session_rate(Some(96_000)), 96_000);
        assert_eq!(session_rate(None), NULL_AUDIO_RATE);
    }

    #[test]
    fn a_silent_host_remembers_the_choice() {
        let (engine, host) = init_null_audio(None);
        let device = OutputDevice {
            id: "x".to_string(),
            name: "X".to_string(),
        };
        host.watch();
        host.choose(Some(device.clone()));
        assert_eq!(host.status().chosen, Some(device));
        assert!(host.is_null() && engine.snapshot().null_output);
    }

    /// Plays only silence, on every output of this computer in turn.
    #[test]
    #[ignore = "opens the real audio devices"]
    fn live_switching_between_devices() {
        let (engine, host) = init_device_audio(None).unwrap();
        println!("engine {} Hz, {}", engine.output_rate(), host.info());
        let rate = engine.output_rate() as usize;
        engine.load_pcm(vec![[0.0; 2]; rate * 120]).unwrap();
        host.watch();
        thread::sleep(Duration::from_secs(2));
        println!("{:#?}", host.status());
        assert!(!host.is_null());

        let mut last = engine.snapshot().position_secs;
        let mut try_device = |device: Option<OutputDevice>| {
            let started = Instant::now();
            host.choose(device.clone());
            let took = started.elapsed();
            thread::sleep(Duration::from_secs(2));
            let (status, position) = (host.status(), engine.snapshot().position_secs);
            println!(
                "{:?} -> {}, fallback {}, position {last:.2} -> {position:.2} s, choose() {took:?}",
                device.map(|d| d.name),
                host.info(),
                status.fallback,
            );
            assert!(took < Duration::from_millis(5));
            assert!(position > last + 0.5 && position < last + 2.5);
            last = engine.snapshot().position_secs;
            status
        };
        try_device(None);
        for device in host.status().devices {
            let status = try_device(Some(device.clone()));
            assert!(status.fallback || status.active == Some(device.name));
        }
        // A device that is not connected.
        let gone = OutputDevice {
            id: "coreaudio:gone".to_string(),
            name: "Gone".to_string(),
        };
        assert!(try_device(Some(gone)).fallback);
        assert!(!try_device(None).fallback);
        let started = Instant::now();
        drop(host);
        println!("closed in {:?}", started.elapsed());
    }
}
