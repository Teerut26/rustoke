//! The microphone that hears the singer: the one picked in the settings, or the
//! computer's own.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rodio::cpal::{
    self, DeviceDescription, DeviceType, ErrorKind, FromSample, I24, InterfaceType, Sample,
    SampleFormat, SizedSample, StreamConfig, U24,
};

use super::tape::{NOWHERE, Tape, TapeSample};

const OPEN_TIMEOUT: Duration = Duration::from_secs(3);
/// What built-in microphones are called where the system does not say how a
/// device is connected.
const BUILT_IN_NAMES: [&str; 6] = [
    "macbook",
    "imac",
    "built-in",
    "builtin",
    "internal",
    "microphone array",
];

/// A microphone that can be picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicDevice {
    /// The same every time the program runs.
    pub id: String,
    pub name: String,
}

/// The microphones connected now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MicList {
    pub devices: Vec<MicDevice>,
    /// Name of the one used when none is picked.
    pub automatic: Option<String>,
}

impl MicList {
    /// Ask the system. Can take a while. `None` when it cannot tell right now.
    pub fn look() -> Option<Self> {
        let host = cpal::default_host();
        let devices = host.input_devices().ok()?;
        Some(Self {
            devices: devices
                .filter_map(|device| {
                    Some(MicDevice {
                        id: device.id().ok()?.to_string(),
                        name: device_name(&device),
                    })
                })
                .collect(),
            automatic: automatic_device(&host).map(|device| device_name(&device)),
        })
    }
}

/// An open microphone; closed when dropped. Stays on the thread that opened it.
pub struct Mic {
    pub rate: u32,
    pub name: String,
    tape: Arc<Tape>,
    error: Arc<Mutex<Option<String>>>,
    _stream: cpal::Stream,
}

impl Mic {
    /// Open the picked microphone, or the automatic one if none is picked or the
    /// picked one is not connected.
    pub fn open(picked: Option<&MicDevice>) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = picked
            .and_then(|picked| host.device_by_id(&picked.id.parse().ok()?))
            .or_else(|| automatic_device(&host))
            .ok_or_else(|| "ไม่พบไมโครโฟน".to_string())?;
        let supported = device
            .default_input_config()
            .map_err(|e| format!("อ่านค่าไมโครโฟนไม่สำเร็จ: {e}"))?;
        let config = supported.config();
        let tape = Arc::new(Tape::default());
        let error = Arc::new(Mutex::new(None));
        let open = match supported.sample_format() {
            SampleFormat::I8 => open_stream::<i8>,
            SampleFormat::I16 => open_stream::<i16>,
            SampleFormat::I24 => open_stream::<I24>,
            SampleFormat::I32 => open_stream::<i32>,
            SampleFormat::U8 => open_stream::<u8>,
            SampleFormat::U16 => open_stream::<u16>,
            SampleFormat::U24 => open_stream::<U24>,
            SampleFormat::U32 => open_stream::<u32>,
            SampleFormat::F32 => open_stream::<f32>,
            SampleFormat::F64 => open_stream::<f64>,
            other => return Err(format!("ไม่รองรับรูปแบบเสียงของไมโครโฟน: {other}")),
        };
        let stream = open(&device, config, tape.clone(), error.clone())
            .and_then(|stream| stream.play().map(|()| stream))
            .map_err(|e| match e.kind() {
                ErrorKind::PermissionDenied => "ไม่ได้รับอนุญาตให้ใช้ไมโครโฟน".to_string(),
                _ => format!("เปิดไมโครโฟนไม่สำเร็จ: {e}"),
            })?;
        Ok(Self {
            rate: config.sample_rate,
            name: device_name(&device),
            tape,
            error,
            _stream: stream,
        })
    }

    /// What it hears, in mono. Positions are all `NOWHERE`.
    pub fn tape(&self) -> &Tape {
        &self.tape
    }

    /// Why it stopped working, if it did (unplugged, for example).
    pub fn error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|error| error.clone())
    }
}

/// The microphone that looks most like the computer's own. A Bluetooth headset
/// is often the default one, and opening it would spoil the music it plays.
fn automatic_device(host: &cpal::Host) -> Option<cpal::Device> {
    let built_in = host.input_devices().ok().and_then(|devices| {
        devices
            .filter_map(|device| {
                let id = device
                    .id()
                    .map(|id| id.id().to_string())
                    .unwrap_or_default();
                let likeness = built_in_likeness(&device.description().ok()?, &id);
                (likeness > 0).then_some((likeness, device))
            })
            .max_by_key(|(likeness, _)| *likeness)
    });
    built_in
        .map(|(_, device)| device)
        .or_else(|| host.default_input_device())
}

fn device_name(device: &cpal::Device) -> String {
    device.description().map_or_else(
        |_| "ไมโครโฟน".to_string(),
        |description| description.name().to_string(),
    )
}

/// How surely this is the computer's own microphone; 0 when it does not look so.
fn built_in_likeness(description: &DeviceDescription, id: &str) -> u8 {
    // CoreAudio does not tell the connection, but this id is the same in every
    // language.
    if id.contains("BuiltInMicrophone") {
        return 4;
    }
    match description.interface_type() {
        // Also the line input of the same sound card.
        InterfaceType::BuiltIn if description.device_type() == DeviceType::Microphone => 3,
        InterfaceType::BuiltIn => 2,
        InterfaceType::Unknown | InterfaceType::Pci => {
            let name = description.name().to_lowercase();
            u8::from(BUILT_IN_NAMES.iter().any(|known| name.contains(known)))
        }
        _ => 0,
    }
}

fn open_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    tape: Arc<Tape>,
    error: Arc<Mutex<Option<String>>>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels).max(1);
    device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| tape.write(mono(data, channels)),
        move |e: cpal::Error| {
            // It goes on listening after these.
            if matches!(
                e.kind(),
                ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
            ) {
                return;
            }
            eprintln!("[audio] microphone error: {e}");
            if let Ok(mut slot) = error.lock() {
                *slot = Some(format!("ไมโครโฟนหยุดทำงาน: {e}"));
            }
        },
        Some(OPEN_TIMEOUT),
    )
}

/// The average of all channels.
fn mono<T>(data: &[T], channels: usize) -> impl ExactSizeIterator<Item = TapeSample>
where
    T: Sample,
    f32: FromSample<T>,
{
    data.chunks_exact(channels).map(move |frame| TapeSample {
        sound: frame.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / channels as f32,
        position: NOWHERE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::cpal::DeviceDescriptionBuilder;

    #[test]
    fn channels_are_averaged_and_converted() {
        let sounds = |samples: Vec<TapeSample>| {
            assert!(samples.iter().all(|s| s.position.is_nan()));
            samples.iter().map(|s| s.sound).collect::<Vec<_>>()
        };
        let stereo = [16384i16, 0, -16384, -16384];
        assert_eq!(sounds(mono(&stereo, 2).collect()), [0.25, -0.5]);
        assert_eq!(sounds(mono(&[128u8, 192], 1).collect()), [0.0, 0.5]);
    }

    #[test]
    fn the_built_in_microphone_is_preferred() {
        let likeness = |name: &str, interface, id: &str| {
            let description = DeviceDescriptionBuilder::new(name)
                .interface_type(interface)
                .build();
            built_in_likeness(&description, id)
        };
        let unknown = InterfaceType::Unknown;
        assert_eq!(likeness("AirPods Pro", unknown, "00-11-22:input"), 0);
        assert_eq!(likeness("iPhone Microphone", unknown, "ABCD"), 0);
        assert_eq!(likeness("Internal", InterfaceType::Bluetooth, ""), 0);
        let named = likeness("MacBook Pro Microphone", unknown, "");
        let connected = likeness("Realtek", InterfaceType::BuiltIn, "");
        let identified = likeness("ไมโครโฟน", unknown, "BuiltInMicrophoneDevice");
        assert!(0 < named && named < connected && connected < identified);
    }
}
