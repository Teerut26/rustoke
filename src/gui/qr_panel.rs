//! QR code for the mobile remote: the side panel, and the small card in the top
//! left corner of the stage while a song plays.

use eframe::egui::{
    self, Color32, ColorImage, CornerRadius, FontId, Rect, Sense, TextureHandle, TextureOptions,
    Ui, Vec2, pos2, vec2,
};
use egui_phosphor::regular as icons;

use super::View;
use super::theme::*;
use super::widgets::*;
use crate::config;
use crate::state::ServerDto;
use crate::util::truncate_chars;

const PANEL_QR_SIZE: f32 = 220.0;
const CARD_QR_SIZE: f32 = 150.0;
/// White border required by scanners, in modules.
const QUIET_ZONE: usize = 2;
/// Texture pixels per module, enough to stay sharp on high-DPI screens.
const MODULE_PIXELS: usize = 12;

/// The QR code as a texture, rebuilt only when the link changes.
pub struct QrPanel {
    /// Chosen with the switch above the code; Cloudflare otherwise.
    use_lan: bool,
    cached: Option<(String, Option<TextureHandle>)>,
}

/// What the remote link currently points at.
enum Link<'a> {
    Tunnel(&'a str),
    Lan(&'a str),
    /// LAN shown only because the tunnel cannot be used.
    Fallback(&'a str),
    Connecting,
}

impl<'a> Link<'a> {
    fn of(server: &'a ServerDto, use_lan: bool) -> Self {
        if use_lan {
            return Link::Lan(&server.local_url);
        }
        let tunnel_unavailable = server.tunnel_error.is_some()
            || server.tunnel_status.contains("ปิด")
            || server.tunnel_status.contains("LAN");
        match &server.tunnel_url {
            Some(url) => Link::Tunnel(url),
            None if tunnel_unavailable => Link::Fallback(&server.local_url),
            None => Link::Connecting,
        }
    }
}

impl QrPanel {
    pub fn new() -> Self {
        Self {
            use_lan: config::load_saved_use_lan_link(),
            cached: None,
        }
    }

    fn link_switch(&mut self, ui: &mut Ui) {
        let options = [
            ("Cloudflare", "ใช้ได้ผ่านอินเทอร์เน็ต"),
            ("Wi-Fi / LAN", "มือถือต้องอยู่เครือข่ายเดียวกับเครื่องนี้"),
        ];
        if let Some(index) = segmented(ui, &options, usize::from(self.use_lan)) {
            self.use_lan = index == 1;
            if let Err(error) = config::save_use_lan_link(self.use_lan) {
                eprintln!("[settings] {error}");
            }
        }
    }

    /// Small version for the start screen: the switch and the code or a spinner.
    pub fn show_compact(&mut self, ui: &mut Ui, server: &ServerDto) {
        self.link_switch(ui);
        self.show_code(ui, server, CARD_QR_SIZE);
    }

    /// Only the code, or a spinner while the link is not ready.
    pub fn show_code(&mut self, ui: &mut Ui, server: &ServerDto, size: f32) {
        match Link::of(server, self.use_lan) {
            Link::Tunnel(url) | Link::Lan(url) | Link::Fallback(url) => {
                self.qr_image(ui, url, size)
            }
            Link::Connecting => {
                let size = Vec2::splat(size);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                egui::Spinner::new()
                    .paint_at(ui, egui::Rect::from_center_size(rect.center(), size / 5.0));
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui, view: &View) {
        let server = &view.server;
        ui.add_space(4.0);
        self.link_switch(ui);
        let link = Link::of(server, self.use_lan);

        ui.add_space(12.0);
        ui.vertical_centered(|ui| match link {
            Link::Tunnel(url) => {
                self.qr_image(ui, url, PANEL_QR_SIZE);
                ui.add_space(10.0);
                ui.label(text("Cloudflare Quick Tunnel", 12.0, pal().accent));
                scan_hint(ui, url);
            }
            Link::Lan(url) => {
                self.qr_image(ui, url, PANEL_QR_SIZE);
                ui.add_space(10.0);
                ui.label(text("Wi-Fi / LAN", 12.0, pal().accent));
                scan_hint(ui, url);
            }
            Link::Fallback(url) => {
                self.qr_image(ui, url, PANEL_QR_SIZE);
                ui.add_space(10.0);
                ui.label(text("Wi-Fi / LAN (สำรอง)", 12.0, pal().muted));
                let reason = server.tunnel_error.as_ref();
                let reason = reason.unwrap_or(&server.tunnel_status);
                wrapped(ui, text(truncate_chars(reason, 110), 12.0, pal().dim));
                scan_hint(ui, url);
            }
            Link::Connecting => {
                ui.add_space(24.0);
                ui.add(egui::Spinner::new().size(26.0));
                ui.add_space(8.0);
                ui.label(text(&server.tunnel_status, 12.0, pal().muted));
                ui.label(text("QR Code จะแสดงอัตโนมัติเมื่อได้ลิงก์", 12.0, pal().dim));
                ui.add_space(24.0);
            }
        });

        divider(ui, 16.0);
        let (status, color) = match link {
            Link::Tunnel(_) => ("Cloudflare Tunnel ออนไลน์", pal().accent),
            Link::Lan(_) | Link::Fallback(_) => ("LAN / localhost", pal().muted),
            Link::Connecting => (server.tunnel_status.as_str(), pal().muted),
        };
        ui.horizontal(|ui| {
            ui.label(text(icons::CIRCLE, 8.0, color));
            ui.label(text(status, 12.5, pal().muted));
        });
        if matches!(link, Link::Tunnel(_) | Link::Fallback(_)) && !view.shared.config.no_tunnel {
            check_row(ui, view);
        }
        ui.add_space(4.0);
        let limit = match server.queue_limit {
            0 => "เพิ่มเพลงได้ไม่จำกัด".to_string(),
            n => format!("เพิ่มได้คนละ {n} เพลง"),
        };
        ui.label(text(limit, 12.5, pal().dim));
    }

    /// Paint the code over the corner of `area`, if the host wants it there.
    /// Nothing is shown until the link is ready.
    pub fn show_on_stage(&mut self, ui: &Ui, area: Rect, view: &View) {
        if !view.shared.stage_qr() {
            return;
        }
        match Link::of(&view.server, self.use_lan) {
            Link::Tunnel(url) | Link::Lan(url) | Link::Fallback(url) => {
                self.paint_card(ui, area, url);
            }
            Link::Connecting => {}
        }
    }

    fn paint_card(&mut self, ui: &Ui, area: Rect, url: &str) -> Option<Rect> {
        let texture = self.texture(ui, url)?;
        // Large enough to scan from a sofa, small enough to leave the lyrics alone.
        let side = (area.height() * 0.18).clamp(96.0, 240.0);
        let pad = side * 0.06;
        let painter = ui.painter();
        let font = FontId::proportional(side * 0.125);
        let label = painter.layout_no_wrap("สแกนเพิ่มเพลง".to_owned(), font, pal().text);
        let size = vec2(side + pad * 2.0, side + label.size().y + pad * 2.5);
        let card = Rect::from_min_size(area.min, size);
        // Keeps it readable over lyrics and video.
        painter.rect_filled(card, CornerRadius::same(10), alpha(pal().bg, 225));
        let code = Rect::from_min_size(card.min + Vec2::splat(pad), Vec2::splat(side));
        egui::Image::new(texture)
            .corner_radius(CornerRadius::same(6))
            .paint_at(ui, code);
        let at = pos2(
            card.center().x - label.size().x / 2.0,
            code.bottom() + pad * 0.5,
        );
        painter.galley(at, label, pal().text);
        Some(card)
    }

    /// None when the link does not fit in a code.
    fn texture(&mut self, ui: &Ui, data: &str) -> Option<&TextureHandle> {
        if self.cached.as_ref().is_none_or(|(url, _)| url != data) {
            let texture = qr_pixels(data)
                .map(|image| ui.ctx().load_texture("qr", image, TextureOptions::LINEAR));
            self.cached = Some((data.to_string(), texture));
        }
        self.cached.as_ref()?.1.as_ref()
    }

    fn qr_image(&mut self, ui: &mut Ui, data: &str, size: f32) {
        let Some(texture) = self.texture(ui, data) else {
            ui.label(text("สร้าง QR Code ไม่สำเร็จ", 12.0, pal().red));
            return;
        };
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        egui::Image::new(texture)
            .corner_radius(CornerRadius::same(10))
            .paint_at(ui, rect);
    }
}

/// Button that checks the Cloudflare link now, and when it last worked.
fn check_row(ui: &mut Ui, view: &View) {
    let server = &view.server;
    ui.add_space(6.0);
    if server.tunnel_checking {
        spinner_line(ui, "กำลังตรวจสอบลิงก์...");
        return;
    }
    ui.horizontal(|ui| {
        let label = match server.tunnel_url {
            Some(_) => "ตรวจสอบลิงก์",
            None => "ลองเชื่อมต่อใหม่",
        };
        let label = format!("{} {label}", icons::ARROWS_CLOCKWISE);
        if ui.add(small_btn(label)).clicked() {
            view.shared.check_tunnel();
        }
        if let Some(ago) = server.tunnel_checked {
            let when = match ago.as_secs() {
                0..5 => "ใช้ได้ · เมื่อสักครู่".to_string(),
                secs => format!("ใช้ได้ · {secs} วินาทีที่แล้ว"),
            };
            ui.label(text(when, 12.0, pal().dim));
        }
    });
}

fn scan_hint(ui: &mut Ui, url: &str) {
    ui.add_space(4.0);
    ui.label(text("สแกนเพื่อเพิ่มเพลงเข้าคิว", 12.5, pal().muted));
    ui.add_space(2.0);
    wrapped(ui, text(url, 12.0, pal().dim));
}

fn qr_pixels(data: &str) -> Option<ColorImage> {
    let code = qrcode::QrCode::new(data.as_bytes()).ok()?;
    let modules = code.width();
    let colors = code.to_colors();
    let side = (modules + QUIET_ZONE * 2) * MODULE_PIXELS;
    let mut image = ColorImage::filled([side, side], Color32::WHITE);
    for (i, pixel) in image.pixels_mut().iter_mut().enumerate() {
        let x = (i % side / MODULE_PIXELS).wrapping_sub(QUIET_ZONE);
        let y = (i / side / MODULE_PIXELS).wrapping_sub(QUIET_ZONE);
        if x < modules && y < modules && colors[y * modules + x] == qrcode::Color::Dark {
            *pixel = DARK.bg;
        }
    }
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn stage_card_stays_in_its_corner() {
        let ctx = Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut qr = QrPanel {
                use_lan: false,
                cached: None,
            };
            let url = "https://some-rather-long-tunnel-name.trycloudflare.com";
            for size in [vec2(416.0, 260.0), vec2(1870.0, 980.0)] {
                let area = Rect::from_min_size(pos2(32.0, 80.0), size);
                let card = qr.paint_card(ui, area, url).unwrap();
                assert!(area.contains_rect(card), "{card:?} in {area:?}");
                // The beat counter is below it, the singing note to its right.
                assert!(card.height() < area.height() * 0.6);
                assert!(card.width() < area.width() * 0.3);
            }
        });
        out.textures_delta.clear();
    }

    #[test]
    fn qr_image_has_quiet_zone_and_finder_pattern() {
        let image = qr_pixels("http://192.168.1.2:8787").unwrap();
        let module = |x: usize, y: usize| {
            image.pixels()[y * MODULE_PIXELS * image.width() + x * MODULE_PIXELS]
        };
        assert_eq!(module(0, 0), Color32::WHITE);
        assert_eq!(module(1, 1), Color32::WHITE);
        // Finder pattern: dark ring, light ring, dark centre.
        assert_eq!(module(2, 2), DARK.bg);
        assert_eq!(module(3, 3), Color32::WHITE);
        assert_eq!(module(4, 4), DARK.bg);
        let last = image.width() / MODULE_PIXELS - 1;
        assert_eq!(module(last, last), Color32::WHITE);
    }
}
