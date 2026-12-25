//! The About page's card (`tokens/settings.toml [settings.about]`): the app's icon and its name beside it. The rest of
//! the page takes the rows' sizes.

use serde::{Deserialize, Serialize};

use crate::shape::settings_page::{bad_size, bad_weight};

/// The card, in logical pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsAbout {
    /// The app's icon: its side.
    pub app_px: f32,
    /// The app's name: its size.
    pub name_px: f32,
    /// The name's weight.
    pub name_weight: u16,
}

impl SettingsAbout {
    /// Refuses, naming it: an odd weight, or a size of 0 or less.
    pub(super) fn check(&self) -> Result<(), String> {
        bad_weight(&[("settings.about.name_weight", self.name_weight)])?;
        let sizes = [
            ("settings.about.app_px", self.app_px),
            ("settings.about.name_px", self.name_px),
        ];
        bad_size(&sizes, &[])
    }
}
