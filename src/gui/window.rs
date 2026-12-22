//! Opens the desktop window: on wgpu when the graphics card supports it, else
//! on OpenGL.

use std::sync::Arc;

use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew};
use eframe::{NativeOptions, Renderer, egui, wgpu};

use super::RustokeApp;
use crate::audio::AudioHost;
use crate::state::Shared;

/// Set to `glow` or `wgpu` to force a renderer.
const RENDERER_ENV: &str = "RUSTOKE_RENDERER";

/// Run the window until the user closes it.
pub fn run(shared: Arc<Shared>, audio_host: AudioHost) -> eframe::Result {
    let forced = std::env::var(RENDERER_ENV)
        .ok()
        .and_then(|name| name.trim().parse::<Renderer>().ok());
    // Taken once the window exists, so a renderer that fails earlier can be replaced.
    let mut audio_host = Some(audio_host);
    if forced != Some(Renderer::Glow) {
        let result = open(Renderer::Wgpu, &shared, &mut audio_host);
        match result {
            Err(error) if audio_host.is_some() && forced.is_none() => {
                eprintln!("[gui] ใช้ wgpu ไม่ได้ ({error}) — เปลี่ยนไปใช้ OpenGL");
            }
            result => return result,
        }
    }
    open(Renderer::Glow, &shared, &mut audio_host)
}

fn open(
    renderer: Renderer,
    shared: &Arc<Shared>,
    audio_host: &mut Option<AudioHost>,
) -> eframe::Result {
    let mut options = NativeOptions {
        renderer,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 840.0])
            .with_min_inner_size([1020.0, 700.0])
            .with_title("Rustoke — คาราโอเกะ")
            // Matches packaging/rustoke.desktop so Linux docks show the right icon.
            .with_app_id("rustoke")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon-256.png"))
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };
    options.wgpu_options.wgpu_setup = WgpuSetup::CreateNew(WgpuSetupCreateNew {
        native_adapter_selector: Some(Arc::new(pick_adapter)),
        ..WgpuSetupCreateNew::without_display_handle()
    });
    eframe::run_native(
        "Rustoke",
        options,
        Box::new(|cc| {
            let audio_host = audio_host.take().ok_or("window opened twice")?;
            Ok(Box::new(RustokeApp::new(cc, shared.clone(), audio_host)))
        }),
    )
}

/// The least power-hungry graphics card that can draw to the window. Software
/// renderers are refused: OpenGL is the better choice on such machines.
fn pick_adapter(
    adapters: &[wgpu::Adapter],
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, String> {
    let adapter = adapters
        .iter()
        .filter(|adapter| surface.is_none_or(|s| adapter.is_surface_supported(s)))
        .filter_map(|adapter| Some((rank(adapter.get_info().device_type)?, adapter)))
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, adapter)| adapter.clone())
        .ok_or("ไม่พบการ์ดจอที่รองรับ")?;
    let info = adapter.get_info();
    eprintln!("[gui] แสดงผลด้วย wgpu: {} ({})", info.name, info.backend);
    Ok(adapter)
}

fn rank(device_type: wgpu::DeviceType) -> Option<u8> {
    match device_type {
        wgpu::DeviceType::IntegratedGpu => Some(0),
        wgpu::DeviceType::DiscreteGpu => Some(1),
        wgpu::DeviceType::VirtualGpu => Some(2),
        wgpu::DeviceType::Other => Some(3),
        wgpu::DeviceType::Cpu => None,
    }
}
