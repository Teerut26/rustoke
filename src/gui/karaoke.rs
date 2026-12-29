//! Synced lyrics animated like Aeri (<https://github.com/grapedjuice/ytm-rs>,
//! GPL-3.0), which ports them from Better Lyrics: the lines glide up one after
//! another, those out of focus blur, and each letter lights up, lifts and glows
//! as it is sung.
//!
//! Everything is worked out from the song position alone, so seeking, pausing
//! and the separate window need no state of their own.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;

use eframe::egui::epaint::{Vertex, text::Glyph};
use eframe::egui::{
    Align, Color32, FontId, Galley, Mesh, Painter, Pos2, Rect, Sense, Shape, TextureId, Ui, Vec2,
    pos2, text::LayoutJob, vec2,
};

use egui_phosphor::regular as icons;

use super::blur::{blurred, full_uv};
use super::theme::*;
use crate::lyric_style::{LyricLayout, LyricLook, LyricStyle};
use crate::lyrics::Translation;
use crate::model::{LyricLine, Lyrics, char_ms, sing_ms};

/// Lines light up this much early so they never look late.
const LINE_LEAD: f64 = 0.02;
/// The view starts gliding to a line this long before it is sung.
const SCROLL_LEAD: f64 = 0.5;
/// No line takes longer than this to glide to its place.
const SCROLL_MAX: f64 = 1.3;
/// Time for a line to come into or go out of focus, and to grow or shrink.
const FOCUS_SECS: f64 = 0.35;
const SCALE_SECS: f64 = 0.166;
/// Sung words fade back once their line is over.
const FADE_OUT: f64 = 0.5;
/// Singing is over this long before the letters and their glow have settled.
const SETTLE_SECS: f64 = 1.5;

/// Silence worth an instrumental break.
const BREAK_SECS: f64 = 5.0;
/// Lines without word times do not say when they end, so only a very long gap
/// after one counts as a break.
const LONG_GAP_SECS: f64 = 12.0;

const REST_SCALE: f32 = 0.95;
/// Widest a line may be, as a share of the stage.
const MAX_WIDTH: f32 = 0.92;
/// How far a long line may shrink before it wraps.
const MIN_LINE_SCALE: f32 = 0.6;
const SHRINK_STEPS: f32 = 10.0;
/// Font size for measuring how wide a line is.
const MEASURE_SIZE: f32 = 24.0;
/// Space above and below a line, in font sizes.
const LINE_PADDING: f32 = 0.22;
/// Usual size of a translation, as a share of the usual size of the lyrics.
const MEANING_SIZE: f32 = 0.5;
/// Space above a translation, in font sizes of the stage.
const MEANING_GAP: f32 = 0.06;
/// Strength of the translation of the line being sung.
const MEANING_ALPHA: f32 = 0.8;
/// Opacity and blur (in font sizes) by distance from the line being sung.
const LADDER: [(f32, f32); 4] = [(1.0, 0.0), (0.85, 0.018), (0.65, 0.036), (0.5, 0.055)];

/// Width of the soft edge between sung and unsung, as a share of the word and
/// at most this many letters.
const EDGE_SHARE: f32 = 0.1;
const EDGE_LETTERS: f32 = 2.0;
/// Letters rise to the crest while they light up and then sink back a little.
const LETTER_CREST: f32 = 0.05;
const LETTER_REST: f32 = 0.02;
const LETTER_SECS: f64 = 0.9;
const CREST_AT: f32 = 0.4;
/// Letters of a word held this long swell.
const HELD_SECS: f64 = 1.5;
const HELD_SCALE: f32 = 1.11;
/// Longer runs of letters without a space do not pop sideways.
const POP_LETTERS: usize = 20;
const GLOW_BLUR: f32 = 0.13;
const GLOW_ALPHA: f32 = 0.6;
const GLOW_RATIO: f64 = 1.2;
const GLOW_MIN_SECS: f64 = 1.2;

pub const BREAK_ICON: &str = icons::MUSIC_NOTE;
const BREAK_WAVE_SECS: f64 = 1.25;

/// Dots above a line that count down to it, one going out each second.
const COUNT_DOTS: u32 = 3;
/// Time for the dots to appear, and for each one to go out.
const COUNT_FADE: f64 = 0.3;
/// With less warning than this the dots would only flash by.
const COUNT_MIN_SECS: f64 = 1.0;
/// Room for the dots above the line, their radius, the distance between them
/// and how far above the text they are, in font sizes.
/// Strength of the dots that went out.
const COUNT_DIM: f32 = 0.21;
const COUNT_ROOM: f32 = 0.65;
const COUNT_RADIUS: f32 = 0.15;
const COUNT_STEP: f32 = 0.6;
const COUNT_ABOVE: f32 = 0.32;

/// A CSS `cubic-bezier()` timing function.
struct Bezier(f32, f32, f32, f32);

const EASE: Bezier = Bezier(0.25, 0.1, 0.25, 1.0);
const EASE_IN: Bezier = Bezier(0.42, 0.0, 1.0, 1.0);
const EASE_OUT: Bezier = Bezier(0.0, 0.0, 0.58, 1.0);
const EASE_IN_OUT: Bezier = Bezier(0.42, 0.0, 0.58, 1.0);
const EASE_SCROLL: Bezier = Bezier(0.86, 0.0, 0.2, 1.0);

impl Bezier {
    fn at(&self, x: f32) -> f32 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let curve = |t: f32, a: f32, b: f32| {
            let u = 1.0 - t;
            3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
        };
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..20 {
            let t = (low + high) / 2.0;
            if curve(t, self.0, self.2) < x {
                low = t;
            } else {
                high = t;
            }
        }
        curve((low + high) / 2.0, self.1, self.3)
    }

    fn over(&self, elapsed: f64, secs: f64) -> f32 {
        self.at((elapsed / secs) as f32)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// What the view scrolls through: a line, or an instrumental break.
struct Block {
    start: f64,
    /// When the singing, or the break, is over.
    end: f64,
    /// Index into the lyrics; none for a break.
    line: Option<usize>,
}

/// The lines and breaks of a song in order. Times are in seconds.
pub struct Timeline {
    blocks: Vec<Block>,
}

impl Timeline {
    pub fn new(lyrics: &Lyrics, song_secs: Option<f64>) -> Self {
        let lines = &lyrics.synced;
        let mut blocks = Vec::with_capacity(lines.len() + 4);
        let rest = |start: f64, end: f64| Block {
            start,
            end,
            line: None,
        };
        if let Some(first) = lines.first().map(start_secs)
            && first > BREAK_SECS
            && !lines[0].text.trim().is_empty()
        {
            blocks.push(rest(0.0, first));
        }
        for (index, line) in lines.iter().enumerate() {
            let start = start_secs(line);
            let next = lines.get(index + 1).map(start_secs).or(song_secs);
            // An empty line marks an instrumental break.
            if line.text.trim().is_empty() {
                if let Some(next) = next.filter(|next| *next > start) {
                    blocks.push(rest(start, next));
                }
                continue;
            }
            let end = sung_end(line, next);
            blocks.push(Block {
                start,
                end,
                line: Some(index),
            });
            let Some(next) = next else { continue };
            let quiet_from = if line.words.is_empty() {
                end.max(start + BREAK_SECS)
            } else {
                end
            };
            let marked = !line.words.is_empty() || next - start >= LONG_GAP_SECS;
            if marked && next - quiet_from >= BREAK_SECS {
                blocks.push(rest(quiet_from, next));
            }
        }
        Self { blocks }
    }

    /// How many blocks have started at `time`.
    fn started(&self, time: f64) -> usize {
        self.blocks.partition_point(|block| block.start <= time)
    }

    /// The block in focus at `time`: the first one waits there before it starts.
    fn focus(&self, time: f64) -> usize {
        self.started(time).saturating_sub(1)
    }

    /// When the dots counting down to a block appear. Only the first line and
    /// those after a break have them: there is nothing to sing before them.
    fn count_from(&self, index: usize) -> Option<f64> {
        let block = self.blocks.get(index)?;
        block.line?;
        let quiet_from = match index.checked_sub(1).map(|before| &self.blocks[before]) {
            Some(before) if before.line.is_some() => return None,
            Some(rest) => rest.start,
            None => 0.0,
        };
        let from = block.start - f64::from(COUNT_DOTS) - COUNT_FADE;
        (block.start - quiet_from >= COUNT_MIN_SECS).then(|| match index {
            // Nothing comes before the first line, so its dots can be there
            // from the very start of the song.
            0 => from,
            _ => from.max(quiet_from),
        })
    }

    /// Whether the picture is moving and needs a redraw every frame.
    pub fn is_animating(&self, position_secs: f64) -> bool {
        let now = position_secs + LINE_LEAD;
        let ahead = now + SCROLL_LEAD;
        let focus = self.focus(ahead);
        if focus > 0 && ahead - self.blocks[focus].start < SCROLL_MAX {
            return true;
        }
        let started = self.started(now);
        if self.count_from(started).is_some_and(|from| now >= from) {
            return true;
        }
        let Some(index) = started.checked_sub(1) else {
            return false;
        };
        let block = &self.blocks[index];
        now < block.end
            + if block.line.is_some() {
                SETTLE_SECS
            } else {
                0.0
            }
            || now - block.start < FADE_OUT
    }

    /// Seconds from `position_secs` until something starts to move.
    pub fn secs_until_change(&self, position_secs: f64) -> Option<f64> {
        let now = position_secs + LINE_LEAD;
        let glide = self.blocks.get(self.started(now + SCROLL_LEAD));
        let started = self.started(now);
        let line = self.blocks.get(started);
        let count = self.count_from(started).filter(|from| *from > now);
        let waits = [
            count.map(|from| from - now),
            glide.map(|block| block.start - SCROLL_LEAD - now),
            line.map(|block| block.start - now),
        ];
        waits.into_iter().flatten().reduce(f64::min)
    }

    /// Which blocks the view is moving between and how much each one counts,
    /// newest first. `progress` says how far (0 to 1) the move to a block is.
    fn weights(&self, newest: usize, progress: impl Fn(usize) -> f32) -> Vec<(usize, f32)> {
        let mut weights = Vec::new();
        let mut reached = 0.0;
        for index in (0..=newest).rev() {
            let done = if index == 0 { 1.0 } else { progress(index) };
            if done > reached {
                weights.push((index, done - reached));
                reached = done;
            }
            if reached >= 1.0 {
                break;
            }
        }
        weights
    }
}

fn start_secs(line: &LyricLine) -> f64 {
    line.t_ms as f64 / 1000.0
}

/// When a line has been sung. Without word times it is estimated from the
/// length, and never later than the next line.
fn sung_end(line: &LyricLine, next: Option<f64>) -> f64 {
    if let Some(end) = line.end_ms() {
        return end as f64 / 1000.0;
    }
    let start = start_secs(line);
    let mut secs = sing_ms(&line.text) as f64 / 1000.0;
    if let Some(next) = next {
        // Finish a little early so the full line is seen.
        secs = secs.min((next - start).max(0.0) * 0.95);
    }
    start + secs
}

/// How long a line takes to glide to its place, by how many lines it is below
/// the one in focus. Lines further down follow a little later.
fn scroll_secs(below: isize) -> f64 {
    let distance = below.unsigned_abs() as f64;
    if below < 0 {
        0.75 + distance.min(6.0) * 0.02
    } else {
        (0.75 + (distance + 2.0).ln() * 0.08 + (distance + 1.0) * 0.02).min(SCROLL_MAX)
    }
}

/// A word being sung, as a run of characters of its line.
struct SungWord {
    start: f64,
    secs: f64,
    chars: Range<usize>,
    /// Letters to light one by one: marks above or below a letter go with it.
    letters: usize,
    held: bool,
}

/// The words of a line and when they are sung. Lines that only have a start
/// time share the time until `end` by the length of their words.
fn sung_words(line: &LyricLine, end: f64) -> Vec<SungWord> {
    let start = start_secs(line);
    let mut words = Vec::new();
    let mut at = 0;
    let mut push = |text: &str, start: f64, secs: f64, held: bool| {
        let chars = text.chars().count();
        words.push(SungWord {
            start,
            secs,
            chars: at..at + chars,
            letters: text.chars().filter(|c| is_letter(*c)).count().max(1),
            held,
        });
        at += chars;
    };
    if line.words.is_empty() {
        let text = line.text.trim();
        let pace = |word: &str| word.chars().map(char_ms).sum::<i64>() as f64;
        let total = pace(text).max(1.0);
        let mut from = start;
        for word in text.split_inclusive(char::is_whitespace) {
            let secs = (end - start) * pace(word) / total;
            push(word, from, secs, false);
            from += secs;
        }
    } else {
        for word in &line.words {
            let secs = (word.end_ms - word.start_ms) as f64 / 1000.0;
            let from = start + word.start_ms as f64 / 1000.0;
            push(&word.text, from, secs, secs >= HELD_SECS);
        }
    }
    words
}

/// Whether a character is lit on its own, unlike spaces and combining marks.
fn is_letter(c: char) -> bool {
    !c.is_whitespace() && !is_mark(c)
}

/// Characters drawn as one with the letter before them: Thai vowels and tones,
/// Lao ones, and the common accents.
fn is_mark(c: char) -> bool {
    matches!(c,
        '\u{0E31}' | '\u{0E33}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}'
        | '\u{0EB1}' | '\u{0EB3}'..='\u{0EBC}' | '\u{0EC8}'..='\u{0ECE}'
        | '\u{0300}'..='\u{036F}' | '\u{3099}' | '\u{309A}')
}

/// When letter `index` of a word starts to rise and for how long it moves,
/// from the word's start: it is at the crest just as it is fully lit.
fn letter_wave(index: usize, word: &SungWord) -> (f64, f64) {
    let rise = LETTER_SECS * f64::from(CREST_AT);
    let share = |i: usize| i as f64 / word.letters as f64;
    let touched = word.secs * share(index);
    let lit = word.secs * (share(index + 1) + f64::from(EDGE_SHARE));
    if lit - rise > touched {
        (touched, (lit - touched) / f64::from(CREST_AT))
    } else {
        (lit - rise, LETTER_SECS)
    }
}

/// How far a letter is lifted (in font sizes) and its scale.
fn letter_lift(elapsed: f64, (from, secs): (f64, f64), held: bool) -> (f32, f32) {
    let progress = ((elapsed - from) / secs).clamp(0.0, 1.0) as f32;
    let peak = if held { HELD_SCALE } else { 1.0 };
    if progress < CREST_AT {
        let k = EASE_IN_OUT.at(progress / CREST_AT);
        (LETTER_CREST * k, lerp(1.0, peak, k))
    } else {
        let k = EASE_OUT.at((progress - CREST_AT) / (1.0 - CREST_AT));
        (lerp(LETTER_CREST, LETTER_REST, k), lerp(peak, 1.0, k))
    }
}

/// The sideways pop of a word as it starts: its shift and its stretch.
fn pop(elapsed: f64, font_size: f32) -> (f32, f32) {
    let progress = EASE.at(elapsed as f32);
    let k = if progress < 0.125 {
        progress / 0.125
    } else {
        1.0 - EASE_IN_OUT.at((progress - 0.125) / 0.625)
    };
    (0.05 * k * font_size, 1.0 + 0.025 * k)
}

/// Places a galley laid out around x = 0 on the screen.
#[derive(Clone, Copy)]
struct Place {
    /// Middle of the line on the screen.
    center: Pos2,
    /// The same point in the galley.
    pivot: Vec2,
    scale: f32,
}

impl Place {
    fn point(&self, p: Pos2) -> Pos2 {
        self.center + (p.to_vec2() - self.pivot) * self.scale
    }

    fn rect(&self, r: Rect) -> Rect {
        Rect::from_min_max(self.point(r.min), self.point(r.max))
    }
}

/// A letter of a galley with the marks on it, or a space.
struct Letter {
    /// Index of its first character in the line.
    at: usize,
    space: bool,
    row: usize,
    cell: Rect,
    /// Where its parts are drawn, and from where in the font texture.
    pictures: Vec<(Rect, Rect)>,
}

/// Where a glyph is drawn, and from where in the font texture.
fn picture(glyph: &Glyph, origin: Vec2, atlas: Vec2) -> Option<(Rect, Rect)> {
    let texel = |p: [u16; 2]| (vec2(f32::from(p[0]), f32::from(p[1])) / atlas).to_pos2();
    let uv = glyph.uv_rect;
    (!uv.is_nothing()).then(|| {
        (
            Rect::from_min_size(glyph.pos + origin + uv.offset, uv.size),
            Rect::from_min_max(texel(uv.min), texel(uv.max)),
        )
    })
}

/// Glyphs do not match characters one to one, so take them a letter at a time:
/// a letter and its marks give a glyph each, and SARA AM gives two.
fn letters(galley: &Galley, atlas: Vec2) -> Vec<Letter> {
    let mut letters: Vec<Letter> = Vec::new();
    let mut glyphs_left = Vec::new();
    for (at, c) in galley.text().chars().enumerate() {
        let glyphs = if matches!(c, '\u{0E33}' | '\u{0EB3}') {
            2
        } else {
            1
        };
        if is_mark(c)
            && let Some(last) = glyphs_left.last_mut()
        {
            *last += glyphs;
            continue;
        }
        glyphs_left.push(glyphs);
        letters.push(Letter {
            at,
            space: c.is_whitespace(),
            row: 0,
            cell: Rect::NOTHING,
            pictures: Vec::new(),
        });
    }
    let mut index = 0;
    for (row_index, row) in galley.rows.iter().enumerate() {
        let origin = row.pos.to_vec2();
        for glyph in &row.glyphs {
            while glyphs_left.get(index) == Some(&0) {
                index += 1;
            }
            let Some(letter) = letters.get_mut(index) else {
                return letters;
            };
            glyphs_left[index] -= 1;
            letter.row = row_index;
            letter.cell |= Rect::from_x_y_ranges(
                glyph.pos.x + origin.x..=glyph.max_x() + origin.x,
                row.rect().y_range(),
            );
            letter.pictures.extend(picture(glyph, origin, atlas));
        }
    }
    // Some texts give fewer glyphs than counted, such as invisible characters or
    // SARA AM after a Latin letter. Those left over take no room at the end: an
    // empty cell is infinite, and working with it would make every place NaN.
    let mut end = (0, Rect::ZERO);
    for letter in &mut letters {
        if letter.cell.is_finite() {
            let cell = letter.cell;
            end = (
                letter.row,
                Rect::from_x_y_ranges(cell.right()..=cell.right(), cell.y_range()),
            );
        } else {
            (letter.row, letter.cell) = end;
        }
    }
    letters
}

/// Add a picture whose opacity runs from `left` to `right`.
fn push_quad(mesh: &mut Mesh, rect: Rect, uv: Rect, left: Color32, right: Color32) {
    let first = mesh.vertices.len() as u32;
    for (pos, uv, color) in [
        (rect.left_top(), uv.left_top(), left),
        (rect.right_top(), uv.right_top(), right),
        (rect.right_bottom(), uv.right_bottom(), right),
        (rect.left_bottom(), uv.left_bottom(), left),
    ] {
        mesh.vertices.push(Vertex { pos, uv, color });
    }
    mesh.add_triangle(first, first + 1, first + 2);
    mesh.add_triangle(first, first + 2, first + 3);
}

/// Add a picture that is opaque left of `lit`, clear right of `unlit` and fades
/// in between.
fn push_swept(mesh: &mut Mesh, rect: Rect, uv: Rect, color: Color32, lit: f32, unlit: f32) {
    let alpha = |x: f32| ((unlit - x) / (unlit - lit).max(1e-3)).clamp(0.0, 1.0);
    let stops = [
        rect.left(),
        lit.clamp(rect.left(), rect.right()),
        unlit.clamp(rect.left(), rect.right()),
        rect.right(),
    ];
    let u = |x: f32| uv.left() + (x - rect.left()) / rect.width() * uv.width();
    for pair in stops.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let (a, b) = (alpha(from), alpha(to));
        if to > from && (a > 0.0 || b > 0.0) {
            push_quad(
                mesh,
                Rect::from_x_y_ranges(from..=to, rect.y_range()),
                Rect::from_x_y_ranges(u(from)..=u(to), uv.y_range()),
                color.gamma_multiply(a),
                color.gamma_multiply(b),
            );
        }
    }
}

/// A laid-out block, centred on x = 0.
struct Laid {
    galley: Arc<Galley>,
    font_size: f32,
    key: u64,
    /// What the line means, shown under it, and its key.
    meaning: Option<(Arc<Galley>, u64)>,
    meaning_size: f32,
    /// From the top of the line to the top of its meaning.
    meaning_top: f32,
    /// Extra space above the block, for the dots counting down to it.
    room: f32,
    /// Middle of the block, measured from the middle of the first one laid out.
    center: f32,
    height: f32,
}

impl Laid {
    fn content_height(&self) -> f32 {
        let meaning = self.meaning.as_ref();
        meaning.map_or(self.galley.size().y, |(galley, _)| {
            self.meaning_top + galley.size().y
        })
    }

    fn content_width(&self) -> f32 {
        let meaning = self.meaning.as_ref();
        let line = self.galley.size().x;
        meaning.map_or(line, |(galley, _)| line.max(galley.size().x))
    }

    /// Where the meaning goes when the line is at `line`.
    fn meaning_place(&self, line: Place) -> Place {
        Place {
            pivot: line.pivot - vec2(0.0, self.meaning_top),
            ..line
        }
    }
}

/// Draw a whole galley in one colour.
fn paint_text(painter: &Painter, galley: &Galley, place: Place, atlas: Vec2, color: Color32) {
    if color == Color32::TRANSPARENT {
        return;
    }
    let mut mesh = Mesh::default();
    for row in &galley.rows {
        let origin = row.pos.to_vec2();
        for (rect, uv) in row.glyphs.iter().filter_map(|g| picture(g, origin, atlas)) {
            push_quad(&mut mesh, place.rect(rect), uv, color, color);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Identifies a text as it is laid out. The size of each glyph counts too: a
/// letter missing from the fonts so far can turn up in one of the system's.
fn galley_key(galley: &Galley, font: &FontId, max_width: f32) -> u64 {
    let mut hasher = DefaultHasher::new();
    (galley.text(), font, max_width.to_bits()).hash(&mut hasher);
    for glyph in galley.rows.iter().flat_map(|row| &row.glyphs) {
        let size = glyph.uv_rect.size;
        (size.x.to_bits(), size.y.to_bits()).hash(&mut hasher);
    }
    hasher.finish()
}

/// The lyrics at `position_secs`, laid out and coloured as `look` says.
/// Text grows with the window.
pub fn show(
    ui: &mut Ui,
    lyrics: &Lyrics,
    translation: Option<&Translation>,
    timeline: &Timeline,
    position_secs: f64,
    max_line: f32,
    look: LyricLook,
) {
    let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    if timeline.blocks.is_empty() {
        return;
    }
    let size = (rect.height() * 0.09).clamp(30.0, max_line);
    let stage = Stage {
        painter: ui.painter_at(rect),
        rect,
        lyrics,
        translation,
        timeline,
        now: position_secs + LINE_LEAD,
        font_size: size * percent(look.style.size),
        meaning_size: size * MEANING_SIZE * percent(look.translation_size),
        look,
    };
    match look.style.layout {
        LyricLayout::Scroll => stage.scroll(),
        LyricLayout::TwoLines => stage.two_lines(),
    }
}

fn percent(value: u16) -> f32 {
    f32::from(value) / 100.0
}

/// What is needed to draw any block this frame.
struct Stage<'a> {
    painter: Painter,
    rect: Rect,
    lyrics: &'a Lyrics,
    translation: Option<&'a Translation>,
    timeline: &'a Timeline,
    now: f64,
    font_size: f32,
    /// Of the translation, unless its line is smaller.
    meaning_size: f32,
    look: LyricLook,
}

impl Stage<'_> {
    fn lay_out(&self, index: usize) -> Laid {
        let block = &self.timeline.blocks[index];
        let source = block
            .line
            .map(|line| self.lyrics.synced[line].text.as_str());
        let meaning = source.and_then(|line| self.translation?.line(line));
        let width = self.rect.width();
        let mut laid = layout(
            &self.painter,
            source,
            meaning,
            width,
            self.font_size,
            self.meaning_size,
            self.look,
        );
        if self.timeline.count_from(index).is_some() {
            laid.room = COUNT_ROOM * self.font_size;
        }
        laid
    }

    /// Size of the font texture. Only valid once everything is laid out: new
    /// letters can grow it.
    fn atlas(&self) -> Vec2 {
        let size = self.painter.ctx().fonts(|f| f.font_image_resolution());
        vec2(size[0] as f32, size[1] as f32)
    }

    /// The line being sung in the middle among those around it.
    fn scroll(&self) {
        let (rect, timeline, now) = (self.rect, self.timeline, self.now);
        let ahead = now + SCROLL_LEAD;
        let newest = timeline.focus(ahead);
        // The oldest block the view may still be gliding away from.
        let oldest = timeline.focus(ahead - SCROLL_MAX);
        let count = timeline.blocks.len();
        let (first, laid) = visible(oldest..newest + 1, count, rect.height(), |index| {
            self.lay_out(index)
        });
        let atlas = self.atlas();

        for (offset, item) in laid.iter().enumerate() {
            let index = first + offset;
            let glide = timeline.weights(newest, |to| {
                let secs = scroll_secs(index as isize - to as isize);
                EASE_SCROLL.over(ahead - timeline.blocks[to].start, secs)
            });
            let scrolled: f32 = glide
                .iter()
                .map(|(to, weight)| laid[to - first].center * weight)
                .sum();
            let y = rect.center().y + item.center - scrolled;
            if y + item.height < rect.top() || y - item.height > rect.bottom() {
                continue;
            }

            // Lines come into focus while they glide in, but the one being sung
            // stays sharp until it is over.
            let focus = timeline.weights(newest, |to| {
                let clock = if index >= to { ahead } else { now };
                EASE.over(clock - timeline.blocks[to].start, FOCUS_SECS)
            });
            let mut levels = [0.0; LADDER.len()];
            for (to, weight) in focus {
                levels[index.abs_diff(to).min(LADDER.len() - 1)] += weight;
            }
            // Lines fade away towards the edges instead of being cut off.
            let edge = (y - rect.top()).min(rect.bottom() - y) / (self.font_size * 1.2);
            let center = pos2(rect.center().x, y);
            self.paint(index, item, center, levels, edge.clamp(0.0, 1.0), atlas);
        }
    }

    /// Two lines at a time, the first on the left and the second on the right.
    /// When one is over, the line after next takes its place.
    fn two_lines(&self) {
        let shown: Vec<_> = two_lines_at(self.timeline, self.now)
            .into_iter()
            .map(|(index, strength)| (index, strength, self.lay_out(index)))
            .collect();
        let atlas = self.atlas();
        let middle = self.rect.center().y;
        for (index, strength, item) in &shown {
            let half = item.content_width() / 2.0;
            let margin = self.rect.width() * (1.0 - MAX_WIDTH) / 2.0;
            let center = if index % 2 == 0 {
                pos2(self.rect.left() + margin + half, middle - item.height / 2.0)
            } else {
                let y = middle + item.room + item.height / 2.0;
                pos2(self.rect.right() - margin - half, y)
            };
            let levels = [1.0, 0.0, 0.0, 0.0];
            self.paint(*index, item, center, levels, *strength, atlas);
        }
    }

    /// Draw a block around `center`. `levels` says how much it is in each step
    /// of `LADDER`, and `edge` how strong it is altogether.
    fn paint(
        &self,
        index: usize,
        item: &Laid,
        center: Pos2,
        mut levels: [f32; LADDER.len()],
        edge: f32,
        atlas: Vec2,
    ) {
        let (painter, timeline, now) = (&self.painter, self.timeline, self.now);
        let (font_size, style) = (self.font_size, &self.look.style);
        let block = &timeline.blocks[index];
        let color = lyric_color(style.unsung);
        let dim_alpha = percent(style.unsung_strength);
        if style.blur == 0 {
            // Sharp lines are only fainter the further away they are.
            let faded = levels.iter().zip(LADDER);
            let level = faded.map(|(level, (opacity, _))| level * opacity).sum();
            levels = [level, 0.0, 0.0, 0.0];
        }

        let next_start = timeline.blocks.get(index + 1).map(|next| next.start);
        let left = next_start.map_or(0.0, |next| EASE.over(now - next, FADE_OUT));
        let grown = EASE.over(now - block.start, SCALE_SECS)
            - next_start.map_or(0.0, |next| EASE.over(now - next, SCALE_SECS));
        let place = Place {
            center,
            pivot: vec2(0.0, item.content_height() / 2.0),
            scale: lerp(REST_SCALE, 1.0, grown),
        };

        if let Some(from) = timeline.count_from(index) {
            let above = item.content_height() / 2.0 * place.scale + COUNT_ABOVE * font_size;
            let middle = place.center - vec2(0.0, above);
            let (elapsed, left) = (now - from, block.start - now);
            paint_count(painter, middle, font_size, edge, elapsed, left, style);
        }

        for (level, (opacity, blur)) in LADDER.iter().enumerate().skip(1) {
            let blur = blur * percent(style.blur);
            let alpha = levels[level] * opacity * edge * dim_alpha;
            if alpha > 0.004
                && let Some((texture, area)) =
                    blurred(painter.ctx(), item.key, &item.galley, blur * font_size)
            {
                let tint = color.gamma_multiply(alpha);
                painter.image(texture, place.rect(area), full_uv(), tint);
            }
            if alpha > 0.004
                && let Some((meaning, key)) = &item.meaning
                && let Some((texture, area)) =
                    blurred(painter.ctx(), *key, meaning, blur * item.meaning_size)
            {
                let tint = color.gamma_multiply(alpha);
                let area = item.meaning_place(place).rect(area);
                painter.image(texture, area, full_uv(), tint);
            }
        }

        if let Some((meaning, _)) = &item.meaning {
            let strength = lerp(dim_alpha, MEANING_ALPHA.max(dim_alpha), grown);
            let color = color.gamma_multiply(levels[0] * edge * strength);
            paint_text(painter, meaning, item.meaning_place(place), atlas, color);
        }

        let line = LineLook {
            item,
            place,
            letters: letters(&item.galley, atlas),
            dim: color.gamma_multiply(levels[0] * edge * dim_alpha),
            sung: lyric_color(style.sung),
            glow: GLOW_ALPHA * percent(style.glow),
            motion: percent(style.motion),
            lit: (1.0 - left) * edge,
        };
        let singing = now >= block.start && left < 1.0;
        match block.line {
            Some(source) if singing => line.paint_sung(
                painter,
                &sung_words(&self.lyrics.synced[source], block.end),
                now,
            ),
            None if singing => {
                line.paint_break(painter, now - block.start, block.end - block.start)
            }
            _ => line.paint_dim(painter),
        }
    }
}

/// The blocks to show two at a time and how strong each one is: the one being
/// sung, the next one, and for a moment the one before, which it replaces.
fn two_lines_at(timeline: &Timeline, now: f64) -> Vec<(usize, f32)> {
    let current = timeline.focus(now);
    let elapsed = now - timeline.blocks[current].start;
    let mut shown = vec![(current, 1.0)];
    let next = timeline.blocks.get(current + 1);
    // In quick songs the next line has to be there before it is sung.
    let secs = next.map_or(FOCUS_SECS, |next| {
        FOCUS_SECS.min((next.start - timeline.blocks[current].start) / 2.0)
    });
    // Nothing is replaced at the start of the song.
    let gone = if current == 0 || secs <= 0.0 {
        1.0
    } else {
        EASE.over(elapsed, secs)
    };
    if gone < 1.0 {
        shown.push((current - 1, 1.0 - gone));
    }
    if next.is_some() {
        let come = if current == 0 || secs <= 0.0 {
            1.0
        } else {
            EASE.over(elapsed - secs, secs)
        };
        if come > 0.0 {
            shown.push((current + 1, come));
        }
    }
    shown
}

/// How brightly each dot is lit, left to right, `left` seconds before the
/// singing. They go out from the right.
fn count_levels(left: f64) -> [f32; COUNT_DOTS as usize] {
    std::array::from_fn(|dot| 1.0 - EASE.over(dot as f64 - left, COUNT_FADE))
}

/// The dots counting down to a line, `elapsed` seconds after they appeared and
/// `left` seconds before the singing.
fn paint_count(
    painter: &Painter,
    middle: Pos2,
    font_size: f32,
    strength: f32,
    elapsed: f64,
    left: f64,
    style: &LyricStyle,
) {
    let shown = strength * EASE.over(elapsed, COUNT_FADE) * (1.0 - EASE.over(-left, COUNT_FADE));
    if shown <= 0.0 {
        return;
    }
    let radius = COUNT_RADIUS * font_size;
    for (dot, lit) in count_levels(left).into_iter().enumerate() {
        let x = (dot as f32 - (COUNT_DOTS - 1) as f32 / 2.0) * COUNT_STEP * font_size;
        let center = middle + vec2(x, 0.0);
        let dim = lyric_color(style.unsung).gamma_multiply(shown * COUNT_DIM);
        painter.circle_filled(center, radius * 0.6, dim);
        let color = lyric_color(style.sung).gamma_multiply(shown * lit);
        painter.circle_filled(center, radius * lerp(0.6, 1.0, lit), color);
    }
}

/// Lay out the blocks that can be on screen: those in `focus` and enough of
/// them above and below. Returns the index of the first.
fn visible(
    focus: Range<usize>,
    count: usize,
    view_height: f32,
    layout: impl Fn(usize) -> Laid,
) -> (usize, Vec<Laid>) {
    let mut first = focus.start;
    let mut above = Vec::new();
    let mut room = view_height / 2.0;
    while first > 0 && room > 0.0 {
        first -= 1;
        let item = layout(first);
        room -= item.height;
        above.push(item);
    }
    let mut laid: Vec<Laid> = above.into_iter().rev().collect();
    laid.extend(focus.clone().map(&layout));
    // Lines below glide in later than the one in focus, so one more is needed.
    let mut room = view_height / 2.0 + laid.last().map_or(0.0, |item| item.height);
    for index in focus.end..count {
        if room <= 0.0 {
            break;
        }
        let item = layout(index);
        room -= item.height;
        laid.push(item);
    }
    let mut top = 0.0;
    for item in &mut laid {
        top += item.room;
        item.center = top + item.height / 2.0;
        top += item.height;
    }
    (first, laid)
}

/// Lay out a line and its `meaning`, or an instrumental break without a line.
fn layout(
    painter: &Painter,
    line: Option<&str>,
    meaning: Option<&str>,
    width: f32,
    size: f32,
    meaning_size: f32,
    look: LyricLook,
) -> Laid {
    let (text, font) = match line {
        Some(line) => (line.trim(), lyric_bold(size, look.font)),
        None => (BREAK_ICON, solid_icon(size)),
    };
    // Thai has no spaces between words, so wrapping can split a word.
    // Shrink a long line first and wrap only if it is still too wide.
    let max_width = width * MAX_WIDTH;
    // Measured small: every size used fills the font texture with new letters,
    // which is also why lines only shrink in steps.
    let sample = FontId::new(MEASURE_SIZE, font.family.clone());
    let sample = painter.layout_no_wrap(text.to_owned(), sample, pal().text);
    let full_width = sample.size().x * size / MEASURE_SIZE;
    let scale = (max_width / full_width * SHRINK_STEPS).floor() / SHRINK_STEPS;
    let font_size = (size * scale.clamp(MIN_LINE_SCALE, 1.0)).floor();
    let font = FontId::new(font_size, font.family);
    let centered = |text: &str, font: FontId| {
        let look = font.clone();
        let mut job = LayoutJob::simple(text.to_owned(), font, pal().text, max_width);
        job.halign = Align::Center;
        let galley = painter.layout_job(job);
        let key = galley_key(&galley, &look, max_width);
        (galley, key)
    };
    let (galley, key) = centered(text, font);
    // One size for all of them, except under lines that are smaller than that.
    let meaning_size = meaning_size.floor().min(font_size);
    let meaning_font = lyric_bold(meaning_size, look.font);
    let meaning = meaning.map(|text| centered(text, meaning_font));
    let mut laid = Laid {
        font_size,
        key,
        meaning_top: galley.size().y + size * MEANING_GAP,
        meaning,
        meaning_size,
        room: 0.0,
        center: 0.0,
        height: 0.0,
        galley,
    };
    let padding = LINE_PADDING * percent(look.style.spacing);
    laid.height = laid.content_height() + size * padding * 2.0;
    laid
}

/// One block as it looks this frame.
struct LineLook<'a> {
    item: &'a Laid,
    place: Place,
    letters: Vec<Letter>,
    /// Colour of what is not sung.
    dim: Color32,
    /// Colour of what is sung.
    sung: Color32,
    /// Strength of the glow behind it.
    glow: f32,
    /// How far letters move; 1 is as usual.
    motion: f32,
    /// Strength of what is sung: it fades once the line is over.
    lit: f32,
}

impl LineLook<'_> {
    fn paint_dim(&self, painter: &Painter) {
        if self.dim == Color32::TRANSPARENT {
            return;
        }
        let mut mesh = Mesh::default();
        for (rect, uv) in self.letters.iter().flat_map(|letter| &letter.pictures) {
            push_quad(&mut mesh, self.place.rect(*rect), *uv, self.dim, self.dim);
        }
        painter.add(Shape::mesh(mesh));
    }

    fn paint_sung(&self, painter: &Painter, words: &[SungWord], now: f64) {
        let pops = self.pops(words, now);
        let mut dim = Mesh::default();
        let mut lit = Mesh::default();
        let mut glow = vec![0.0_f32; self.letters.len()];
        let color = self.sung.gamma_multiply(self.lit);

        for (word, pop) in words.iter().zip(&pops) {
            let elapsed = now - word.start;
            let sung = if word.secs > 0.0 {
                (elapsed / word.secs) as f32
            } else if elapsed >= 0.0 {
                2.0
            } else {
                -1.0
            };
            let count = word.letters as f32;
            let edge = EDGE_SHARE.min(EDGE_LETTERS / count);
            let glow_secs = (word.secs * GLOW_RATIO).max(GLOW_MIN_SECS);
            let glowing = 1.0 - EASE.over(elapsed, glow_secs);

            let range = self.letters_in(&word.chars);
            let sung_letters = range.filter(|index| !self.letters[*index].space);
            for (order, index) in sung_letters.enumerate() {
                let letter = &self.letters[index];
                let order = order.min(word.letters - 1);
                let k = order as f32;
                let middle = (k + 0.5) / count;
                glow[index] = glowing * ((sung - middle) / edge).clamp(0.0, 1.0);

                let (lift, scale) = letter_lift(elapsed, letter_wave(order, word), word.held);
                // The lift eases out with the colour when the line is over.
                let lift = lift * self.motion * self.lit * self.item.font_size;
                let scale = lerp(1.0, scale, self.motion);
                let pivot = letter.cell.center();
                let moved = |p: Pos2| {
                    let p = pivot + (p - pivot) * scale - vec2(0.0, lift);
                    let x = pop.map_or(p.x, |(middle, shift, stretch)| {
                        middle + (p.x - middle) * stretch + shift
                    });
                    self.place.point(pos2(x, p.y))
                };
                // Screen x where the word is sung up to `share` of its letters.
                let x_at = |share: f32| {
                    let x = letter.cell.left() + (share * count - k) * letter.cell.width();
                    moved(pos2(x, pivot.y)).x
                };
                let (lit_to, unlit_from) = (x_at(sung - edge), x_at(sung));
                for (picture, uv) in &letter.pictures {
                    let picture = Rect::from_min_max(moved(picture.min), moved(picture.max));
                    push_quad(&mut dim, picture, *uv, self.dim, self.dim);
                    push_swept(&mut lit, picture, *uv, color, lit_to, unlit_from);
                }
            }
        }
        painter.add(Shape::mesh(dim));
        self.paint_glow(painter, &glow);
        painter.add(Shape::mesh(lit));
    }

    /// The letters that hold these characters of the line.
    fn letters_in(&self, chars: &Range<usize>) -> Range<usize> {
        let index = |at: usize| self.letters.partition_point(|letter| letter.at < at);
        index(chars.start)..index(chars.end)
    }

    /// Where each word is stretched from, its shift and its stretch. Syllables
    /// without a space between them move together.
    fn pops(&self, words: &[SungWord], now: f64) -> Vec<Option<(f32, f32, f32)>> {
        let ends_with_space = |word: &SungWord| {
            let last = self.letters[self.letters_in(&word.chars)].last();
            last.is_some_and(|letter| letter.space)
        };
        let mut pops = Vec::with_capacity(words.len());
        for group in words.split_inclusive(ends_with_space) {
            let chars = group[0].chars.start..group[group.len() - 1].chars.end;
            let letters = &self.letters[self.letters_in(&chars)];
            let elapsed = now - group[0].start;
            let pop = match (letters.first(), letters.last()) {
                (Some(first), Some(last))
                    if first.row == last.row
                        && letters.len() <= POP_LETTERS
                        && (0.0..1.0).contains(&elapsed) =>
                {
                    let middle = (first.cell.left() + last.cell.right()) / 2.0;
                    let (shift, stretch) = pop(elapsed, self.item.font_size);
                    let stretch = lerp(1.0, stretch, self.motion);
                    Some((middle, shift * self.motion, stretch))
                }
                _ => None,
            };
            pops.extend(std::iter::repeat_n(pop, group.len()));
        }
        pops
    }

    /// The blurred line behind the sung letters, as strong as each one glows.
    fn paint_glow(&self, painter: &Painter, glow: &[f32]) {
        if self.lit * self.glow <= 0.0 || glow.iter().all(|alpha| *alpha <= 0.0) {
            return;
        }
        let sigma = GLOW_BLUR * self.item.font_size;
        let Some((texture, area)) = blurred(painter.ctx(), self.item.key, &self.item.galley, sigma)
        else {
            return;
        };
        let mut mesh = Mesh::with_texture(texture);
        let rows = self.item.galley.rows.len();
        for (row, placed) in self.item.galley.rows.iter().enumerate() {
            let letters = self.letters.iter().zip(glow);
            let letters: Vec<_> = letters.filter(|(l, _)| l.row == row && !l.space).collect();
            let (Some((_, first)), Some((_, last))) = (letters.first(), letters.last()) else {
                continue;
            };
            let edge =
                |outer: bool, inside: f32, outside: f32| if outer { outside } else { inside };
            let top = edge(row == 0, placed.rect().top(), area.top());
            let bottom = edge(row + 1 == rows, placed.rect().bottom(), area.bottom());
            // Opacity at the middle of each letter, level beyond the outer ones.
            let mut stops = vec![(area.left(), **first)];
            stops.extend(letters.iter().map(|(l, glow)| (l.cell.center().x, **glow)));
            stops.push((area.right(), **last));
            for pair in stops.windows(2) {
                let ((x0, a), (x1, b)) = (pair[0], pair[1]);
                if x1 <= x0 || (a <= 0.0 && b <= 0.0) {
                    continue;
                }
                let strip = Rect::from_min_max(pos2(x0, top), pos2(x1, bottom));
                let uv = |p: Pos2| ((p - area.min) / area.size()).to_pos2();
                let color = |alpha: f32| self.sung.gamma_multiply(alpha * self.glow * self.lit);
                push_quad(
                    &mut mesh,
                    self.place.rect(strip),
                    Rect::from_min_max(uv(strip.min), uv(strip.max)),
                    color(a),
                    color(b),
                );
            }
        }
        painter.add(Shape::mesh(mesh));
    }

    /// The note of an instrumental break filling up like a glass, with a wave
    /// on top, until the singing starts again.
    fn paint_break(&self, painter: &Painter, elapsed: f64, secs: f64) {
        self.paint_dim(painter);
        let Some((picture, uv)) = self
            .letters
            .iter()
            .find_map(|letter| letter.pictures.first().copied())
        else {
            return;
        };
        let filled = (elapsed / secs).clamp(0.0, 1.0) as f32;
        let lit = self.lit * EASE.over(elapsed, 0.15);
        let phase = (elapsed / BREAK_WAVE_SECS).fract() as f32;
        let swing = EASE_IN_OUT.at(1.0 - (phase * 2.0 - 1.0).abs()) * 2.0 - 1.0;
        // The wave calms down as the note fills up.
        let height = 0.07 * (1.0 - EASE_IN.at(filled)) * swing;
        // Surface at `x`, both as shares of the note.
        let surface = |x: f32| 1.0 - filled + height * (x * std::f32::consts::TAU).sin();

        let sigma = GLOW_BLUR * self.item.font_size;
        if self.glow > 0.0
            && let Some((texture, area)) =
                blurred(painter.ctx(), self.item.key, &self.item.galley, sigma)
        {
            let color = self.sung.gamma_multiply(lit * self.glow);
            let soft = sigma / picture.height();
            let surface = |x: f32| {
                let x = (area.left() + x * area.width() - picture.left()) / picture.width();
                let y = picture.top() + surface(x.clamp(0.0, 1.0)) * picture.height();
                (y - area.top()) / area.height()
            };
            let mesh = filled_mesh(
                texture,
                self.place.rect(area),
                full_uv(),
                color,
                soft,
                surface,
            );
            painter.add(Shape::mesh(mesh));
        }
        let color = self.sung.gamma_multiply(lit);
        let rect = self.place.rect(picture);
        let soft = 1.0 / (rect.height() * painter.ctx().pixels_per_point());
        let mesh = filled_mesh(TextureId::default(), rect, uv, color, soft, surface);
        painter.add(Shape::mesh(mesh));
    }
}

/// The part of a picture below `surface`, with a soft edge. Shares of its size.
fn filled_mesh(
    texture: TextureId,
    rect: Rect,
    uv: Rect,
    color: Color32,
    soft: f32,
    surface: impl Fn(f32) -> f32,
) -> Mesh {
    const COLUMNS: u32 = 24;
    let mut mesh = Mesh::with_texture(texture);
    for column in 0..=COLUMNS {
        let x = column as f32 / COLUMNS as f32;
        let top = surface(x);
        for (y, color) in [
            (top - soft, Color32::TRANSPARENT),
            (top + soft, color),
            (1.0, color),
        ] {
            let share = vec2(x, y.clamp(0.0, 1.0));
            mesh.vertices.push(Vertex {
                pos: rect.min + share * rect.size(),
                uv: uv.min + share * uv.size(),
                color,
            });
        }
        if column > 0 {
            let right = column * 3;
            for band in 0..2 {
                let (a, b) = (right - 3 + band, right + band);
                mesh.add_triangle(a, b, b + 1);
                mesh.add_triangle(a, b + 1, a + 1);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyric_style::LyricPreset;
    use crate::model::{LyricFont, LyricWord};

    fn lyrics(lines: &[(i64, &str)]) -> Lyrics {
        Lyrics {
            synced: lines
                .iter()
                .map(|(t_ms, text)| LyricLine::new(*t_ms, *text))
                .collect(),
            plain: None,
        }
    }

    /// (start, end, is a break) of every block.
    fn blocks(lyrics: &Lyrics, song_secs: f64) -> Vec<(f64, f64, bool)> {
        let timeline = Timeline::new(lyrics, Some(song_secs));
        let block = |b: &Block| (b.start, b.end, b.line.is_none());
        timeline.blocks.iter().map(block).collect()
    }

    #[test]
    fn breaks_cover_the_intro_marked_silences_and_long_gaps() {
        let song = lyrics(&[
            (8_000, "abcde"),
            (11_000, "abcde"),
            (14_000, ""),
            (22_000, "abcde"),
            (40_000, "abcde"),
        ]);
        assert_eq!(
            blocks(&song, 43.0),
            [
                (0.0, 8.0, true),
                (8.0, 8.5, false),
                (11.0, 11.5, false),
                (14.0, 22.0, true),
                (22.0, 22.5, false),
                (27.0, 40.0, true),
                (40.0, 40.5, false),
            ]
        );
        // A short intro has no break.
        assert_eq!(blocks(&lyrics(&[(3_000, "abcde")]), 6.0).len(), 1);
    }

    #[test]
    fn redraws_only_while_something_moves() {
        let song = lyrics(&[(900, "abcde"), (9_000, "abcde")]);
        let timeline = Timeline::new(&song, Some(12.0));
        assert!(!timeline.is_animating(0.2));
        assert!(timeline.is_animating(1.2));
        assert!(!timeline.is_animating(5.0));
        // The view starts gliding before the line does.
        let wait = timeline.secs_until_change(5.0).unwrap();
        assert!((wait - 3.48).abs() < 1e-9);
        assert!(timeline.is_animating(8.6));
        assert_eq!(timeline.secs_until_change(11.0), None);
    }

    #[test]
    fn dots_count_down_to_the_first_line_and_after_breaks() {
        let song = lyrics(&[
            (4_500, "abcde"),
            (6_000, "abcde"),
            (8_000, ""),
            (10_000, "abcde"),
            (12_000, ""),
            (12_500, "abcde"),
            (30_000, "abcde"),
        ]);
        let timeline = Timeline::new(&song, Some(33.0));
        let counted: Vec<_> = (0..timeline.blocks.len())
            .filter_map(|index| Some((timeline.blocks[index].start, timeline.count_from(index)?)))
            .collect();
        // Never before the break starts, and not for a break of half a second.
        let expected = [(4.5, 1.2), (10.0, 8.0), (30.0, 26.7)];
        assert_eq!(counted.len(), expected.len());
        for ((start, from), (want_start, want_from)) in counted.into_iter().zip(expected) {
            assert_eq!(start, want_start);
            assert!((from - want_from).abs() < 1e-9);
        }

        // The app wakes up for the dots and keeps moving until the singing.
        assert!(!timeline.is_animating(0.5));
        assert!((timeline.secs_until_change(0.5).unwrap() - 0.68).abs() < 1e-9);
        assert!(timeline.is_animating(1.2));
        assert!(timeline.is_animating(3.0));

        // A song that starts at once counts only the seconds it has.
        let quick = Timeline::new(&lyrics(&[(2_000, "abcde")]), Some(6.0));
        assert!(quick.count_from(0).unwrap() < 0.0);
        assert_eq!(count_levels(3.0), [1.0, 1.0, 1.0]);
        assert_eq!(count_levels(1.5), [1.0, 1.0, 0.0]);
        assert_eq!(count_levels(0.5), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn moves_that_overlap_always_add_up() {
        let song = lyrics(&[(1_000, "a"), (1_300, "b"), (1_600, "c"), (9_000, "d")]);
        let timeline = Timeline::new(&song, None);
        for step in 0..60 {
            let time = 1.0 + f64::from(step) * 0.05;
            let weights = timeline.weights(timeline.focus(time), |to| {
                EASE.over(time - timeline.blocks[to].start, 0.8)
            });
            let total: f32 = weights.iter().map(|(_, weight)| weight).sum();
            assert!((total - 1.0).abs() < 1e-4);
            assert!(weights.iter().all(|(_, weight)| *weight >= 0.0));
        }
    }

    #[test]
    fn two_lines_take_turns() {
        let song = lyrics(&[(1_000, "a"), (3_000, "b"), (3_400, "c"), (6_000, "d")]);
        let timeline = Timeline::new(&song, Some(8.0));
        // Before the song and once a change is over: the line and the next one.
        assert_eq!(two_lines_at(&timeline, 0.0), [(0, 1.0), (1, 1.0)]);
        assert_eq!(two_lines_at(&timeline, 5.0), [(2, 1.0), (3, 1.0)]);
        assert_eq!(two_lines_at(&timeline, 7.0), [(3, 1.0)]);
        for step in 0..160 {
            let shown = two_lines_at(&timeline, f64::from(step) * 0.05);
            // Lines sharing a place are never there together.
            assert!(shown.len() <= 2, "{shown:?}");
            assert!(shown.iter().all(|(_, s)| (0.0..=1.0).contains(s)));
        }
        // In quick songs the next line is there when its turn comes.
        let shown = two_lines_at(&timeline, 3.399);
        assert!(shown.iter().any(|(index, s)| *index == 2 && *s > 0.95));
    }

    #[test]
    fn every_style_draws_the_whole_song() {
        let song = lyrics(&[(7_000, "ที่นี่ office"), (9_000, "สองคน"), (10_000, "")]);
        let timeline = Timeline::new(&song, Some(16.0));
        let ctx = eframe::egui::Context::default();
        setup(&ctx);
        for preset in LyricPreset::ALL {
            let look = LyricLook {
                style: preset.style(),
                ..LyricLook::default()
            };
            for step in 0..64 {
                let position = f64::from(step) * 0.25;
                let mut out = ctx.run_ui(Default::default(), |ui| {
                    show(ui, &song, None, &timeline, position, 160.0, look);
                });
                assert!(!out.shapes.is_empty());
                out.textures_delta.clear();
            }
        }
    }

    #[test]
    fn untimed_lines_share_the_time_between_their_words() {
        let line = LyricLine::new(1_000, "abcd ef");
        let words = sung_words(&line, 1.6);
        assert_eq!(words.len(), 2);
        assert_eq!((words[0].chars.clone(), words[0].letters), (0..5, 4));
        assert_eq!(words[1].chars, 5..7);
        assert!((words[0].secs - 0.4).abs() < 1e-9);
        assert!((words[1].start - 1.4).abs() < 1e-9);
    }

    #[test]
    fn timed_words_keep_their_times_and_thai_marks_are_not_letters() {
        let mut line = LyricLine::new(1_000, "ที่นี่");
        line.words = vec![LyricWord {
            start_ms: 500,
            end_ms: 2_500,
            text: "ที่นี่".into(),
        }];
        let words = sung_words(&line, 3.5);
        assert_eq!((words[0].start, words[0].secs), (1.5, 2.0));
        assert_eq!(words[0].letters, 2);
        assert!(words[0].held);
    }

    #[test]
    fn every_letter_gets_its_own_glyphs() {
        let ctx = eframe::egui::Context::default();
        setup(&ctx);
        let text = "น้ำตาที่ไหล เพราะรรก นำทาง office";
        let mut out = ctx.run_ui(Default::default(), |ui| {
            for width in [f32::INFINITY, 200.0] {
                let job = LayoutJob::simple(text.to_owned(), bold(40.0), pal().text, width);
                let galley = ui.painter().layout_job(job);
                let letters = letters(&galley, vec2(1.0, 1.0));
                let expected = text.chars().filter(|c| !is_mark(*c)).count();
                assert_eq!(letters.len(), expected);
                for pair in letters.windows(2).filter(|pair| pair[0].row == pair[1].row) {
                    // Glyphs are placed on whole pixels.
                    let gap = pair[1].cell.left() - pair[0].cell.right();
                    assert!(gap.abs() < 2.0, "{gap} between letters {}", pair[1].at);
                }
                // The parts of a letter all come from it.
                let glyphs: usize = galley.rows.iter().map(|row| row.glyphs.len()).sum();
                assert_eq!(glyphs, text.chars().count() + 2);
            }
        });
        out.textures_delta.clear();
    }

    #[test]
    fn letters_light_in_turn_and_settle() {
        let word = SungWord {
            start: 0.0,
            secs: 2.0,
            chars: 0..4,
            letters: 4,
            held: true,
        };
        let waves: Vec<_> = (0..4).map(|i| letter_wave(i, &word)).collect();
        assert!(waves.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert_eq!(letter_lift(-1.0, waves[0], true), (0.0, 1.0));
        let (lift, scale) = letter_lift(10.0, waves[3], true);
        assert!((lift - LETTER_REST).abs() < 1e-6 && (scale - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_translation_makes_room_under_its_line() {
        let ctx = eframe::egui::Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(eframe::egui::RawInput::default(), |ui| {
            let line = |meaning| {
                let look = LyricLook::default();
                layout(
                    ui.painter(),
                    Some("Stand by me"),
                    meaning,
                    800.0,
                    40.0,
                    20.0,
                    look,
                )
            };
            let (alone, both) = (line(None), line(Some("ยืนเคียงข้างฉัน")));
            let (meaning, _) = both.meaning.as_ref().unwrap();
            assert!(both.meaning_top >= both.galley.size().y);
            assert!(both.height >= alone.height + meaning.size().y);
            assert_eq!(alone.key, both.key);
            // The pair is centred as one, the meaning below the line.
            let place = Place {
                center: pos2(400.0, 300.0),
                pivot: vec2(0.0, both.content_height() / 2.0),
                scale: 1.0,
            };
            let line = place.rect(both.galley.rect);
            let below = both.meaning_place(place).rect(meaning.rect);
            assert!(below.top() >= line.bottom());
            assert!((line.top() + below.bottom() - 600.0).abs() < 1.0);
        });
        out.textures_delta.clear();
    }

    #[test]
    fn a_translation_has_its_own_size_up_to_that_of_its_line() {
        let ctx = eframe::egui::Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(eframe::egui::RawInput::default(), |ui| {
            let sizes = |line, size, meaning_size| {
                let look = LyricLook::default();
                let meaning = Some("ยืนเคียงข้างฉัน");
                let laid = layout(
                    ui.painter(),
                    Some(line),
                    meaning,
                    800.0,
                    size,
                    meaning_size,
                    look,
                );
                (laid.font_size, laid.meaning_size)
            };
            assert_eq!(sizes("Stand by me", 40.0, 20.0), (40.0, 20.0));
            assert_eq!(sizes("Stand by me", 60.0, 20.0), (60.0, 20.0));
            assert_eq!(sizes("Stand by me", 40.0, 50.0), (40.0, 40.0));
            // Also under a long line, which shrinks to fit.
            let (line, meaning) = sizes(&"Stand by me ".repeat(9), 40.0, 40.0);
            assert!(line < 40.0);
            assert_eq!(meaning, line);
        });
        out.textures_delta.clear();
    }

    #[test]
    fn singing_survives_letters_without_a_glyph() {
        let ctx = eframe::egui::Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(eframe::egui::RawInput::default(), |ui| {
            for (text, font) in [
                ("e\u{200B}i", LyricFont::Sarabun),
                ("fำน", LyricFont::Sarabun),
                ("fำน", LyricFont::Standard),
                ("one\ntwo", LyricFont::Standard),
            ] {
                let look = LyricLook {
                    font,
                    ..LyricLook::default()
                };
                let item = layout(ui.painter(), Some(text), None, 800.0, 40.0, 20.0, look);
                let line = LineLook {
                    letters: letters(&item.galley, vec2(1.0, 1.0)),
                    place: Place {
                        center: pos2(400.0, 300.0),
                        pivot: Vec2::ZERO,
                        scale: 1.0,
                    },
                    item: &item,
                    dim: pal().text,
                    sung: pal().accent,
                    glow: 1.0,
                    motion: 1.0,
                    lit: 1.0,
                };
                let words = sung_words(&LyricLine::new(0, text), 2.0);
                for step in 0..50 {
                    line.paint_sung(ui.painter(), &words, f64::from(step) * 0.05);
                }
                assert!(line.letters.iter().all(|letter| letter.cell.is_finite()));
            }
        });
        out.textures_delta.clear();
    }
}
