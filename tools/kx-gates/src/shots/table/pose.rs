//! What a scene has the test build hear of other programs, in place of the owner's own.

use serde::Deserialize;

/// The box in front, what the scroll pad finds, and what the app's own lists hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pose {
    /// The box in front takes a password.
    #[serde(default)]
    pub secret: bool,
    /// The text before its cursor, by its name among the language's words; none when it is empty.
    #[serde(default)]
    pub before: Option<String>,
    /// What the scroll pad finds; nothing when absent.
    #[serde(default)]
    pub page: Option<Paged>,
    /// What the test build's own lists hold, by their name in `[made]`; nothing when absent.
    #[serde(default)]
    pub lists: Option<String>,
    /// Each place of those lists holds a backup already.
    #[serde(default)]
    pub backed: bool,
    /// What the strip of small keys finds in the desk's line; nothing when absent.
    #[serde(default)]
    pub strip: Option<Strip>,
}

/// What the strip of small keys comes for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Strip {
    /// The marked words of the line.
    Marked,
    /// The caret after the text, as after a click there.
    Caret,
}

/// A page that the scroll pad finds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Paged {
    /// One without a place, so the pad draws no frame.
    Unseen,
    /// This thing on the desk.
    Thing(String),
}
