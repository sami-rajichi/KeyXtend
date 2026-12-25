//! The chip lane's icons and its menu's.

use serde::{Deserialize, Serialize};

/// The chip lane: its chip kinds as the lane names them, the password note, the menu button and the menu's items.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WordsIcons {
    /// An email domain chip.
    pub domain: String,
    /// A known email chip.
    pub email: String,
    /// An email saved in Quick-fill's notebook, as a chip or a list row.
    pub saved: String,
    /// The More chip, which opens the email list.
    pub more: String,
    /// The Undo chip, which brings back the word just forgotten.
    pub undo: String,
    /// The password box note.
    pub locked: String,
    /// The password box's Quick-fill chip.
    pub fill: String,
    /// The menu button.
    pub menu: String,
    /// Forget a word, and the mark on each chip in forget mode.
    pub forget: String,
    /// Pause learning.
    pub pause: String,
    /// Resume learning.
    pub resume: String,
    /// Suggestions on or off.
    pub power: String,
    /// Cancel: ends forget mode, closes the menu or the email list.
    pub cancel: String,
}

impl WordsIcons {
    /// Every name with where it is used, such as `words.menu`.
    pub(super) fn named(&self) -> [(&'static str, &str); 13] {
        [
            ("words.domain", &self.domain),
            ("words.email", &self.email),
            ("words.saved", &self.saved),
            ("words.more", &self.more),
            ("words.undo", &self.undo),
            ("words.locked", &self.locked),
            ("words.fill", &self.fill),
            ("words.menu", &self.menu),
            ("words.forget", &self.forget),
            ("words.pause", &self.pause),
            ("words.resume", &self.resume),
            ("words.power", &self.power),
            ("words.cancel", &self.cancel),
        ]
    }
}
