//! The theme tokens, compiled in: three themes in light and soft dark, the sizes, motion, icons and sounds they share,
//! and the look a face draws now, with contrast and high contrast. It has no Qt, so its tests run everywhere.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod accent;
pub mod assets;
mod common;
pub mod contrast;
pub mod drawn;
mod extras;
mod hc;
mod hosts;
mod icons;
mod look;
mod mode;
mod motion;
mod palette;
mod rgba;
mod ringmove;
mod shape;
pub mod sounds;
mod theme;
mod view;

pub use accent::{accent_fill, with_accent};
pub use common::Common;
pub use hc::{contrast_common, contrast_palette, hover_line};
pub use hosts::HostFonts;
pub use icons::{
    AppIcons, BarIcons, ChipsIcons, ClipIcons, DpadIcons, FillIcons, Icons, LangIcons, LayerIcons,
    PageIcons, SettingsIcons, SettingsListIcons, SnipIcons, TrayIcons, VoiceIcons,
};
pub use look::{Cap, Dpad, DpadRefs, Gradient, Look, SettingsShadows};
pub use mode::{Mode, ModeChoice, mode_for};
pub use motion::{Amounts, CLIP_MOVES, FILL_MOVES, MOVES, Motion, Motions, SHOWS, Timed};
pub use palette::{Palette, Shadow, Skirt};
pub use rgba::Rgba;
pub use ringmove::{RingAmounts, RingMotion};
pub use shape::{
    ClipShape, FillShape, MiniFill, MiniKey, SettingsAbout, SettingsCards, SettingsControls,
    SettingsLangs, SettingsLists, SettingsPage, SettingsPreview, SettingsShape, SettingsTiles,
    Shape, SnipShape, VoiceShape,
};
pub use theme::Theme;
pub use view::{LookChoice, LookView, look_view, reach};

use kx_module_api::HostOs;
use thiserror::Error;

/// Name of the motion file, for errors.
const MOTION_FILE: &str = "motion.toml";
/// Name of the sounds file, for errors.
const SOUNDS_FILE: &str = "sounds.toml";
/// The themes' parts in `tokens/themes/`, named once: the shared colours, then each theme in its Settings card's order.
macro_rules! theme_parts {
    ($($part:literal),+) => {
        /// The themes, their parts joined in order and compiled in, so the app reads nothing it draws from disk
        /// (ADR-0016).
        const THEMES: &str = concat!($(include_str!(concat!("../tokens/themes/", $part, ".toml"))),+);
        /// Each part with its name and file, in the order `THEMES` joins them, so an error names its file.
        const THEME_PARTS: &[theme::Part] = &[$(theme::Part {
            name: $part,
            file: concat!("themes/", $part, ".toml"),
            text: include_str!(concat!("../tokens/themes/", $part, ".toml")),
        }),+];
    };
}
theme_parts!("common", "native", "et66", "dolch");
/// `a, b, c`: the files of a joined set, for its errors.
macro_rules! listed {
    ($last:literal) => {
        $last
    };
    ($first:literal, $($rest:literal),+) => {
        concat!($first, ", ", listed!($($rest),+))
    };
}
/// A set of token files the loader joins in order, named once: the joined text compiled in, its files for errors, and
/// for the tests each file's name and text.
macro_rules! joined {
    ($text:ident, $names:ident, $files:ident: $($file:literal),+) => {
        const $text: &str = concat!($(include_str!(concat!("../tokens/", $file))),+);
        const $names: &str = listed!($($file),+);
        #[cfg(test)]
        const $files: &[(&str, &str)] = &[$(($file, include_str!(concat!("../tokens/", $file)))),+];
    };
}
// The shared sizes: the keyboard's, the panels', then Snip's and the Settings window's.
joined!(SHAPE, SHAPE_FILE, SHAPE_FILES: "shape.toml", "panels.toml", "snip.toml", "settings.toml");
/// The motion, compiled in.
const MOTION: &str = include_str!("../tokens/motion.toml");
// The icon names: the keyboard's, the panels', then Snip's and the Settings window's.
joined!(ICONS, ICONS_FILE, ICONS_FILES: "icons.toml", "panels_icons.toml", "snip_icons.toml", "settings_icons.toml");
/// The sound tokens' file, written once for `include_str!` and `SOUNDS_PATH`.
macro_rules! sounds_path {
    () => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/tokens/sounds.toml")
    };
}
/// Where the sound tokens sit, so kx-ui's build and the sound tool watch and read the file compiled in.
pub const SOUNDS_PATH: &str = sounds_path!();
/// The sound format, voices and events, compiled in.
const SOUNDS: &str = include_str!(sounds_path!());

/// A token file that does not load, and why; the texts name only tokens, never user data.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("{file}: {why}")]
pub struct ThemeError {
    /// The token file at fault.
    pub file: &'static str,
    /// What is wrong in it.
    pub why: String,
}

/// Every theme, in file order, and the colours, sizes, motion and icons they share.
#[derive(Debug, Clone, PartialEq)]
pub struct Themes {
    /// The themes, in the order Settings shows their cards and the debug churn steps them.
    pub list: Vec<Theme>,
    /// Shared colours.
    pub common: Common,
    /// Shared sizes.
    pub shape: Shape,
    /// Animations, full and reduced.
    pub motion: Motions,
    /// The icon each part shows.
    pub icons: Icons,
}

impl Themes {
    /// The shipped tokens, checked.
    ///
    /// # Errors
    /// A token file that does not parse or breaks a rule, named with the reason.
    pub fn shipped() -> Result<Self, ThemeError> {
        let at = |file| move |why| ThemeError { file, why };
        let (mut list, common) = theme::load(THEME_PARTS, THEMES)?;
        let shape = shape::parse(SHAPE).map_err(at(SHAPE_FILE))?;
        let motion = motion::parse(MOTION).map_err(at(MOTION_FILE))?;
        let icons = icons::parse(ICONS).map_err(at(ICONS_FILE))?;
        ringmove::fits(&shape.ring, &motion.full.ring.amount).map_err(at(SHAPE_FILE))?;
        for p in list.iter_mut().flat_map(|t| [&mut t.light, &mut t.dark]) {
            p.fade(shape.dim.share);
        }
        Ok(Self {
            list,
            common,
            shape,
            motion,
            icons,
        })
    }

    /// The themes as `host` draws them: each look takes that system's own fonts.
    #[must_use]
    pub fn on(mut self, host: HostOs) -> Self {
        for t in &mut self.list {
            t.look.on(host);
        }
        self
    }

    /// The theme with id `id`, if there is one.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&Theme> {
        self.list.iter().find(|t| t.look.id == id)
    }
}

#[cfg(test)]
mod tests;
