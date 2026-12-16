//! A theme's shape and type, shared by both modes: radii, gaps, fonts, glows, how caps are built, the D-pad's colours
//! and the Settings parts' shadows.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::hosts::HostFonts;
use crate::palette::{Palette, Shadow};
use crate::rgba::Rgba;
use crate::theme::FONT_WEIGHTS;

/// The largest font metric, as a share of the font's size; tall Arabic fonts reach about 1.4.
const METRIC_MAX: f32 = 2.0;

/// A two-way cap gradient: `lighten` mixes in white at the start, `darken` black at the end.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Gradient {
    /// Share of white at the start, 0 to 1.
    pub lighten: f32,
    /// Where the plain key colour sits, 0 to 1.
    pub mid_stop: f32,
    /// Share of black at the end, 0 to 1.
    pub darken: f32,
    /// Runs bottom to top instead of top to bottom.
    pub upward: bool,
}

impl Gradient {
    /// True when every share is 0 to 1.
    fn is_valid(&self) -> bool {
        [self.lighten, self.mid_stop, self.darken]
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
    }
}

/// How a key cap is built.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Cap {
    /// One flat colour; braces so that stray fields are refused too.
    Flat {},
    /// A convex face that flips its gradient when pressed.
    Convex {
        /// At rest.
        rest: Gradient,
        /// While pressed.
        pressed: Gradient,
    },
    /// A skirt in the skirt colour with a lighter top inset into it.
    Skirt {
        /// The top's gradient.
        top: Gradient,
        /// Top inset from the cap edge: top, right, bottom, left.
        top_inset_px: [f32; 4],
        /// The same while pressed.
        pressed_inset_px: [f32; 4],
        /// Corner radius of the top.
        top_radius_px: f32,
        /// Centred legends move up by this much, to the top's middle; corner legends sit in from the top instead.
        legend_lift_px: f32,
        /// How far a named key's label may run past the top onto the skirt, each side.
        label_spill_px: f32,
    },
}

impl Cap {
    /// Its gradients, for checks.
    fn gradients(&self) -> Vec<Gradient> {
        match self {
            Cap::Flat {} => Vec::new(),
            Cap::Convex { rest, pressed } => vec![*rest, *pressed],
            Cap::Skirt { top, .. } => vec![*top],
        }
    }

    /// A label may spill 0 or more, and never past the skirt: at most the top's smallest side inset.
    fn check_spill(&self) -> Result<(), String> {
        let Cap::Skirt {
            top_inset_px: t,
            pressed_inset_px: p,
            label_spill_px: v,
            ..
        } = self
        else {
            return Ok(());
        };
        let side = [t[1], t[3], p[1], p[3]]
            .into_iter()
            .fold(f32::INFINITY, f32::min);
        if v.is_finite() && (0.0..=side).contains(v) {
            return Ok(());
        }
        Err(format!(
            "label_spill_px {v} must be 0 to the side inset {side}"
        ))
    }
}

/// The D-pad's colours, as names of palette tokens.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DpadRefs {
    /// The four arrows.
    pub face: String,
    /// Their icons.
    pub ink: String,
    /// The arrow that is scrolling.
    pub on: String,
    /// Its icon.
    pub on_ink: String,
    /// The Stop button.
    pub stop: String,
    /// Its icon.
    pub stop_ink: String,
}

/// The D-pad's colours in one palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Dpad {
    /// The four arrows.
    pub face: Rgba,
    /// Their icons.
    pub ink: Rgba,
    /// The arrow that is scrolling.
    pub on: Rgba,
    /// Its icon.
    pub on_ink: Rgba,
    /// The Stop button.
    pub stop: Rgba,
    /// Its icon.
    pub stop_ink: Rgba,
}

impl DpadRefs {
    /// The colours these names give in `p`; an error names the first unknown token.
    ///
    /// # Errors
    /// The first name `p` has no colour for.
    pub fn resolve(&self, p: &Palette) -> Result<Dpad, String> {
        let c = |n: &str| p.get(n).ok_or_else(|| format!("dpad: no token {n:?}"));
        Ok(Dpad {
            face: c(&self.face)?,
            ink: c(&self.ink)?,
            on: c(&self.on)?,
            on_ink: c(&self.on_ink)?,
            stop: c(&self.stop)?,
            stop_ink: c(&self.stop_ink)?,
        })
    }
}

/// The shadows of the Settings parts a theme draws its own way (design/settings-parts.css), the same in both modes.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsShadows {
    /// Under the lit segment of Native's sunken selector.
    #[serde(default)]
    pub lift: Vec<Shadow>,
    /// Inside Dolch's switch well while off.
    #[serde(default)]
    pub pit: Vec<Shadow>,
    /// Inside the well while on.
    #[serde(default)]
    pub pit_on: Vec<Shadow>,
    /// Under the well's knob.
    #[serde(default)]
    pub knob: Vec<Shadow>,
}

/// A theme's shape and type, shared by both modes.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// Short id, such as `native`; its shown name is the translation `theme.<id>`.
    pub id: String,
    /// Key corner radius.
    pub key_radius_px: f32,
    /// Keyboard and panel corner radius.
    pub window_radius_px: f32,
    /// Gap between keys.
    pub gap_px: f32,
    /// Legend size.
    pub legend_px: f32,
    /// Legend size on modifiers.
    pub mod_legend_px: f32,
    /// Legend weight, 100 to 900.
    pub legend_weight: u16,
    /// Arabic legends are this much larger.
    pub arabic_scale: f32,
    /// The dictation bar's room: the lines it holds of a card's warning, then of a hint under a text, as this look's
    /// fonts wrap the longest shipped ones.
    pub room_lines: [u8; 2],
    /// Latin fonts, first found wins.
    pub latin_fonts: Vec<String>,
    /// Arabic fonts, first found wins.
    pub arabic_fonts: Vec<String>,
    /// Fonts for marks drawn on a dotted circle, first found wins; the Arabic fonts unless the theme names its own.
    #[serde(default)]
    pub mark_fonts: Vec<String>,
    /// The first Latin font's ascent, descent and cap height as shares of its size: where legends sit on a cap.
    pub font_metrics: [f32; 3],
    /// The fonts, metrics and key word size other systems draw this look with, by `HostOs` name; the ones above are
    /// Windows'.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hosts: BTreeMap<String, HostFonts>,
    /// Glow around a lit LED.
    pub led_glow_px: f32,
    /// Glow around a locked key, in the `on` colour; 0 for none.
    pub lock_glow_px: f32,
    /// Opacity of the lock glow's `on` colour, 0 to 1.
    pub lock_glow_mix: f32,
    /// How caps are built.
    pub cap: Cap,
    /// The Settings parts' shadows; none in high contrast, as effects are off.
    #[serde(default)]
    pub settings: SettingsShadows,
    /// Takes the system accent on Enter, on and locked keys when the user asks (`[ui] follow_accent`).
    pub accent: bool,
    /// The D-pad's colours.
    pub dpad: DpadRefs,
}

impl Look {
    /// Refuses shares outside 0 to 1, an odd weight, an accent on sculpted caps, a label spill past the skirt, odd font
    /// metrics on any system, a bar room with no warning or hint line, and D-pad names that `p` lacks.
    pub(crate) fn check(&self, p: &Palette) -> Result<(), String> {
        if !FONT_WEIGHTS.contains(&self.legend_weight) {
            let (w, lo, hi) = (self.legend_weight, FONT_WEIGHTS.start(), FONT_WEIGHTS.end());
            return Err(format!("legend_weight {w} is not {lo} to {hi}"));
        }
        let share = (0.0..=1.0).contains(&self.lock_glow_mix);
        if !share || !self.cap.gradients().iter().all(Gradient::is_valid) {
            return Err("lock_glow_mix and gradient shares must be 0 to 1".into());
        }
        if self.accent && matches!(self.cap, Cap::Skirt { .. }) {
            return Err("sculpted caps keep their skirt colours, so accent must be false".into());
        }
        self.cap.check_spill()?;
        check_metrics(self.font_metrics)?;
        self.check_hosts()?;
        if self.room_lines.contains(&0) {
            let n = self.room_lines;
            return Err(format!("room_lines {n:?} must be 1 or more each"));
        }
        self.dpad.resolve(p).map(|_| ())
    }
}

/// Font metrics are shares of 0 to `METRIC_MAX`, with the cap height no taller than the ascent.
pub(crate) fn check_metrics(m: [f32; 3]) -> Result<(), String> {
    let [ascent, _, cap] = m;
    let shares = m.iter().all(|x| (0.0..=METRIC_MAX).contains(x));
    if shares && cap <= ascent {
        return Ok(());
    }
    Err(format!(
        "font_metrics {m:?} must be 0 to {METRIC_MAX}, with the cap height at most the ascent"
    ))
}
