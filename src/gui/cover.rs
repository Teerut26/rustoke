//! Song covers: YouTube's pictures of the songs, loaded when they are first shown.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use eframe::egui::{
    Align2, Color32, ColorImage, Context, CornerRadius, FontId, Id, Painter, Rect, Response, Sense,
    TextureHandle, TextureId, TextureOptions, Ui, Vec2, epaint::RectShape, pos2,
};
use egui_phosphor::regular as icons;
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::{colorspace::ColorSpace, options::DecoderOptions};

use super::theme::*;
use crate::state::Shared;
use crate::youtube::thumbnail_url;

/// Pictures kept in memory. Those on screen stay even when there are more.
const KEPT: usize = 300;
const UNUSED: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_secs(60);
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quality {
    /// For rows and headings.
    Small,
    Large,
}

impl Quality {
    /// Names of YouTube's files, best first, and by how much each is scaled down.
    fn files(self) -> &'static [(&'static str, usize)] {
        // Every video has the first one, and it has no black bars.
        const MEDIUM: &str = "mqdefault";
        match self {
            Quality::Small => &[(MEDIUM, 2)],
            Quality::Large => &[("hq720", 2), (MEDIUM, 1)],
        }
    }
}

enum State {
    Loading,
    Ready(TextureHandle),
    Failed(Instant),
}

struct Entry {
    state: State,
    used: Instant,
}

type Key = (String, Quality);

struct Covers {
    shared: Weak<Shared>,
    entries: Mutex<HashMap<Key, Entry>>,
}

enum Picture {
    Loading,
    Ready(TextureId),
    None,
}

/// Lets everything drawn in `ctx` show covers. Without it there are only notes.
pub fn install(ctx: &Context, shared: &Arc<Shared>) {
    let covers = Arc::new(Covers {
        shared: Arc::downgrade(shared),
        entries: Mutex::default(),
    });
    ctx.data_mut(|data| data.insert_temp(Id::unique("covers"), covers));
}

impl Covers {
    fn get(self: &Arc<Self>, ctx: &Context, video_id: &str, quality: Quality) -> Picture {
        // Songs from MIDI files have ids of another form.
        if thumbnail_url(video_id, "").is_none() {
            return Picture::None;
        }
        let now = Instant::now();
        let key = (video_id.to_string(), quality);
        let mut entries = self.entries.lock().unwrap();
        if let Some(entry) = entries.get_mut(&key) {
            entry.used = now;
            match &entry.state {
                State::Loading => return Picture::Loading,
                State::Ready(texture) => return Picture::Ready(texture.id()),
                State::Failed(at) if at.elapsed() < RETRY => return Picture::None,
                State::Failed(_) => {}
            }
        }
        let Some(shared) = self.shared.upgrade() else {
            return Picture::None;
        };
        make_room(&mut entries, now);
        let state = State::Loading;
        entries.insert(key.clone(), Entry { state, used: now });
        drop(entries);

        let (covers, ctx, http) = (self.clone(), ctx.clone(), shared.http.clone());
        shared.spawn_bg(async move {
            let state = match download(&http, &key.0, quality).await {
                Some(image) => {
                    State::Ready(ctx.load_texture("cover", image, TextureOptions::LINEAR))
                }
                None => State::Failed(Instant::now()),
            };
            let used = Instant::now();
            let entry = Entry { state, used };
            covers.entries.lock().unwrap().insert(key, entry);
            ctx.request_repaint();
        });
        Picture::Loading
    }
}

/// Forget the pictures not shown for the longest time.
fn make_room(entries: &mut HashMap<Key, Entry>, now: Instant) {
    if entries.len() < KEPT {
        return;
    }
    let mut unused: Vec<(Instant, Key)> = entries
        .iter()
        .filter(|(_, e)| now.duration_since(e.used) > UNUSED && !matches!(e.state, State::Loading))
        .map(|(key, e)| (e.used, key.clone()))
        .collect();
    unused.sort_by_key(|(used, _)| *used);
    // Several at once, so that this is not done for every new picture.
    for (_, key) in unused.into_iter().take(KEPT / 4) {
        entries.remove(&key);
    }
}

async fn download(http: &reqwest::Client, video_id: &str, quality: Quality) -> Option<ColorImage> {
    for (name, shrink) in quality.files() {
        let request = http.get(thumbnail_url(video_id, name)?).timeout(TIMEOUT);
        let Ok(response) = request.send().await.and_then(|r| r.error_for_status()) else {
            continue;
        };
        let Ok(bytes) = response.bytes().await else {
            continue;
        };
        if let Some(image) = decode(&bytes, *shrink) {
            return Some(image);
        }
    }
    None
}

/// The square in the middle of a JPEG, which is where YouTube puts the cover of a
/// song, `shrink` times smaller.
fn decode(jpeg: &[u8], shrink: usize) -> Option<ColorImage> {
    let options = DecoderOptions::default()
        .set_max_width(2048)
        .set_max_height(2048)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(std::io::Cursor::new(jpeg), options);
    let rgb = decoder.decode().ok()?;
    let info = decoder.info()?;
    let (width, height) = (usize::from(info.width), usize::from(info.height));
    if rgb.len() != width * height * 3 {
        return None;
    }
    let side = width.min(height) / shrink;
    if side == 0 {
        return None;
    }
    let left = (width - side * shrink) / 2;
    let top = (height - side * shrink) / 2;
    let count = shrink * shrink;
    let mut pixels = Vec::with_capacity(side * side);
    for y in 0..side {
        for x in 0..side {
            let mut sum = [0_usize; 3];
            for from_y in 0..shrink {
                for from_x in 0..shrink {
                    let row = top + y * shrink + from_y;
                    let at = (row * width + left + x * shrink + from_x) * 3;
                    for (sum, value) in sum.iter_mut().zip(&rgb[at..at + 3]) {
                        *sum += usize::from(*value);
                    }
                }
            }
            let [r, g, b] = sum.map(|sum| ((sum + count / 2) / count) as u8);
            pixels.push(Color32::from_rgb(r, g, b));
        }
    }
    Some(ColorImage::new([side, side], pixels))
}

/// The cover as a square of `size`, or a note for a song without one.
pub fn show(ui: &mut Ui, video_id: &str, size: f32, quality: Quality) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    // Long lists load only what is looked at.
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, video_id, quality);
    }
    response
}

pub fn paint(painter: &Painter, rect: Rect, video_id: &str, quality: Quality) {
    let ctx = painter.ctx();
    let covers = ctx.data(|data| data.get_temp::<Arc<Covers>>(Id::unique("covers")));
    let picture = covers.map_or(Picture::None, |c| c.get(ctx, video_id, quality));
    let radius = CornerRadius::same((rect.width() * 0.12).clamp(4.0, 14.0) as u8);
    if let Picture::Ready(texture) = picture {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let shape = RectShape::filled(rect, radius, Color32::WHITE);
        painter.add(shape.with_texture(texture, whole));
        return;
    }
    painter.rect_filled(rect, radius, alpha(pal().dim, 40));
    // Not while loading, so that it does not flash by.
    if matches!(picture, Picture::None) {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            icons::MUSIC_NOTE,
            FontId::proportional(rect.width() * 0.45),
            pal().dim,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_room_without_what_is_shown() {
        let start = Instant::now();
        let now = start + Duration::from_secs(60);
        let mut entries = HashMap::new();
        for i in 0..KEPT {
            let shown = i % 2 == 0;
            let used = if shown {
                now
            } else {
                start + Duration::from_millis(i as u64)
            };
            let state = State::Failed(start);
            entries.insert((i.to_string(), Quality::Small), Entry { state, used });
        }
        make_room(&mut entries, now);
        assert_eq!(entries.len(), KEPT - KEPT / 4);
        let has = |i: usize| entries.contains_key(&(i.to_string(), Quality::Small));
        assert!((0..KEPT).step_by(2).all(has), "shown ones stay");
        assert!(!has(1) && has(KEPT - 1), "the oldest go first");
        make_room(&mut entries, now);
        assert_eq!(entries.len(), KEPT - KEPT / 4, "there is room");
    }

    #[test]
    fn broken_pictures_are_refused() {
        assert!(decode(b"", 1).is_none());
        assert!(decode(b"<html>not found</html>", 2).is_none());
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn covers_are_square() {
        let http = reqwest::Client::new();
        for (quality, side) in [(Quality::Small, 90), (Quality::Large, 360)] {
            let image = download(&http, "lYBUbBu4W08", quality).await.unwrap();
            assert_eq!(image.resolution(), [side, side]);
        }
        let missing = download(&http, "aaaaaaaaaaa", Quality::Large).await;
        assert!(missing.is_none());
    }
}
