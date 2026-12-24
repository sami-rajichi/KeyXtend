//! The windows of the test build whose parts are measured.

use serde::Deserialize;

/// Whose window a view belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Host {
    /// The keyboard.
    Keyboard,
    /// Settings.
    Settings,
    /// The clipboard history's panel.
    Clip,
    /// Quick-fill's panel.
    Fill,
    /// The strip of small keys by a marked text.
    Strip,
    /// The banner over the keyboard.
    Notice,
    /// The menu of the tray's icon.
    Menu,
    /// The bubble that stands for a minimised keyboard.
    Bubble,
    /// The label of the key under the pointer.
    Tip,
    /// The dictation bar.
    VoiceBar,
    /// The Voice panel.
    Voice,
    /// Snip's bar at the top of the frozen screen.
    SnipBar,
    /// Its small keys under the part that is taken.
    SnipStrip,
    /// Its question before one goes that was not kept.
    SnipAsk,
    /// Its bar over a part that is recorded.
    SnipRecord,
    /// Its window in which one draws.
    SnipEditor,
    /// Its panel over the keyboard.
    SnipPanel,
}

impl Host {
    /// Those that come up by themselves beside the keyboard, a text or a click, so nothing but their views says where their
    /// parts lie.
    pub const POPS: [Self; 15] = [
        Self::Clip,
        Self::Fill,
        Self::Strip,
        Self::Notice,
        Self::Menu,
        Self::Bubble,
        Self::Tip,
        Self::VoiceBar,
        Self::Voice,
        Self::SnipBar,
        Self::SnipStrip,
        Self::SnipAsk,
        Self::SnipRecord,
        Self::SnipEditor,
        Self::SnipPanel,
    ];
    /// Those of them that stand by the part that Snip takes, not by the keyboard, so their views tell their place too.
    pub const SNAPS: [Self; 5] = [
        Self::SnipBar,
        Self::SnipStrip,
        Self::SnipAsk,
        Self::SnipRecord,
        Self::SnipEditor,
    ];

    /// Its window's title by its text's key; none for the keyboard, which is known without one.
    pub fn title(self) -> Option<&'static str> {
        match self {
            Self::Keyboard => None,
            Self::Settings => Some("window.settings"),
            Self::Clip => Some("window.clip"),
            Self::Fill => Some("window.fill"),
            Self::Strip => Some("sel.name"),
            Self::Notice => Some("window.notice"),
            Self::Menu => Some("window.menu"),
            Self::Bubble => Some("window.bubble"),
            Self::Tip => Some("window.tip"),
            Self::VoiceBar => Some("window.voice"),
            Self::Voice => Some("window.voice-panel"),
            Self::SnipBar => Some("window.snip-bar"),
            Self::SnipStrip => Some("window.snip-strip"),
            Self::SnipAsk => Some("window.snip-ask"),
            Self::SnipRecord => Some("window.snip-record"),
            Self::SnipEditor => Some("window.snip-editor"),
            Self::SnipPanel => Some("window.snip-panel"),
        }
    }

    /// It is one of `POPS`.
    pub fn pops(self) -> bool {
        Self::POPS.contains(&self)
    }

    /// It is one of `SNAPS`.
    pub fn snaps(self) -> bool {
        Self::SNAPS.contains(&self)
    }

    /// It is as large as the keyboard's own size makes it.
    pub fn grows(self) -> bool {
        !self.snaps() && !matches!(self, Self::Menu | Self::Bubble | Self::Tip)
    }
}
