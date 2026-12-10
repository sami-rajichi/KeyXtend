//! The Settings sub-pages of the keyboard's parts (`tokens/settings.toml [settings.tiles]`, `[settings.preview]`,
//! design/settings-parts.css .grid, .stl, .nb, .pv and .mini): Arrange shortcuts' tiles and Keyboard parts' preview.

use serde::{Deserialize, Serialize};

use crate::shape::settings_page::{bad_size, bad_weight, named};

/// Arrange shortcuts' tiles, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsTiles {
    /// The grid's columns and rows.
    pub grid: [u8; 2],
    /// The gap between tiles.
    pub gap_px: f32,
    /// A tile: padding, the gap between its icon and name, its icon and its text.
    pub tile_px: [f32; 4],
    /// The tick's number: side, padding at its sides, text, inset from the tile's corner.
    pub badge_px: [f32; 4],
    /// The number's weight.
    pub badge_weight: u16,
    /// The line over the grid: text, the saved line's icon and the gap to it.
    pub intro_px: [f32; 3],
    /// The saved line's weight.
    pub intro_weight: u16,
    /// A footer action: height, padding at the start and end, the gap to its icon, text and icon.
    pub action_px: [f32; 6],
}

impl SettingsTiles {
    /// The tiles a page holds: the grid's columns times its rows.
    #[must_use]
    pub fn per_page(&self) -> usize {
        usize::from(self.grid[0]) * usize::from(self.grid[1])
    }

    /// Refuses, naming the size: an empty grid, an odd weight, a drawn size of 0 or less, or a gap below 0.
    pub(super) fn check(&self) -> Result<(), String> {
        if self.per_page() == 0 {
            return Err("shape: settings.tiles.grid needs a column and a row".to_owned());
        }
        bad_weight(&[
            ("settings.tiles.badge_weight", self.badge_weight),
            ("settings.tiles.intro_weight", self.intro_weight),
        ])?;
        let (t, b, i, a) = (self.tile_px, self.badge_px, self.intro_px, self.action_px);
        let sizes = named(&[
            ("settings.tiles.tile_px", &t[2..]),
            ("settings.tiles.badge_px", &[b[0], b[2]]),
            ("settings.tiles.intro_px", &i[..2]),
            ("settings.tiles.action_px", &[a[0], a[4], a[5]]),
        ]);
        let gaps = named(&[
            ("settings.tiles.gap_px", &[self.gap_px]),
            ("settings.tiles.tile_px", &t[..2]),
            ("settings.tiles.badge_px", &[b[1], b[3]]),
            ("settings.tiles.intro_px", &i[2..]),
            ("settings.tiles.action_px", &a[1..4]),
        ]);
        bad_size(&sizes, &gaps)
    }
}

/// Keyboard parts' rows and preview, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsPreview {
    /// A switch row's height on this page.
    pub row_px: f32,
    /// The panel: the gap between its parts, padding at the top and bottom, and at its sides.
    pub panel_px: [f32; 3],
    /// The miniature: width, the gap between its bar and body, padding at the top, sides and bottom.
    pub mini_px: [f32; 5],
    /// Its top bar: height and gap; a button's width, height, corner and icon.
    pub bar_px: [f32; 6],
    /// A size letter: width, text and the lit one's line.
    pub size_px: [f32; 3],
    /// A size letter's weight.
    pub size_weight: u16,
    /// A word chip: height, padding at its sides, corner and text.
    pub chip_px: [f32; 4],
    /// Its body: height, the gap between blocks, the gap between keys and a key's corner.
    pub body_px: [f32; 4],
    /// The main keys' columns and rows.
    pub keys: [u8; 2],
    /// The side block's keys' columns and rows.
    pub side_keys: [u8; 2],
    /// The side block: width, padding, corner, outline and the outline's offset.
    pub side_px: [f32; 5],
    /// The corner handle: side, overhang, icon.
    pub corner_px: [f32; 3],
    /// The line under it: text and the gap between its parts.
    pub note_px: [f32; 2],
}

impl SettingsPreview {
    /// Refuses, naming the size: a block with no keys, an odd weight, a drawn size of 0 or less, or a gap below 0.
    pub(super) fn check(&self) -> Result<(), String> {
        if self.keys.contains(&0) || self.side_keys.contains(&0) {
            return Err("shape: settings.preview needs keys in every block".to_owned());
        }
        bad_weight(&[("settings.preview.size_weight", self.size_weight)])?;
        let (mini, bar, size, chip, body, block) = (
            self.mini_px,
            self.bar_px,
            self.size_px,
            self.chip_px,
            self.body_px,
            self.side_px,
        );
        let sizes = named(&[
            ("settings.preview.row_px", &[self.row_px]),
            ("settings.preview.mini_px", &mini[..1]),
            ("settings.preview.bar_px", &[bar[0], bar[2], bar[3], bar[5]]),
            ("settings.preview.size_px", &size),
            ("settings.preview.chip_px", &[chip[0], chip[3]]),
            ("settings.preview.body_px", &body[..1]),
            ("settings.preview.side_px", &[block[0], block[3]]),
            (
                "settings.preview.corner_px",
                &[self.corner_px[0], self.corner_px[2]],
            ),
            ("settings.preview.note_px", &self.note_px[..1]),
        ]);
        let gaps = named(&[
            ("settings.preview.panel_px", &self.panel_px),
            ("settings.preview.mini_px", &mini[1..]),
            ("settings.preview.bar_px", &[bar[1], bar[4]]),
            ("settings.preview.chip_px", &chip[1..3]),
            ("settings.preview.body_px", &body[1..]),
            ("settings.preview.side_px", &[block[1], block[2], block[4]]),
            ("settings.preview.corner_px", &self.corner_px[1..2]),
            ("settings.preview.note_px", &self.note_px[1..]),
        ]);
        bad_size(&sizes, &gaps)
    }
}
