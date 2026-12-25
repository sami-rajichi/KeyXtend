//! The simple way's note (P14, ADR-0108): a copy without the full powers its system could give says what it lacks and
//! how to add them, once a start while `[ui] simple_note` is on. Its Don't show again turns that off for good.

use super::Hub;
use kx_module_api::{Notice, NoticeAsk, keys};
use toml::Value;

/// The `[ui]` key of the note's switch, which names its Settings row too.
pub const SIMPLE_ROW: &str = "simple_note";

/// How a copy without full powers came to this PC, which picks the note's words.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SimpleWay {
    /// Installed the simple way: running the installer again can add full powers.
    Installed,
    /// A portable folder: installing with full powers adds them.
    Portable,
}

impl SimpleWay {
    /// Every way, so a check of a notice names them once.
    const ALL: [Self; 2] = [Self::Installed, Self::Portable];

    /// The note's text, by its notice key.
    const fn key(self) -> &'static str {
        match self {
            Self::Installed => keys::SIMPLE_INSTALLED,
            Self::Portable => keys::SIMPLE_PORTABLE,
        }
    }
}

impl Hub {
    /// Shows `way`'s note unless `[ui] simple_note` is off; the app asks once a start, after the `ui` module started.
    pub fn tell_simple(&self, way: SimpleWay) {
        if self.lock().settings.simple_note {
            self.notice(Notice {
                ask: Some(&NoticeAsk::GOT_IT_NO_MORE),
                ..Notice::plain(way.key())
            });
        }
    }

    /// Don't show again: the switch goes off through the module's own handle, and an open Settings window shows it.
    pub(super) fn hush_simple(&self) {
        if self.save_ui(SIMPLE_ROW, Value::Boolean(false), |s| s.simple_note = false) {
            self.settings_reword();
        }
    }
}

/// True when No on `notice`, its second button, is the simple way's Don't show again.
pub(super) fn hushes(notice: &Notice) -> bool {
    SimpleWay::ALL.iter().any(|way| way.key() == notice.key)
}
