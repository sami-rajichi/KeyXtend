//! `kx-gates-p13.toml`: G8's language part (`[g8_lang]`, `g8 lang`), the Settings window's Look section by UI
//! Automation id (`[settings_look]`), where G8's churn and `g8 lang` pick themes, and G7 on the Settings
//! window (`[g7]`, in `g7`).
#![cfg(windows)]

use kx_module_api::ports::fits_iso;
use serde::Deserialize;

mod g7;

pub use g7::{G7, Move, Side};

use crate::config::GatesConfig;
use crate::fit::{held_fits, times, total};
use crate::g8lang::judge;
use crate::p7cfg::runs::end_ms;
use crate::p8cfg::wait;
use crate::uilook::{self, UiLook};

/// Memory reads after a settle besides one per switch: before the first switch, then those around the look change and
/// the clipboard panel.
pub const SETTLES: usize = 1 + judge::LOOK.len() + judge::CLIP.len();
/// Card picks of the look change: another theme, then the owner's.
const PICKS: usize = 2;
/// A Settings route's waits: for the window to open, for its theme cards, and for it to close.
pub const ROUTE_WAITS: usize = 3;
/// What joins an id's group and its part, as kx-ui's `res.uid` joins them.
pub const ID_JOIN: char = '.';

/// `[g8_lang]`: the languages, switches, waits and growth limit of `g8 lang`; times in ms.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct G8Lang {
    /// The languages by ISO 639 code, in switch order; each one's first installed layout is used.
    pub langs: Vec<String>,
    /// Switches in all, round `langs` from the first.
    pub switches: usize,
    /// Wait after each switch or step before memory or the keyboard's keys are read.
    pub settle_ms: u64,
    /// Wait past the running copy's `[ui] settings_give_back_ms` after the look change's Settings closed, and past its
    /// `clip_give_back_ms` after the panel's close, before each give-back reading.
    pub give_back_margin_ms: u64,
    /// Most commit growth over the switches after the first round, in MB (edge 19).
    pub growth_mb: f64,
    /// Longest wait for the clipboard panel to open or close.
    pub panel_wait_ms: u64,
}

impl G8Lang {
    /// The wait before the look change's give-back reading: Settings' own wait in the `[ui]` settings `ui`, which
    /// starts as its window closes, and the margin.
    pub fn look_give_ms(&self, ui: &UiLook) -> u64 {
        ui.settings_give_back_ms
            .saturating_add(self.give_back_margin_ms)
    }

    /// The wait before the panel's give-back reading: the panel's own wait in the `[ui]` settings `ui`, and the margin.
    pub fn clip_give_ms(&self, ui: &UiLook) -> u64 {
        ui.clip_give_back_ms
            .saturating_add(self.give_back_margin_ms)
    }

    /// Refuses fewer than two languages, a code that is no ISO 639 code or comes twice, no switch after the first
    /// round to judge, or a growth limit that is not above 0 and finite.
    fn check_values(&self) -> Result<(), String> {
        let langs = &self.langs;
        let twice = |i: usize| langs[..i].contains(&langs[i]);
        let bad = (0..langs.len()).any(|i| !fits_iso(&langs[i]) || twice(i));
        if langs.len() < 2 || bad {
            return Err("g8_lang.langs must name two or more ISO 639 codes, each once".into());
        }
        if self.switches <= langs.len() {
            return Err("g8_lang.switches must go past the first round of g8_lang.langs".into());
        }
        let most = self.growth_mb;
        if !most.is_finite() || most <= 0.0 {
            return Err("g8_lang.growth_mb must be above 0 and finite".into());
        }
        Ok(())
    }

    /// Refuses a wait outside 1 ms to `most_ms`, the mouse guard's limit.
    fn check_waits(&self, most_ms: u64) -> Result<(), String> {
        let waits = [
            ("g8_lang.settle_ms", self.settle_ms),
            ("g8_lang.give_back_margin_ms", self.give_back_margin_ms),
            ("g8_lang.panel_wait_ms", self.panel_wait_ms),
        ];
        waits.iter().try_for_each(|(k, ms)| wait(k, *ms, most_ms))
    }
}

/// `[settings_look]`: the Settings window's Look section by UI Automation id, and its waits in ms.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsLook {
    /// The rail's Look button.
    pub section: String,
    /// The theme cards' group; a card's id is this, a dot and its theme's id.
    pub card: String,
    /// The header's Close button.
    pub close: String,
    /// Longest wait for the window to show the cards, or to go.
    pub wait_ms: u64,
    /// Rest after each card pick past the running copy's `[ui] apply_ms`.
    pub pick_ms: u64,
}

impl SettingsLook {
    /// The UI Automation id of theme `theme`'s card.
    pub fn card_id(&self, theme: &str) -> String {
        format!("{}{ID_JOIN}{theme}", self.card)
    }

    /// Refuses an empty or shared id, or a window id with no group; the keyboard's Settings key comes from the board.
    fn check_ids(&self) -> Result<(), String> {
        // Each id, and whether it is a part within a group of the window.
        let ids = [
            ("section", &self.section, true),
            ("card", &self.card, false),
            ("close", &self.close, true),
        ];
        for (i, (key, id, part)) in ids.iter().enumerate() {
            let shared = ids[..i].iter().any(|(_, e, _)| e == id);
            if id.is_empty() || shared || (*part && !id.contains(ID_JOIN)) {
                return Err(format!(
                    "settings_look.{key} must be an id of its own, with its group"
                ));
            }
        }
        Ok(())
    }

    /// Refuses a wait outside 1 ms to `most_ms`, the mouse guard's limit.
    fn check_waits(&self, most_ms: u64) -> Result<(), String> {
        wait("settings_look.wait_ms", self.wait_ms, most_ms)?;
        wait("settings_look.pick_ms", self.pick_ms, most_ms)
    }
}

/// The time one Settings route of `cards` picks takes, counted generously: each pick's rest past Settings' write delay
/// `apply_ms`, and the open, section and close waits at their longest.
pub fn route_ms(s: &SettingsLook, cards: usize, apply_ms: u64) -> u64 {
    let picks = times(cards, s.pick_ms.saturating_add(apply_ms));
    total(&[picks, times(ROUTE_WAITS, s.wait_ms)])
}

/// The least time `g8 lang` holds the mouse: its cold start and warm-up, each switch and check switch with its wait and
/// settle, the other settles, the give-back waits, the look change's route with Settings' write delay, both from the
/// `[ui]` settings `ui`, and its copy's end.
pub fn lang_ms(c: &GatesConfig, ui: &UiLook) -> u64 {
    let (g, g8) = (&c.g8_lang, &c.g8);
    let switch = total(&[g8.layout_wait_ms, g.settle_ms]);
    total(&[
        g8.start_wait_ms,
        g8.warm_ms,
        times(g.switches.saturating_add(g.langs.len()), switch),
        times(SETTLES, g.settle_ms),
        g.look_give_ms(ui),
        g.clip_give_ms(ui),
        route_ms(&c.settings_look, PICKS, ui.apply_ms),
        end_ms(c),
    ])
}

/// Refuses P13 settings that could judge nothing, name no part of Settings, or wait past the mouse guard.
pub fn check(c: &GatesConfig) -> Result<(), String> {
    let most_ms = c.mouse_guard.limit_ms;
    c.g8_lang.check_values()?;
    c.g8_lang.check_waits(most_ms)?;
    c.settings_look.check_ids()?;
    c.settings_look.check_waits(most_ms)?;
    held_fits(c, "g8 lang", lang_ms(c, &uilook::shipped()?))?;
    g7::check(c)
}

#[cfg(test)]
mod tests;
