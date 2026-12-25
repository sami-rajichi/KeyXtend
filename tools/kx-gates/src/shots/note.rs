//! The line on the ground that says how to end a run, once in each language. It lies outside every picture's box.

use kx_module_api::ports::Rect;
use kx_theme::Rgba;

use super::area;
use super::letters::{Letters, Mask};
use super::paint::Canvas;
use super::table::At;

/// The lines with their places on the screen, set beforehand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Note {
    rows: Vec<(Rect, Mask)>,
}

/// One line: its text, what sets it, and whether it reads right to left.
pub type Said<'a> = (&'a str, &'a dyn Letters, bool);

impl Note {
    /// `lines` one under the other from the share `at` of `room` on; one that reads right to left ends where the widest
    /// does.
    pub fn new(room: Rect, at: At, lines: &[Said]) -> Result<Self, String> {
        let from = area::point(room, at);
        let set = lines.iter().map(|(text, letters, _)| letters.mask(text));
        let masks: Vec<Mask> = set.collect::<Result<_, _>>()?;
        let wide = masks.iter().map(|m| m.w).max().unwrap_or(0);
        let mut top = from.y;
        let rows = lines.iter().zip(masks).map(|((.., rtl), mask)| {
            let left = if *rtl { from.x + wide - mask.w } else { from.x };
            let row = area::rect(left, top, mask.w, mask.h);
            top += mask.h;
            (row, mask)
        });
        Ok(Self {
            rows: rows.collect(),
        })
    }

    /// The box around all of it; empty without a line.
    pub fn area(&self) -> Rect {
        let rows = self.rows.iter().map(|(row, _)| *row);
        rows.reduce(area::union).unwrap_or_default()
    }

    /// Writes it in `ink` on `on`, whose corner lies at `from` on the screen.
    pub fn lay(&self, on: &mut Canvas, from: Rect, ink: Rgba) {
        for (row, mask) in &self.rows {
            let at = area::within(*row, from);
            on.word(mask, (at.x, at.y), ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::letters::Blocks;
    use crate::shots::paint::PIXEL;

    const ROOM: Rect = Rect {
        x: 100,
        y: 0,
        w: 1000,
        h: 500,
    };

    fn note() -> Note {
        let (small, large) = (Blocks(10), Blocks(12));
        let lines: [Said; 2] = [("abcd", &small, false), ("ab", &large, true)];
        Note::new(ROOM, [0.02, 0.1], &lines).expect("set")
    }

    #[test]
    fn the_lines_lie_one_under_the_other_each_from_its_own_side() {
        let rows: Vec<_> = note().rows.iter().map(|(r, _)| *r).collect();
        let want = [area::rect(120, 50, 40, 10), area::rect(136, 60, 24, 12)];
        assert_eq!(rows, want);
        assert_eq!(note().area(), area::rect(120, 50, 40, 22));
        assert_eq!(Note::default().area(), Rect::default());
    }

    #[test]
    fn it_is_written_where_it_lies_on_the_screen() {
        let mut on = Canvas::new(200, 100, Rgba::WHITE);
        note().lay(&mut on, ROOM, Rgba::BLACK);
        let dark = |x: usize, y: usize| on.bgra[(y * 200 + x) * PIXEL] == 0;
        assert!(dark(20, 50) && dark(59, 59) && dark(36, 60) && !dark(35, 60));
        assert!(!dark(19, 50) && !dark(60, 50) && !dark(40, 72));
    }
}
