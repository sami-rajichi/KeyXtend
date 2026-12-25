//! Draws the desk as pixels: shapes by how much of each pixel they cover, words from their masks. No system call here,
//! so the desk looks the same everywhere and tests can read it.

use kx_module_api::ports::Rect;
use kx_theme::Rgba;

use super::area::{self, len};
use super::desk::{Desk, Thing};
use super::letters::{Letters, Mask};
use super::table::Kind;

mod paper;
mod shape;

use shape::{Pen, Spot2};

/// Bytes of a pixel: blue, green, red and one left empty, as Windows takes them.
pub const PIXEL: usize = 4;

/// A picture in memory, row by row from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    /// Its width in pixels.
    pub w: i32,
    /// Its height in pixels.
    pub h: i32,
    /// Its pixels.
    pub bgra: Vec<u8>,
}

/// The desk's colours in one look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colours {
    /// The page's paper.
    pub ground: Rgba,
    /// Words and lines.
    pub ink: Rgba,
    /// A file's sheet.
    pub sheet: Rgba,
    /// A folder.
    pub folder: Rgba,
}

impl Canvas {
    /// A canvas of `w` by `h` pixels, all `colour`.
    pub fn new(w: i32, h: i32, colour: Rgba) -> Self {
        let pixel = [colour.b, colour.g, colour.r, u8::MAX];
        let bgra = pixel.repeat(len(w) * len(h));
        Self { w, h, bgra }
    }

    /// Where the bytes of pixel `(x, y)` begin; none outside.
    pub fn index(&self, x: i32, y: i32) -> Option<usize> {
        let inside = (0..self.w).contains(&x) && (0..self.h).contains(&y);
        inside.then(|| (len(y) * len(self.w) + len(x)) * PIXEL)
    }

    /// The bytes of pixel `(x, y)`; none outside.
    fn pixel(&mut self, x: i32, y: i32) -> Option<&mut [u8]> {
        let at = self.index(x, y)?;
        self.bgra.get_mut(at..at + PIXEL)
    }

    /// Lays `colour` over pixel `(x, y)` with the strength `share`, 0 to 1.
    pub fn lay(&mut self, x: i32, y: i32, colour: Rgba, share: f32) {
        if let Some(p) = self.pixel(x, y) {
            let under = Rgba {
                r: p[2],
                g: p[1],
                b: p[0],
                a: u8::MAX,
            };
            let on = colour.over(under, share);
            p[..3].copy_from_slice(&[on.b, on.g, on.r]);
        }
    }

    /// Lays the word `mask` in `colour` with its corner at `(x, y)`.
    pub fn word(&mut self, mask: &Mask, (x, y): (i32, i32), colour: Rgba) {
        for (n, &ink) in mask.ink.iter().enumerate().filter(|(_, ink)| **ink > 0) {
            let (row, col) = (n / len(mask.w), n % len(mask.w));
            let share = f32::from(ink) / f32::from(u8::MAX);
            self.lay(x + area::coord(col), y + area::coord(row), colour, share);
        }
    }
}

/// Draws `desk` in `colours` on a canvas of `w` by `h` pixels, its words set by `letters`.
pub fn paint(
    desk: &Desk,
    colours: &Colours,
    letters: &dyn Letters,
    (w, h): (i32, i32),
) -> Result<Canvas, String> {
    let mut on = Canvas::new(w, h, colours.ground);
    let mut pen = Pen {
        on: &mut on,
        scale: desk.sizes.scale,
    };
    let pale = desk.sizes.units.pale_share;
    if let Some((t, old)) = desk.carried() {
        sheet(&mut pen, desk, (t.kind, old), (colours, pale));
    }
    let shown = |(_, t): &(usize, &Thing)| t.within.is_none();
    for (n, t) in desk.things.iter().enumerate().filter(shown) {
        let holds = desk.things.iter().any(|t| t.within == Some(n));
        if let Some(peeks) = desk.peeking(n).filter(|_| holds) {
            sheet(&mut pen, desk, (Kind::File, peeks), (colours, 1.0));
        }
        thing(&mut pen, desk, t, colours);
        paper::lay(&mut pen, desk, t, (colours, letters))?;
        if let Some(at) = t.label {
            pen.on
                .word(&letters.mask(&t.word)?, (at.x, at.y), colours.ink);
        }
    }
    menu(&mut pen, desk, colours, letters)?;
    Ok(on)
}

/// Draws the ground of what is marked in the line of text.
fn marked(pen: &mut Pen, desk: &Desk, c: &Colours) {
    if let Some(part) = desk.on_line(super::desk::Line::chosen) {
        pen.fill(part, c.ink, desk.sizes.units.pick_share);
    }
}

/// Draws `t`: its shade when chosen, then its sheet or folder; of a line only what is marked, and nothing of `paper`'s.
fn thing(pen: &mut Pen, desk: &Desk, t: &Thing, c: &Colours) {
    if t.kind == Kind::Line {
        marked(pen, desk, c);
    }
    if t.kind.worded() || t.kind == Kind::Letter {
        return;
    }
    if let Some(shade) = desk.shade(t) {
        pen.fill(shade, c.ink, desk.sizes.units.pick_share);
    }
    sheet(pen, desk, (t.kind, t.sheet), (c, 1.0));
}

/// Draws a sheet with its folded corner, or a folder, in the box `at` with `share` of its strength.
fn sheet(pen: &mut Pen, desk: &Desk, (kind, at): (Kind, Rect), (c, share): (&Colours, f32)) {
    let units = &desk.sizes.units;
    let line = (c.ink, units.line_share * share, units.line);
    let [right, low] = [at.w, at.h].map(|v| f64::from(v) / desk.sizes.scale);
    if kind == Kind::Folder {
        let [flap, high] = units.flap;
        let round: [Spot2; 6] = [
            (0.0, 0.0),
            (flap, 0.0),
            (flap + high, high),
            (right, high),
            (right, low),
            (0.0, low),
        ];
        pen.shape(at, desk.rtl, &round, (c.folder, share), line);
        return;
    }
    let (fold, back) = (units.fold, right - units.fold);
    let round = [
        (0.0, 0.0),
        (back, 0.0),
        (right, fold),
        (right, low),
        (0.0, low),
    ];
    pen.shape(at, desk.rtl, &round, (c.sheet, share), line);
    let corner = [(back, 0.0), (right, fold), (back, fold)];
    pen.shape(at, desk.rtl, &corner, (c.sheet, share), line);
}

/// Draws the open menu: its shadow, its box with a hairline, the lit row and the words.
fn menu(pen: &mut Pen, desk: &Desk, c: &Colours, letters: &dyn Letters) -> Result<(), String> {
    let (Some(m), u) = (desk.menu.as_ref(), &desk.sizes.units) else {
        return Ok(());
    };
    pen.shadow(m.area, u.shadow, u.shadow_share, Rgba::BLACK);
    pen.fill(m.area, c.sheet, 1.0);
    if let Some(lit) = m
        .lit
        .and_then(|n| desk.whole_of(&super::table::Spot::Row(n)))
    {
        pen.fill(lit, c.ink, u.row_share);
    }
    pen.frame(m.area, desk.sizes.px(u.line), c.ink, u.menu_line_share);
    for (at, word) in desk.menu_words() {
        pen.on.word(&letters.mask(word)?, (at.x, at.y), c.ink);
    }
    Ok(())
}

/// The part of `canvas` that lies in `r`, which it holds.
pub fn part(canvas: &Canvas, r: Rect) -> Vec<u8> {
    let row = |y: i32| {
        let from = (len(y) * len(canvas.w) + len(r.x)) * PIXEL;
        canvas.bgra[from..from + len(r.w) * PIXEL].to_vec()
    };
    (r.y..r.y + r.h).flat_map(row).collect()
}

#[cfg(test)]
mod tests;
