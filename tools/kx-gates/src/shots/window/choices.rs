//! What lies in the rows of Settings besides a number's buttons and a switch: the cards of a choice, its words side by
//! side, and the small key at the end of a row that opens or does something.

use kx_module_api::page::{Choices, Control, Style};
use kx_module_api::ports::Rect;

use super::pages::{self, Stand};
use super::{Window, Words};
use crate::shots::area;

/// The shipped themes by their ids, as the row of the themes shows them.
pub const THEMES: [&str; 3] = ["native", "et66", "dolch"];

/// How many cards the row `id` has; none for a row without cards.
fn cards(id: &str) -> Option<(usize, usize)> {
    let row = pages::row(id)?;
    match (row.style, &row.control) {
        (Some(Style::Cards), _) => Some((0, THEMES.len())),
        // Its label stands on a card of its own above them.
        (Some(Style::Keys), Control::Choice(Choices::Listed(all))) => Some((1, all.len())),
        _ => None,
    }
}

impl Window {
    /// Card `n` of `of` in a row that begins at `slot`, in units.
    fn card(&self, slot: usize, (n, of): (usize, usize)) -> [f64; 4] {
        let ([left, wide], [_, top, _, high]) = (self.page(), self.row(slot));
        let [n, of, span] = [n, of, self.span()].map(|v| f64::from(area::coord(v)));
        let gap = f64::from(self.shape.cards.card_px[0]);
        let under = f64::from(self.shape.page.slot_px[1]);
        let w = (wide - (of - 1.0) * gap) / of;
        [left + n * (w + gap), top, w, span * (high + under) - under]
    }

    /// Where the card of theme `n` lies while it stands at `on`, in units.
    pub(super) fn theme(&self, n: usize, on: &Stand) -> Option<[f64; 4]> {
        let mut rows = on.rows(self.span()).into_iter();
        let themed = |id: &str| pages::row(id).is_some_and(|r| r.style == Some(Style::Cards));
        let (_, slot) = rows.find(|(id, _)| themed(id))?;
        Some(self.card(slot, (n, THEMES.len())))
    }

    /// Every choice of the page that shows while it stands at `on`, line by line and each from the left; those that stand
    /// as words where `words` lie, as wide as when they are chosen.
    pub fn choices(&self, on: &Stand, words: Option<&Words>) -> Vec<Rect> {
        let mut all = Vec::new();
        for (id, slot) in on.rows(self.span()) {
            if let Some((under, count)) = cards(&id) {
                all.extend((0..count).map(|n| self.card(slot + under, (n, count))));
            } else if let Some(row) = words.and_then(|w| w.choices(&id)) {
                let [left, top, wide, high] = self.row(slot);
                let end = left + wide - f64::from(self.shape.page.row_px[1]);
                let h = f64::from(self.shape.controls.segment_px[0]);
                let y = top + (high - h) / 2.0;
                all.extend(row.iter().map(|[from, w]| [end - from, y, *w, h]));
            }
        }
        all.into_iter().map(|units| self.on(units)).collect()
    }

    /// The small key at the end of `row`, a row of it on the screen that opens or does something.
    pub fn act(&self, row: Rect) -> Rect {
        let px = |units: f32| area::whole(f64::from(units) * self.scale);
        let side = px(self.shape.controls.go_px[0]);
        let left = row.x + row.w - px(self.shape.page.row_px[1]) - side;
        area::rect(left, row.y + (row.h - side) / 2, side, side)
    }
}
