//! The cards a Settings choice shows as (`tokens/settings.toml [settings.cards]`, design/settings-parts.css .cards,
//! .tc, .chk, .mkb and .lkc): the themes, each with its keyboard in miniature, and the language key's designs.

use serde::{Deserialize, Serialize};

use crate::shape::settings_page::{bad_share, bad_size, bad_weight, named};

/// The cards, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsCards {
    /// How many row slots the cards take, with no head row above them.
    pub span: u8,
    /// The gap between cards, a card's padding, the gap between its parts, and how much rounder than a key it is.
    pub card_px: [f32; 4],
    /// A chosen card's ring.
    pub ring_px: f32,
    /// The card's name: its size and the room over it.
    pub name_px: [f32; 2],
    /// The name's weight.
    pub name_weight: u16,
    /// The line under the name: its size.
    pub line_px: f32,
    /// The lines it keeps at most.
    pub line_lines: u8,
    /// The chosen card's check: side, icon, inset from its corner.
    pub check_px: [f32; 3],
    /// A keyboard in miniature: height, padding, the gap between rows and between keys.
    pub mini_px: [f32; 3],
    /// Its corners: the plate's share of the window's, a key's share of a key's, and a key's least corner.
    pub mini_corner: [f32; 3],
    /// The share of a cap's insets a mini key keeps, so a sculpted skirt still shows.
    pub mini_cap: f32,
    /// Its rows of keys, each from the left.
    pub mini_rows: Vec<Vec<MiniKey>>,
    /// The language key on its card: width, height.
    pub lang_key_px: [f32; 2],
}

/// Keys side by side in a miniature row.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MiniKey {
    /// The colour each takes, with its skirt.
    pub fill: MiniFill,
    /// Each one's width, in keys.
    pub w: f32,
    /// How many there are.
    #[serde(default = "one")]
    pub n: u8,
}

/// A mini key's colour, by the palette's name; a sculpted theme has a skirt for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniFill {
    /// A letter key.
    Key,
    /// A modifier.
    KeyMod,
    /// Enter, in the accent.
    Enter,
    /// Esc and Backspace.
    Danger,
}

/// One key, when the row names no count.
const fn one() -> u8 {
    1
}

impl SettingsCards {
    /// Refuses, naming the size: an odd weight, no slots or lines, a row with no keys, a share outside 0 to 1, a drawn
    /// size of 0 or less, or a gap below 0.
    pub(super) fn check(&self) -> Result<(), String> {
        bad_weight(&[("settings.cards.name_weight", self.name_weight)])?;
        for (name, n) in [("span", self.span), ("line_lines", self.line_lines)] {
            if n == 0 {
                return Err(format!("shape: settings.cards.{name} 0 must be 1 or more"));
            }
        }
        let keys = self.mini_rows.iter().flatten();
        if self.mini_rows.iter().any(Vec::is_empty) || keys.clone().any(|k| k.n == 0) {
            return Err("shape: settings.cards.mini_rows needs a key in every row".to_owned());
        }
        let c = self.mini_corner;
        bad_share(&[
            ("settings.cards.mini_corner", c[0]),
            ("settings.cards.mini_corner", c[1]),
            ("settings.cards.mini_cap", self.mini_cap),
        ])?;
        let mut sizes = self.sizes();
        sizes.extend(keys.map(|k| ("settings.cards.mini_rows", k.w)));
        bad_size(&sizes, &self.gaps())
    }

    /// Every drawn size, by name.
    fn sizes(&self) -> Vec<(&'static str, f32)> {
        named(&[
            ("settings.cards.ring_px", &[self.ring_px]),
            ("settings.cards.name_px", &self.name_px[..1]),
            ("settings.cards.line_px", &[self.line_px]),
            ("settings.cards.check_px", &self.check_px[..2]),
            ("settings.cards.mini_px", &self.mini_px[..1]),
            ("settings.cards.lang_key_px", &self.lang_key_px),
        ])
    }

    /// Every gap, padding, corner and room, by name.
    fn gaps(&self) -> Vec<(&'static str, f32)> {
        named(&[
            ("settings.cards.card_px", &self.card_px),
            ("settings.cards.name_px", &self.name_px[1..]),
            ("settings.cards.check_px", &self.check_px[2..]),
            ("settings.cards.mini_px", &self.mini_px[1..]),
            ("settings.cards.mini_corner", &self.mini_corner[2..]),
        ])
    }
}
