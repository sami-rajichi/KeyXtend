//! The Settings page's sizes (`tokens/settings.toml`, design/settings.css and settings-parts.css): its heading, rows,
//! footer and pager, and the row controls: the stepper, the switch, segments and the keycap of a row that opens.

use serde::{Deserialize, Serialize};

use crate::theme::FONT_WEIGHTS;

/// The page beside the rail, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsPage {
    /// The heading (.ph): height, the room under it, the gap between its parts.
    pub head_px: [f32; 3],
    /// The section's name's and a crumb's text sizes, and the gap between the name, the chevron and the crumb.
    pub heading_px: [f32; 3],
    /// The section's name's weight.
    pub heading_weight: u16,
    /// The heading's icon tile (.phi): side, icon.
    pub tile_px: [f32; 2],
    /// A page button (.pbtn): height, padding at the start and end, the gap, text, icon.
    pub button_px: [f32; 6],
    /// A row (--slot, --sgap): height, the gap between rows.
    pub slot_px: [f32; 2],
    /// A row's least height: a page holds fewer rows than `[ui] page_rows` before its rows go under it.
    pub slot_least_px: f32,
    /// A row's padding at the start and end, and the gap to its control.
    pub row_px: [f32; 3],
    /// A row's label and hint text sizes and the gap between them.
    pub label_px: [f32; 3],
    /// A row's label weight, and a crumb's.
    pub label_weight: u16,
    /// The lines a hint or a note takes at most; a row's label and hint take what its slot holds.
    pub hint_lines: u8,
    /// The footer (.pf): height, the room over it, the gap between its parts.
    pub foot_px: [f32; 3],
    /// The footer's note (.note): text, icon, the gap between them.
    pub note_px: [f32; 3],
    /// A pager button (.pgb): width, height, icon, and the gap between the pager's parts.
    pub pager_px: [f32; 4],
    /// The page number (.pgn): its least width and text size.
    pub number_px: [f32; 2],
    /// The page number's weight.
    pub number_weight: u16,
    /// How far the pager's centre may sit from the page's, as the tests check it.
    pub centre_px: f32,
    /// How far a text or a row's words may pass their box, as the tests check it.
    pub fit_px: f32,
    /// A row not live: its hint's or reason's opacity.
    pub off_hint_share: f32,
    /// The note under a row (.intro.dim): text size, padding above and below, padding at its sides.
    pub aside_px: [f32; 3],
}

/// A row's controls, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsControls {
    /// A stepper's or a choice's button (.stp .kc): side, icon, and the gap between the stepper's parts.
    pub step_px: [f32; 3],
    /// The value's well (.val): least width and height, padding at its sides, least room round its words' ink.
    pub well_px: [f32; 4],
    /// The value's and its range's text sizes.
    pub value_px: [f32; 2],
    /// The value's weight.
    pub value_weight: u16,
    /// A switch (.sw): its word's least width and size, the gap to its track.
    pub switch_px: [f32; 3],
    /// The flat track (.trk, .kn): width, height, line, knob, the knob's inset.
    pub track_px: [f32; 5],
    /// The latching keycap a sculpted or convex theme's switch is: width, height.
    pub latch_px: [f32; 2],
    /// A segment or chip (.sg): height, padding, padding when crowded, the gap, text, icon.
    pub segment_px: [f32; 6],
    /// From this many segments on, each takes the crowded padding (.seg.five).
    pub crowd: u8,
    /// The keycap of a row that opens something (.go): side, icon.
    pub go_px: [f32; 2],
    /// The shortcut example before a switch (.ctl, .combo): the gap to the switch, the gap between its parts, text.
    pub combo_px: [f32; 3],
    /// Its keycaps (.kk): height, least width, padding at the sides, the gap between icon and name, text, icon.
    pub chord_px: [f32; 6],
    /// Native's sunken selector: its padding, the gap between segments, how much rounder than a key it is, and the
    /// lit segment's bar: width, height, room under it.
    pub selector_px: [f32; 6],
    /// The lit segment's weight.
    pub selector_weight: u16,
    /// Dolch's switch: the well's width, height and corner, then the cap's side, room from the well's ends, corner
    /// and skirt.
    pub pit_px: [f32; 7],
    /// How much black darkens the plate for Dolch's well.
    pub pit_shade: f32,
}

/// The first weight outside 100 to 900, with its name.
pub(super) fn bad_weight(weights: &[(&'static str, u16)]) -> Result<(), String> {
    match weights.iter().find(|(_, w)| !FONT_WEIGHTS.contains(w)) {
        Some((n, w)) => Err(format!("shape: {n} {w} is not 100 to 900")),
        None => Ok(()),
    }
}

/// Refuses the first of `sizes` that is not above 0, and the first of `gaps` below 0, by name.
pub(super) fn bad_size(
    sizes: &[(&'static str, f32)],
    gaps: &[(&'static str, f32)],
) -> Result<(), String> {
    if let Some((n, v)) = sizes.iter().find(|(_, v)| !(v.is_finite() && *v > 0.0)) {
        return Err(format!("shape: {n} {v} must be above 0"));
    }
    match gaps.iter().find(|(_, v)| !(v.is_finite() && *v >= 0.0)) {
        Some((n, v)) => Err(format!("shape: {n} {v} must be 0 or more")),
        None => Ok(()),
    }
}

/// Refuses the first of `shares` that is not above 0 and at most 1, by name.
pub(super) fn bad_share(shares: &[(&'static str, f32)]) -> Result<(), String> {
    match shares.iter().find(|(_, v)| !(*v > 0.0 && *v <= 1.0)) {
        Some((n, v)) => Err(format!("shape: {n} {v} must be above 0 and at most 1")),
        None => Ok(()),
    }
}

/// Each value of each named list, by its list's name.
pub(super) fn named(lists: &[(&'static str, &[f32])]) -> Vec<(&'static str, f32)> {
    let mut out = Vec::new();
    for (n, values) in lists {
        out.extend(values.iter().map(|v| (*n, *v)));
    }
    out
}

impl SettingsPage {
    /// Refuses, naming the size: a weight outside 100 to 900, a drawn size of 0 or less, a gap below 0, no line, or a
    /// row's least height past its height.
    pub(super) fn check(&self) -> Result<(), String> {
        bad_weight(&[
            ("settings.page.heading_weight", self.heading_weight),
            ("settings.page.label_weight", self.label_weight),
            ("settings.page.number_weight", self.number_weight),
        ])?;
        if self.hint_lines == 0 {
            return Err("shape: settings.page.hint_lines 0 must be 1 or more".to_owned());
        }
        bad_share(&[("settings.page.off_hint_share", self.off_hint_share)])?;
        bad_size(&self.sizes(), &self.gaps())?;
        if self.slot_least_px > self.slot_px[0] {
            let least = self.slot_least_px;
            return Err(format!(
                "shape: settings.page.slot_least_px {least} must not pass slot_px"
            ));
        }
        Ok(())
    }

    /// Every drawn size, by name.
    fn sizes(&self) -> Vec<(&'static str, f32)> {
        let b = self.button_px;
        named(&[
            ("settings.page.head_px", &self.head_px[..1]),
            ("settings.page.heading_px", &self.heading_px[..2]),
            ("settings.page.tile_px", &self.tile_px),
            ("settings.page.button_px", &[b[0], b[4], b[5]]),
            ("settings.page.slot_px", &self.slot_px[..1]),
            ("settings.page.slot_least_px", &[self.slot_least_px]),
            ("settings.page.label_px", &self.label_px[..2]),
            ("settings.page.foot_px", &self.foot_px[..1]),
            ("settings.page.note_px", &self.note_px[..2]),
            ("settings.page.pager_px", &self.pager_px[..3]),
            ("settings.page.number_px", &self.number_px),
            ("settings.page.aside_px", &self.aside_px[..1]),
        ])
    }

    /// Every gap, padding and room, by name.
    fn gaps(&self) -> Vec<(&'static str, f32)> {
        named(&[
            ("settings.page.head_px", &self.head_px[1..]),
            ("settings.page.heading_px", &self.heading_px[2..]),
            ("settings.page.button_px", &self.button_px[1..4]),
            ("settings.page.slot_px", &self.slot_px[1..]),
            ("settings.page.row_px", &self.row_px),
            ("settings.page.label_px", &self.label_px[2..]),
            ("settings.page.foot_px", &self.foot_px[1..]),
            ("settings.page.note_px", &self.note_px[2..]),
            ("settings.page.pager_px", &self.pager_px[3..]),
            ("settings.page.centre_px", &[self.centre_px]),
            ("settings.page.fit_px", &[self.fit_px]),
            ("settings.page.aside_px", &self.aside_px[1..]),
        ])
    }
}

impl SettingsControls {
    /// Refuses, naming the size: a weight outside 100 to 900, a drawn size of 0 or less, a gap below 0, or no crowd.
    pub(super) fn check(&self) -> Result<(), String> {
        bad_weight(&[
            ("settings.controls.value_weight", self.value_weight),
            ("settings.controls.selector_weight", self.selector_weight),
        ])?;
        if self.crowd == 0 {
            return Err("shape: settings.controls.crowd 0 must be 1 or more".to_owned());
        }
        bad_share(&[("settings.controls.pit_shade", self.pit_shade)])?;
        bad_size(&self.sizes(), &self.gaps())
    }

    /// Every drawn size, by name.
    fn sizes(&self) -> Vec<(&'static str, f32)> {
        let (sg, sel, pit, ch) = (
            self.segment_px,
            self.selector_px,
            self.pit_px,
            self.chord_px,
        );
        named(&[
            ("settings.controls.step_px", &self.step_px[..2]),
            ("settings.controls.well_px", &self.well_px[..2]),
            ("settings.controls.value_px", &self.value_px),
            ("settings.controls.switch_px", &self.switch_px[..2]),
            ("settings.controls.track_px", &self.track_px[..4]),
            ("settings.controls.latch_px", &self.latch_px),
            ("settings.controls.segment_px", &[sg[0], sg[4], sg[5]]),
            ("settings.controls.go_px", &self.go_px),
            ("settings.controls.combo_px", &self.combo_px[2..]),
            ("settings.controls.chord_px", &[ch[0], ch[1], ch[4], ch[5]]),
            ("settings.controls.selector_px", &sel[3..5]),
            ("settings.controls.pit_px", &[pit[0], pit[1], pit[3]]),
        ])
    }

    /// Every gap, padding, corner and room, by name.
    fn gaps(&self) -> Vec<(&'static str, f32)> {
        let (sel, pit) = (self.selector_px, self.pit_px);
        named(&[
            ("settings.controls.step_px", &self.step_px[2..]),
            ("settings.controls.well_px", &self.well_px[2..]),
            ("settings.controls.switch_px", &self.switch_px[2..]),
            ("settings.controls.track_px", &self.track_px[4..]),
            ("settings.controls.segment_px", &self.segment_px[1..4]),
            ("settings.controls.combo_px", &self.combo_px[..2]),
            ("settings.controls.chord_px", &self.chord_px[2..4]),
            (
                "settings.controls.selector_px",
                &[sel[0], sel[1], sel[2], sel[5]],
            ),
            (
                "settings.controls.pit_px",
                &[pit[2], pit[4], pit[5], pit[6]],
            ),
        ])
    }
}
