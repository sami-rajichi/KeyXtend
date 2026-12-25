//! What differs between two pictures of the box, and a part of one cut out or laid on.

use kx_module_api::ports::Rect;

use crate::shots::area::{self, len};
use crate::shots::paint::{Canvas, PIXEL};

/// The smallest box that holds every pixel in which `a` and `b`, pictures `w` wide, differ; empty when none does.
pub fn changed(a: &[u8], b: &[u8], w: i32) -> Rect {
    let line = (len(w) * PIXEL).max(1);
    let rows = a.chunks_exact(line).zip(b.chunks_exact(line));
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for (y, (one, two)) in rows.enumerate().filter(|(_, (one, two))| one != two) {
        let differ = |(p, q): (&[u8; PIXEL], &[u8; PIXEL])| p != q;
        let pixels = || {
            one.as_chunks::<PIXEL>()
                .0
                .iter()
                .zip(two.as_chunks::<PIXEL>().0.iter())
        };
        let left = pixels().position(differ).unwrap_or(0);
        let right = pixels().rposition(differ).unwrap_or(0);
        found = Some(match found {
            None => (left, y, right, y),
            Some((first, top, last, _)) => (first.min(left), top, last.max(right), y),
        });
    }
    found.map_or_else(Rect::default, |(left, top, right, bottom)| {
        area::rect(
            area::coord(left),
            area::coord(top),
            area::coord(right - left + 1),
            area::coord(bottom - top + 1),
        )
    })
}

/// The pixels of `part` in the picture `bgra`, `w` wide.
pub fn piece(bgra: &[u8], w: i32, part: Rect) -> Vec<u8> {
    let line = len(w) * PIXEL;
    let (from, wide) = (len(part.x) * PIXEL, len(part.w) * PIXEL);
    let rows = bgra.chunks_exact(line.max(1)).skip(len(part.y));
    let rows = rows.take(len(part.h)).map(|row| &row[from..from + wide]);
    rows.collect::<Vec<_>>().concat()
}

/// Lays the pixels `bgra` of `part` on `on`.
pub fn lay(on: &mut Canvas, part: Rect, bgra: &[u8]) {
    let (line, wide) = (len(on.w) * PIXEL, len(part.w) * PIXEL);
    for (n, row) in bgra.chunks_exact(wide.max(1)).enumerate() {
        let at = (len(part.y) + n) * line + len(part.x) * PIXEL;
        on.bgra[at..at + wide].copy_from_slice(row);
    }
}

/// Lays the pixels `bgra` of `part` on `on`: what that changed in `within`, from the corner of `within`.
pub fn changed_in(on: &mut Canvas, part: Rect, bgra: &[u8], within: Rect) -> Rect {
    if area::meet(part, within).is_none() {
        lay(on, part, bgra);
        return Rect::default();
    }
    let before = piece(&on.bgra, on.w, within);
    lay(on, part, bgra);
    changed(&before, &piece(&on.bgra, on.w, within), within.w)
}
