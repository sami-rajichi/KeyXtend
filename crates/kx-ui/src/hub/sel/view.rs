//! The strip as QML reads it: each keycap's id, word and done word in the keyboard's language, Translate's badge and
//! tip, the tick, whether icons and words show, the strip's name for readers, and the scale of the selection's screen.
//! It holds no box.

use super::Kept;
use crate::I18n;
use crate::i18n::keys::{SEL_DONE, SEL_NAME, SEL_WORD, sel_chip_id};
use kx_module_api::ports::{BASE_DPI, SelChip};
use serde::Serialize;

/// The strip, as JSON.
#[derive(Serialize)]
pub(super) struct View {
    round: u32,
    chips: Vec<Cap>,
    /// The id of the keycap that acted, which shows its tick and done word.
    acted: Option<&'static str>,
    icons: bool,
    words: bool,
    /// The strip's name for readers.
    name: String,
    /// The selection screen's scale, so QML measures the strip in that screen's physical pixels.
    scale: f64,
}

/// One keycap: its id, its word and its word once it acted, which readers hear as each shows, then its badge and tip.
#[derive(Serialize)]
pub(in crate::hub) struct Cap {
    id: &'static str,
    word: String,
    done: String,
    /// Translate's target code in capitals; empty on any other keycap or with no target.
    badge: String,
    /// Translate's "Translate into …" for a named target, else the keycap's word while words hide; empty when it would
    /// only repeat the word shown.
    tip: String,
}

/// Keycaps `chips` worded in `t`, Translate aimed at `to`; a tip only adds to what shows, as `words` says.
pub(in crate::hub) fn caps(chips: &[SelChip], to: Option<&str>, words: bool, t: &I18n) -> Vec<Cap> {
    let cap = |c: SelChip| {
        let id = sel_chip_id(c);
        let word = t.text(&format!("{SEL_WORD}{id}"));
        let to = to.filter(|code| !code.is_empty() && c == SelChip::Translate);
        let into = to.and_then(|code| t.sel_into(code));
        Cap {
            id,
            done: t.text(&format!("{SEL_DONE}{id}")),
            badge: to.map(str::to_ascii_uppercase).unwrap_or_default(),
            tip: into.unwrap_or_else(|| if words { String::new() } else { word.clone() }),
            word,
        }
    };
    chips.iter().copied().map(cap).collect()
}

/// Strip `k` with its words in `t`.
pub(super) fn of(k: &Kept, t: &I18n) -> View {
    View {
        round: k.round,
        chips: caps(&k.chips, k.to.as_deref(), k.legend.words(), t),
        acted: k.acted.map(sel_chip_id),
        icons: k.legend.icons(),
        words: k.legend.words(),
        name: t.text(SEL_NAME),
        scale: f64::from(k.spot.screen.dpi) / f64::from(BASE_DPI),
    }
}
