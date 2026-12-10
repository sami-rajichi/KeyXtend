//! The tray icon's drawing and its menu's items.

use serde::{Deserialize, Serialize};

/// The tray icon's drawing and its menu's items.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TrayIcons {
    /// Drawn on the tray icon.
    pub glyph: String,
    /// Show keyboard.
    pub show: String,
    /// Dictation, which opens the Voice panel.
    pub voice: String,
    /// Quit.
    pub quit: String,
    /// Snip, which opens the Snip panel.
    pub snip: String,
    /// Settings, which opens the Settings window.
    pub settings: String,
}

impl TrayIcons {
    /// Every name with where it is used, such as `tray.show`.
    pub(super) fn named(&self) -> [(&'static str, &String); 6] {
        [
            ("tray.glyph", &self.glyph),
            ("tray.show", &self.show),
            ("tray.voice", &self.voice),
            ("tray.quit", &self.quit),
            ("tray.snip", &self.snip),
            ("tray.settings", &self.settings),
        ]
    }
}
