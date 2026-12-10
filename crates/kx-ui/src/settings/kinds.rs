//! The `[ui]` settings' named values: the backdrop, the press frame and the top bar's parts.

use kx_platform::ui::BackdropKind;
use serde::{Deserialize, Serialize};

/// What sits behind the keyboard's plate.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backdrop {
    /// A solid plate the UI draws.
    None,
    /// The system's Mica material.
    Mica,
    /// The system's frosted glass.
    Acrylic,
}

impl Backdrop {
    /// The port's name for this backdrop.
    #[must_use]
    pub fn kind(self) -> BackdropKind {
        match self {
            Self::None => BackdropKind::None,
            Self::Mica => BackdropKind::Mica,
            Self::Acrylic => BackdropKind::Acrylic,
        }
    }
}

/// When a pressed key types, against the frame that shows it pressed (ADR-0024 keys act at the press).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PressFrame {
    /// It types at once, and the press shows in the next frame after.
    After,
    /// It types once the frame showing the press is out, or after `press_frame_ms`.
    First,
    /// The frame showing the press is drawn at once, then it types.
    Now,
}

/// A top-bar part the user may hide from the Keyboard parts page; the grip, Minimise and Close always stay.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarPart {
    /// The size buttons: minus, plus, S, M and L.
    Sizes,
    /// The light or dark button.
    Mode,
    /// The word-actions button.
    WordMenu,
}

/// The `[ui]` key listing the hidden top-bar parts, which the Keyboard parts page writes.
pub const BAR_HIDE: &str = "bar_hide";

impl BarPart {
    /// Every part, in the order the Keyboard parts page lists them.
    pub const ALL: [Self; 3] = [Self::Sizes, Self::Mode, Self::WordMenu];

    /// True when hiding it frees one word chip: it sits beside the chip lane.
    #[must_use]
    pub const fn frees_chip(self) -> bool {
        matches!(self, Self::Sizes | Self::WordMenu)
    }
}

/// The word chips the `hidden` parts free beside the lane.
#[must_use]
pub fn freed(hidden: &[BarPart]) -> u8 {
    let count = hidden.iter().filter(|p| p.frees_chip()).count();
    u8::try_from(count).unwrap_or(u8::MAX)
}
