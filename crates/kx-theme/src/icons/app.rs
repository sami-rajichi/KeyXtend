//! The app's own icon: its drawings, which hold their own colours, so nothing draws them in a tint.

use serde::{Deserialize, Serialize};

/// The app's icon and Settings', each with a simpler drawing for few pixels. The tray, the bubble, the notices and
/// Settings show them, and `cargo xtask icons` makes every system's files from them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AppIcons {
    /// Both keycaps.
    pub full: String,
    /// The X keycap alone, for few pixels.
    pub small: String,
    /// Settings: both keycaps with a gear.
    pub gear: String,
    /// Settings for few pixels: the X keycap with a gear.
    pub gear_small: String,
    /// A picture of fewer pixels than this takes the small drawing, in the app and in the files xtask makes.
    pub small_below: u16,
}

impl AppIcons {
    /// Every name with where it is used, such as `app.gear`.
    pub(super) fn named(&self) -> [(&'static str, &str); 4] {
        [
            ("app.full", &self.full),
            ("app.small", &self.small),
            ("app.gear", &self.gear),
            ("app.gear_small", &self.gear_small),
        ]
    }

    /// Refuses a size no picture is below, which would leave the small drawings unused.
    pub(super) fn check(&self) -> Result<(), String> {
        if self.small_below == 0 {
            return Err("app.small_below must be above 0".to_owned());
        }
        Ok(())
    }
}
