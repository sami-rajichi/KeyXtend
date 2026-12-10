//! The Settings sub-pages that list items (`tokens/settings.toml [settings.lists]`, design/settings-parts.css .llist,
//! .lrow, .tile, .ck, .rm, .lineview, .fld, .chkline, .hintline, .stat and .rst): Apps that need real key presses,
//! Email endings with its typed line, and Features on or off.

use serde::{Deserialize, Serialize};

use crate::shape::settings_page::{bad_size, bad_weight, named};

/// The lists' parts, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsLists {
    /// A row: height, the gap between rows, padding at its sides and the gap between its parts.
    pub row_px: [f32; 4],
    /// A row's tile: width, height, corner and icon; an open app's own icon is asked at this icon size.
    pub tile_px: [f32; 4],
    /// A ticked row's box: side, corner, line and its check.
    pub tick_px: [f32; 4],
    /// Remove: height, padding at the start and end, the gap to its icon, text and icon.
    pub remove_px: [f32; 6],
    /// The typed line's card: padding, and the gap between its parts.
    pub line_px: [f32; 2],
    /// Its field: height, padding at the sides, the gap after the prefix, text, and the caret's and the line's width.
    pub field_px: [f32; 5],
    /// Its check: text, the gap to its icon, icon, and a refused check's band padding above and at the sides.
    pub check_px: [f32; 5],
    /// The check's weight.
    pub check_weight: u16,
    /// Its hint: text, the gap to its icon, and icon.
    pub hint_px: [f32; 3],
    /// A feature's status: text, the gap to its icon, icon, and its band's padding above and at the sides.
    pub status_px: [f32; 5],
    /// The status's weight.
    pub status_weight: u16,
    /// Try again: height, padding at the start and end, the gap to its icon, text, icon, and the gap before it.
    pub retry_px: [f32; 7],
}

impl SettingsLists {
    /// Refuses, naming the size: an odd weight, a drawn size of 0 or less, or a gap or padding below 0.
    pub(super) fn check(&self) -> Result<(), String> {
        bad_weight(&[
            ("settings.lists.check_weight", self.check_weight),
            ("settings.lists.status_weight", self.status_weight),
        ])?;
        bad_size(&self.sizes(), &self.gaps())
    }

    /// Each drawn size, by its token's name.
    fn sizes(&self) -> Vec<(&'static str, f32)> {
        let (row, tile, tick, rm) = (self.row_px, self.tile_px, self.tick_px, self.remove_px);
        let (field, check, hint) = (self.field_px, self.check_px, self.hint_px);
        let (status, retry) = (self.status_px, self.retry_px);
        named(&[
            ("settings.lists.row_px", &row[..1]),
            ("settings.lists.tile_px", &[tile[0], tile[1], tile[3]]),
            ("settings.lists.tick_px", &[tick[0], tick[2], tick[3]]),
            ("settings.lists.remove_px", &[rm[0], rm[4], rm[5]]),
            ("settings.lists.field_px", &[field[0], field[3], field[4]]),
            ("settings.lists.check_px", &[check[0], check[2]]),
            ("settings.lists.hint_px", &[hint[0], hint[2]]),
            ("settings.lists.status_px", &[status[0], status[2]]),
            ("settings.lists.retry_px", &[retry[0], retry[4], retry[5]]),
        ])
    }

    /// Each gap, padding and corner, by its token's name.
    fn gaps(&self) -> Vec<(&'static str, f32)> {
        let (row, tile, tick, rm) = (self.row_px, self.tile_px, self.tick_px, self.remove_px);
        let (field, check, hint) = (self.field_px, self.check_px, self.hint_px);
        let (status, retry) = (self.status_px, self.retry_px);
        named(&[
            ("settings.lists.row_px", &row[1..]),
            ("settings.lists.tile_px", &tile[2..3]),
            ("settings.lists.tick_px", &tick[1..2]),
            ("settings.lists.remove_px", &rm[1..4]),
            ("settings.lists.line_px", &self.line_px),
            ("settings.lists.field_px", &field[1..3]),
            ("settings.lists.check_px", &[check[1], check[3], check[4]]),
            ("settings.lists.hint_px", &hint[1..2]),
            (
                "settings.lists.status_px",
                &[status[1], status[3], status[4]],
            ),
            (
                "settings.lists.retry_px",
                &[retry[1], retry[2], retry[3], retry[6]],
            ),
        ])
    }
}
