//! Blurred copies of laid-out text, for lyric lines out of focus and for the
//! glow behind the words being sung.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use eframe::egui::epaint::text::{FontPriority, Fonts, FontsView, TextOptions};
use eframe::egui::{
    self, Color32, ColorImage, Galley, Id, Rect, TextureHandle, TextureId, TextureOptions, Vec2,
    pos2, vec2,
};

/// Pictures not drawn for this long are freed.
const KEEP_SECS: f64 = 2.0;
/// Guards against absurd window sizes.
const MAX_PIXELS: usize = 4_000_000;
/// Side of the font texture kept for blurring. Holds a few lines of the largest
/// lyrics; it is cleared when it is nearly full.
const ATLAS_SIDE: usize = 4096;

struct Entry {
    texture: TextureHandle,
    rect: Rect,
    used_at: f64,
}

#[derive(Default)]
struct Cache {
    pictures: HashMap<(u64, u32, u32), Entry>,
    letters: Option<Letters>,
}

/// The fonts of the app with a font texture of their own. That of egui can only
/// be read by copying all of it, and it keeps growing with every new letter and
/// size: after some songs, each blurred line would copy 64 MB or more.
struct Letters {
    fonts: Fonts,
    /// How many fonts of the system egui had found.
    found: usize,
}

impl Letters {
    fn new(egui: &FontsView) -> Self {
        let mut definitions = egui.definitions().clone();
        for font in egui.discovered_fonts() {
            let data = Arc::new(font.data.clone());
            definitions.font_data.insert(font.name.clone(), data);
            for place in &font.families {
                let family = definitions
                    .families
                    .entry(place.family.clone())
                    .or_default();
                match place.priority {
                    FontPriority::Highest => family.insert(0, font.name.clone()),
                    FontPriority::Lowest => family.push(font.name.clone()),
                }
            }
        }
        Self {
            fonts: Fonts::new(Self::options(egui), definitions),
            found: egui.discovered_fonts().len(),
        }
    }

    fn options(egui: &FontsView) -> TextOptions {
        let options = *egui.options();
        TextOptions {
            max_texture_side: options.max_texture_side.min(ATLAS_SIDE),
            ..options
        }
    }

    fn blurred(
        &mut self,
        egui: &FontsView,
        galley: &Galley,
        sigma: f32,
        ppp: f32,
    ) -> Option<(ColorImage, Rect)> {
        // Makes room when the texture is nearly full.
        self.fonts
            .begin_pass(Self::options(egui), Default::default());
        let job = (*galley.job).clone();
        let galley = self.fonts.with_pixels_per_point(ppp).layout_job(job);
        render(self.fonts.texture_atlas().image(), &galley, sigma, ppp)
    }
}

/// `galley` in white, blurred by `sigma` points, and where the picture goes in
/// the galley's own coordinates. `key` identifies the text and its layout.
pub fn blurred(
    ctx: &egui::Context,
    key: u64,
    galley: &Galley,
    sigma: f32,
) -> Option<(TextureId, Rect)> {
    let cache = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<Cache>>>(Id::unique("blurred_text"))
            .clone()
    });
    let mut cache = cache.lock().ok()?;
    let now = ctx.input(|i| i.time);
    let ppp = ctx.pixels_per_point();
    let key = (key, sigma.to_bits(), ppp.to_bits());
    let Cache { pictures, letters } = &mut *cache;
    if let Some(entry) = pictures.get_mut(&key) {
        entry.used_at = now;
        return Some((entry.texture.id(), entry.rect));
    }
    // Only when a line is new, so this costs nothing in most frames.
    pictures.retain(|_, entry| now - entry.used_at < KEEP_SECS);
    let (image, rect) = ctx.fonts(|egui| {
        letters.take_if(|letters| letters.found != egui.discovered_fonts().len());
        letters
            .get_or_insert_with(|| Letters::new(egui))
            .blurred(egui, galley, sigma, ppp)
    })?;
    let texture = ctx.load_texture("blurred_text", image, TextureOptions::LINEAR);
    let id = texture.id();
    pictures.insert(
        key,
        Entry {
            texture,
            rect,
            used_at: now,
        },
    );
    Some((id, rect))
}

fn render(atlas: &ColorImage, galley: &Galley, sigma: f32, ppp: f32) -> Option<(ColorImage, Rect)> {
    let sigma_px = (sigma * ppp).max(0.3);
    // A strong blur has no fine detail, so a smaller picture looks the same.
    let step = (sigma_px / 1.2).floor().max(1.0);
    let scale = ppp / step;
    let sigma_px = sigma_px / step;

    let glyphs = || {
        galley.rows.iter().flat_map(|row| {
            row.glyphs.iter().filter_map(move |glyph| {
                let uv = glyph.uv_rect;
                let min = row.pos + glyph.pos.to_vec2() + uv.offset;
                (!uv.is_nothing()).then(|| (Rect::from_min_size(min, uv.size), uv))
            })
        })
    };
    let bounds = glyphs().fold(Rect::NOTHING, |all, (rect, _)| all.union(rect));
    if !bounds.is_positive() {
        return None;
    }
    let pad = (sigma_px * 3.0).ceil() + 1.0;
    let origin = bounds.min - Vec2::splat(pad / scale);
    let size = bounds.size() * scale + Vec2::splat(pad * 2.0);
    let (w, h) = (size.x.ceil() as usize, size.y.ceil() as usize);
    if w * h > MAX_PIXELS {
        return None;
    }

    let mut coverage = vec![0.0_f32; w * h];
    let share = 1.0 / (step * step * 255.0);
    for (rect, uv) in glyphs() {
        let at = (rect.min - origin) * scale;
        for v in uv.min[1]..uv.max[1] {
            let y = (at.y + (f32::from(v - uv.min[1]) + 0.5) / step) as usize;
            for u in uv.min[0]..uv.max[0] {
                let x = (at.x + (f32::from(u - uv.min[0]) + 0.5) / step) as usize;
                let texel = atlas.pixels()[usize::from(v) * atlas.resolution()[0] + usize::from(u)];
                if x < w && y < h {
                    coverage[y * w + x] += f32::from(texel.a()) * share;
                }
            }
        }
    }
    gaussian(&mut coverage, w, sigma_px);

    let pixels = coverage
        .iter()
        .map(|c| Color32::from_white_alpha((c.min(1.0) * 255.0).round() as u8))
        .collect();
    let rect = Rect::from_min_size(origin, vec2(w as f32, h as f32) / scale);
    Some((ColorImage::new([w, h], pixels), rect))
}

fn gaussian(image: &mut [f32], width: usize, sigma: f32) {
    let radius = (sigma * 3.0).ceil() as usize;
    let mut kernel: Vec<f32> = (0..=2 * radius)
        .map(|i| (-(i as f32 - radius as f32).powi(2) / (2.0 * sigma * sigma)).exp())
        .collect();
    let sum: f32 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= sum);

    // Across.
    let mut line = vec![0.0; width + 2 * radius];
    for row in image.chunks_exact_mut(width) {
        line[radius..radius + width].copy_from_slice(row);
        for (out, window) in row.iter_mut().zip(line.windows(kernel.len())) {
            *out = window.iter().zip(&kernel).map(|(a, k)| a * k).sum();
        }
    }
    // Down, a whole row at a time.
    let source = image.to_vec();
    let height = image.len() / width;
    for (y, out) in image.chunks_exact_mut(width).enumerate() {
        out.fill(0.0);
        for (i, k) in kernel.iter().enumerate() {
            let Some(from) = (y + i).checked_sub(radius).filter(|from| *from < height) else {
                continue;
            };
            let row = &source[from * width..(from + 1) * width];
            for (o, s) in out.iter_mut().zip(row) {
                *o += s * k;
            }
        }
    }
}

/// The whole of a texture.
pub fn full_uv() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::FontId;

    /// A context whose font texture has grown as it does in a long session.
    fn with_used_fonts(test: impl FnOnce(&egui::Context)) {
        let ctx = egui::Context::default();
        crate::gui::theme::setup(&ctx);
        let input = egui::RawInput {
            max_texture_side: Some(16 * 1024),
            ..Default::default()
        };
        let mut test = Some(test);
        let mut output = ctx.run_ui(input, |ui| {
            let Some(test) = test.take() else { return };
            let letters: String = ('ก'..='ฮ').chain('a'..='z').chain('A'..='Z').collect();
            for size in (60..160).step_by(4) {
                let font = crate::gui::theme::bold(size as f32);
                let _ = ui
                    .painter()
                    .layout_no_wrap(letters.clone(), font, Color32::WHITE);
            }
            test(ui.ctx());
        });
        output.textures_delta.clear();
    }

    fn line(ctx: &egui::Context, text: &str) -> Arc<Galley> {
        let font: FontId = crate::gui::theme::bold(96.0);
        ctx.fonts_mut(|fonts| fonts.layout_no_wrap(text.into(), font, Color32::WHITE))
    }

    #[test]
    fn own_letters_give_the_same_picture() {
        with_used_fonts(|ctx| {
            let galley = line(ctx, "ที่รัก 你好 Love น้ำ");
            let ppp = ctx.pixels_per_point();
            ctx.fonts(|egui| {
                let expected = render(&egui.image(), &galley, 3.0, ppp).unwrap();
                let own = Letters::new(egui).blurred(egui, &galley, 3.0, ppp);
                assert!(own.unwrap() == expected);
            });
        });
    }

    #[test]
    #[ignore = "measures time"]
    fn time_of_a_new_line() {
        with_used_fonts(|ctx| {
            let ppp = ctx.pixels_per_point();
            ctx.fonts(|egui| println!("font texture {:?}", egui.font_image_resolution()));
            let mut letters = ctx.fonts(|egui| Letters::new(egui));
            for text in ["ที่รักของฉัน", "รอเธอคนเดียว", "อยู่ตรงนี้"]
            {
                let galley = line(ctx, text);
                ctx.fonts(|egui| {
                    let start = std::time::Instant::now();
                    render(&egui.image(), &galley, 3.0, ppp).unwrap();
                    let copied = start.elapsed();
                    let start = std::time::Instant::now();
                    letters.blurred(egui, &galley, 3.0, ppp).unwrap();
                    println!("copying {copied:?}, own letters {:?}", start.elapsed());
                });
            }
        });
    }

    #[test]
    fn gaussian_spreads_evenly_and_keeps_the_total() {
        let mut image = vec![0.0; 21 * 21];
        image[10 * 21 + 10] = 1.0;
        gaussian(&mut image, 21, 2.0);
        assert!((image.iter().sum::<f32>() - 1.0).abs() < 1e-3);
        assert!((image[10 * 21 + 7] - image[10 * 21 + 13]).abs() < 1e-6);
        assert!((image[7 * 21 + 10] - image[10 * 21 + 7]).abs() < 1e-6);
        assert!(image[10 * 21 + 10] > image[10 * 21 + 12]);
    }
}
