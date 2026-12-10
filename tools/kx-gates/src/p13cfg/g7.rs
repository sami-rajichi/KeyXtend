//! `[g7]`: G7 on the Settings window (roadmap G7, ADR-0020): the languages it reads Settings in, the UI Automation ids
//! of the way to its free-text field and of the parts that keep their places, the word and caret keys, and the waits.

use kx_mod_keyboard::legend::is_mark;
use kx_module_api::is_rtl;
use kx_module_api::ports::fits_iso;
use serde::Deserialize;

use super::ID_JOIN;
use crate::config::GatesConfig;
use crate::fit::{held_fits, times, total};
use crate::g7::{SWITCHES, TYPES};
use crate::p8cfg::wait;

/// A visit's waits for `[g7] wait_ms` besides the way in's: Settings opening, reading its way, the field showing and
/// the field going.
const VISIT_WAITS: usize = 4;
/// Each part of the way in's waits for `[g7] wait_ms` on its last page: for it to show, and its press's own.
const PART_WAITS: usize = 2;
/// The typing visit's wait for `[g7] wait_ms`: for the field to hold the word.
const HELD_WAITS: usize = 1;
/// A visit's waits for `[settings_look] wait_ms`: Settings closing.
const CLOSE_WAITS: usize = 1;
/// The most key clicks one character takes: Shift, its key, and Shift again when latches stay.
pub const MOST_CLICKS: usize = 3;

/// A caret key the G7 check presses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Move {
    /// To the start of the text.
    Home,
    /// To the end of the text.
    End,
    /// One letter left, which is forward in right-to-left text.
    Left,
    /// One letter right, which is back in right-to-left text.
    Right,
}

/// A side of Settings' field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// The left edge.
    Left,
    /// The right edge.
    Right,
}

/// `[g7]`: ids are UI Automation ids, each its group, a dot and its part; times in ms.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct G7 {
    /// The left-to-right language Settings is read in first, by ISO 639 code.
    pub base: String,
    /// The right-to-left language it is read in again and the word is typed in.
    pub lang: String,
    /// The parts pressed in order to reach the field.
    pub path: Vec<String>,
    /// The pager's next-page button, pressed while a part of the way in sits on a later page.
    pub next: String,
    /// The most pages looked through for each part of the way in, the first included.
    pub pages: usize,
    /// Wait on each page but the last for the part to show before turning on.
    pub page_ms: u64,
    /// The free-text field.
    pub field: String,
    /// The parts pressed in order to leave the field without saving.
    pub cancel: Vec<String>,
    /// The parts that keep their places in both languages, the field among them.
    pub places: Vec<String>,
    /// How far a part may sit from its place in the other language, in the window's logical pixels.
    pub place_px: u32,
    /// The field's designed start edge, where its text sits in every language, as `SetTyped.qml` aligns it.
    pub field_start: Side,
    /// The border left out of the field's picture on each side, in logical pixels.
    pub inset_px: u32,
    /// The difference in a colour channel from the field's background that a pixel must pass to count as ink.
    pub ink_diff: u8,
    /// The widest run of ink columns taken for the caret, in logical pixels.
    pub caret_px: u32,
    /// The word typed with the keyboard's keys, with harakat.
    pub word: String,
    /// Caret keys pressed after it, in order.
    pub keys: Vec<Move>,
    /// Longest wait for each step: Settings opening and reading its way, each part showing or going, and the word held.
    pub wait_ms: u64,
    /// Rest after each key click or caret key.
    pub key_ms: u64,
}

impl G7 {
    /// Refuses languages that are no ISO 639 codes or the same, and a word that reads left to right, starts with a
    /// mark, or has no caret key to judge.
    fn check_texts(&self) -> Result<(), String> {
        let langs = [&self.base, &self.lang];
        if !langs.iter().all(|l| fits_iso(l)) || self.base == self.lang {
            return Err("g7.base and g7.lang must be two ISO 639 codes".into());
        }
        let first = self.word.chars().next();
        if first.is_none_or(is_mark) || !is_rtl(&self.word) || self.keys.is_empty() {
            return Err(
                "g7.word must read right to left from a letter, and g7.keys name a key".into(),
            );
        }
        Ok(())
    }

    /// Refuses an id without its group, an empty way in or out, or places that repeat a part or leave out the field.
    fn check_ids(&self) -> Result<(), String> {
        let lists = [
            ("g7.path", &self.path),
            ("g7.cancel", &self.cancel),
            ("g7.places", &self.places),
        ];
        for (key, ids) in lists {
            if ids.is_empty() || ids.iter().any(|id| !grouped(id)) {
                return Err(format!("{key} must list ids, each with its group"));
            }
        }
        let twice = |i: usize| self.places[..i].contains(&self.places[i]);
        let repeats = (0..self.places.len()).any(twice);
        if !grouped(&self.field) || repeats || !self.places.contains(&self.field) {
            return Err("g7.field must be an id with its group, once among g7.places".into());
        }
        if !grouped(&self.next) || self.pages == 0 {
            return Err("g7.next must be an id with its group, and g7.pages 1 or more".into());
        }
        Ok(())
    }

    /// Refuses an ink reading that leaves no border or caret out, or counts every pixel or none as ink.
    fn check_ink(&self) -> Result<(), String> {
        let diff = 1..u8::MAX;
        if self.inset_px == 0 {
            return Err("g7.inset_px must be 1 or more".into());
        }
        if self.caret_px == 0 {
            return Err("g7.caret_px must be 1 or more".into());
        }
        if !diff.contains(&self.ink_diff) {
            let (low, high) = (diff.start, diff.end - 1);
            return Err(format!("g7.ink_diff must be {low} to {high}"));
        }
        Ok(())
    }

    /// Refuses a wait outside 1 ms to `most_ms`, the mouse guard's limit.
    fn check_waits(&self, most_ms: u64) -> Result<(), String> {
        wait("g7.wait_ms", self.wait_ms, most_ms)?;
        wait("g7.page_ms", self.page_ms, most_ms)?;
        wait("g7.key_ms", self.key_ms, most_ms)
    }
}

/// True when `id` has a group and a part.
fn grouped(id: &str) -> bool {
    id.split_once(ID_JOIN)
        .is_some_and(|(group, part)| !group.is_empty() && !part.is_empty())
}

/// The time G7 holds the mouse, each wait counted at its longest as the plan takes it: every layout switch, each
/// visit's waits with the pages turned for each part of the way in, and the typing with every key's rest.
pub fn g7_ms(c: &GatesConfig) -> u64 {
    let g = &c.g7;
    let turn = total(&[g.page_ms, g.wait_ms]);
    let part = total(&[
        times(g.pages.saturating_sub(1), turn),
        times(PART_WAITS, g.wait_ms),
    ]);
    let visit = total(&[
        times(VISIT_WAITS, g.wait_ms),
        times(g.path.len(), part),
        times(CLOSE_WAITS, c.settings_look.wait_ms),
    ]);
    let keys = g.word.chars().count() * MOST_CLICKS + g.keys.len();
    let typing = total(&[times(HELD_WAITS, g.wait_ms), times(keys, g.key_ms)]);
    let typed = TYPES.iter().filter(|&&t| t).count();
    total(&[
        times(SWITCHES, c.g8.layout_wait_ms),
        times(TYPES.len(), visit),
        times(typed, typing),
    ])
}

/// Refuses a `[g7]` that could judge nothing, name no part, or wait past the mouse guard.
pub fn check(c: &GatesConfig) -> Result<(), String> {
    c.g7.check_texts()?;
    c.g7.check_ids()?;
    c.g7.check_ink()?;
    c.g7.check_waits(c.mouse_guard.limit_ms)?;
    held_fits(c, "g7", g7_ms(c))
}

#[cfg(test)]
mod tests;
