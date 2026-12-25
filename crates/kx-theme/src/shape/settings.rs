//! The Settings window's sizes (`tokens/settings.toml`, design/settings.css and settings-data.js): its frame, header,
//! icon, header buttons, body and rail, the window icon's sides, the page, its controls and cards.

mod about;
mod cards;
mod langs;
mod lists;
mod parts;

use serde::{Deserialize, Serialize};

use super::settings_page::{SettingsControls, SettingsPage, bad_size, bad_weight};
pub use about::SettingsAbout;
pub use cards::{MiniFill, MiniKey, SettingsCards};
pub use langs::SettingsLangs;
pub use lists::SettingsLists;
pub use parts::{SettingsPreview, SettingsTiles};

/// The Settings window, in logical pixels; a normal window, so it never takes the keyboard's size.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsShape {
    /// The window: width, height.
    pub size_px: [f32; 2],
    /// The least window, which a smaller work area gets from its start: width, height.
    pub least_px: [f32; 2],
    /// The room the window keeps from each edge of the work area when it is cut to fit.
    pub edge_px: f32,
    /// The header's height.
    pub head_px: f32,
    /// The header's padding: start, end.
    pub head_pad_px: [f32; 2],
    /// The gap between the header's parts.
    pub head_gap_px: f32,
    /// Settings' icon in the header: its side.
    pub app_px: f32,
    /// The header line's text size.
    pub title_px: f32,
    /// The header line's weight, and a lit rail button's.
    pub title_weight: u16,
    /// A header button: width, height, icon.
    pub button_px: [f32; 3],
    /// The body: the gap between the rail and the page, and its padding at the sides and bottom.
    pub body_px: [f32; 2],
    /// The rail: width, gap between its buttons, a button's padding at the sides.
    pub rail_px: [f32; 3],
    /// A rail button's text size.
    pub rail_text_px: f32,
    /// The sides of the window's icon at 100 %, smallest first, each drawn at the screen's scale.
    pub icon_px: Vec<u16>,
    /// The side, in pixels, of the one for where a system asks for a large one.
    pub large_icon_px: u16,
    /// A rail button's icon and the gap to its name.
    pub rail_icon_px: [f32; 2],
    /// Native's lit rail button's bar at its start: width, height.
    pub rail_bar_px: [f32; 2],
    /// The page beside the rail.
    pub page: SettingsPage,
    /// A row's controls.
    pub controls: SettingsControls,
    /// A choice drawn as cards: the themes and the language key's designs.
    pub cards: SettingsCards,
    /// Arrange shortcuts' tiles.
    pub tiles: SettingsTiles,
    /// Keyboard parts' rows and preview.
    pub preview: SettingsPreview,
    /// The lists' rows, the typed line and a feature's status.
    pub lists: SettingsLists,
    /// Translate into's band, strip, tip, codes and tags.
    pub langs: SettingsLangs,
    /// The About page's card.
    pub about: SettingsAbout,
}

impl SettingsShape {
    /// Refuses, naming the size: a weight outside 100 to 900, a drawn size of 0 or less, or a gap or padding below 0,
    /// here, on the page, in a control, on a card, a tile, the preview, a list or the About page.
    pub(super) fn check(&self) -> Result<(), String> {
        self.check_frame()?;
        self.check_fit()?;
        self.check_icon()?;
        self.page.check()?;
        self.controls.check()?;
        self.cards.check()?;
        self.tiles.check()?;
        self.preview.check()?;
        self.lists.check()?;
        self.langs.check()?;
        self.about.check()
    }

    /// The frame's, header's and rail's sizes, as `check` refuses them.
    fn check_frame(&self) -> Result<(), String> {
        bad_weight(&[("settings.title_weight", self.title_weight)])?;
        let (size, button, rail) = (self.size_px, self.button_px, self.rail_px);
        let drawn = [
            ("settings.size_px", size[0]),
            ("settings.size_px", size[1]),
            ("settings.head_px", self.head_px),
            ("settings.app_px", self.app_px),
            ("settings.title_px", self.title_px),
            ("settings.button_px", button[0]),
            ("settings.button_px", button[1]),
            ("settings.button_px", button[2]),
            ("settings.rail_px", rail[0]),
            ("settings.rail_text_px", self.rail_text_px),
            ("settings.rail_icon_px", self.rail_icon_px[0]),
            ("settings.rail_bar_px", self.rail_bar_px[0]),
            ("settings.rail_bar_px", self.rail_bar_px[1]),
        ];
        let (pad, body) = (self.head_pad_px, self.body_px);
        let gaps = [
            ("settings.head_pad_px", pad[0]),
            ("settings.head_pad_px", pad[1]),
            ("settings.head_gap_px", self.head_gap_px),
            ("settings.body_px", body[0]),
            ("settings.body_px", body[1]),
            ("settings.rail_px", rail[1]),
            ("settings.rail_px", rail[2]),
            ("settings.rail_icon_px", self.rail_icon_px[1]),
        ];
        bad_size(&drawn, &gaps)
    }

    /// The window icon's sides, as `check` refuses them: none, a side of 0, or sides that do not rise to the large one.
    fn check_icon(&self) -> Result<(), String> {
        let sides = || self.icon_px.iter().copied().chain([self.large_icon_px]);
        let rising = sides().zip(sides().skip(1)).all(|(a, b)| a < b);
        if self.icon_px.first().is_some_and(|px| *px > 0) && rising {
            return Ok(());
        }
        let (some, large) = (&self.icon_px, self.large_icon_px);
        Err(format!(
            "shape: settings.icon_px {some:?} must rise from above 0 to settings.large_icon_px {large}"
        ))
    }

    /// The least window and the room from the work area's edges, as `check` refuses them: a least size of 0 or less,
    /// or past the window's, and a room below 0.
    fn check_fit(&self) -> Result<(), String> {
        let least = self.least_px;
        let drawn = [
            ("settings.least_px", least[0]),
            ("settings.least_px", least[1]),
        ];
        bad_size(&drawn, &[("settings.edge_px", self.edge_px)])?;
        if least.iter().zip(self.size_px).any(|(l, s)| *l > s) {
            return Err(format!(
                "shape: settings.least_px {least:?} must not pass settings.size_px"
            ));
        }
        Ok(())
    }
}
