//! Translate into (`tokens/settings.toml [settings.langs]`, design/settings-parts.css .band, .strip, .tipb, .code and
//! .own): the band with the strip as it will look and Translate's tip, then each language's code and tag.

use serde::{Deserialize, Serialize};

use crate::shape::settings_page::{bad_size, bad_weight, named};

/// Translate into's parts, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsLangs {
    /// The band: height, the gap between its words and the strip, its padding at the sides, its words' widest width.
    pub band_px: [f32; 4],
    /// The strip: a keycap's height, and the room above it for the tip.
    pub strip_px: [f32; 2],
    /// The tip: padding above and at the sides, corner, text, the gap to the keycap, its arrow's size, and the arrow's
    /// place from the tip's end.
    pub tip_px: [f32; 7],
    /// A row's code: least width, height, padding at the sides, corner and text.
    pub code_px: [f32; 5],
    /// The code's weight.
    pub code_weight: u16,
    /// Your keyboard's tag: padding above and at the sides, and text.
    pub own_px: [f32; 3],
    /// The tag's weight.
    pub own_weight: u16,
    /// The chosen row's tick.
    pub tick_px: f32,
}

impl SettingsLangs {
    /// Refuses, naming the size: an odd weight, a drawn size of 0 or less, or a gap or padding below 0.
    pub(super) fn check(&self) -> Result<(), String> {
        bad_weight(&[
            ("settings.langs.code_weight", self.code_weight),
            ("settings.langs.own_weight", self.own_weight),
        ])?;
        let (band, strip, tip, code, own) = (
            self.band_px,
            self.strip_px,
            self.tip_px,
            self.code_px,
            self.own_px,
        );
        let sizes = named(&[
            ("settings.langs.band_px", &[band[0], band[3]]),
            ("settings.langs.strip_px", &strip[..1]),
            ("settings.langs.tip_px", &[tip[3], tip[5]]),
            ("settings.langs.code_px", &[code[0], code[1], code[4]]),
            ("settings.langs.own_px", &own[2..]),
            ("settings.langs.tick_px", &[self.tick_px]),
        ]);
        let gaps = named(&[
            ("settings.langs.band_px", &band[1..3]),
            ("settings.langs.strip_px", &strip[1..]),
            (
                "settings.langs.tip_px",
                &[tip[0], tip[1], tip[2], tip[4], tip[6]],
            ),
            ("settings.langs.code_px", &code[2..4]),
            ("settings.langs.own_px", &own[..2]),
        ]);
        bad_size(&sizes, &gaps)
    }
}
