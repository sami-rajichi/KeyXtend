//! The Settings window's icons (design/settings-scene.js): the header's buttons, the page's buttons, notes and
//! controls, each section's icon, each button row's act, About's and the features' tiles, and the lists' parts.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The Settings window.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsIcons {
    /// The grip: click, move, click.
    pub grip: String,
    /// Minimise.
    pub minimise: String,
    /// Close.
    pub close: String,
    /// The page's Back.
    pub back: String,
    /// The page's Advanced.
    pub advanced: String,
    /// Between a page's name and its sub-page's.
    pub crumb: String,
    /// The footer's note that changes apply at once.
    pub applies: String,
    /// The footer's note that a newer version saved the section, so it reads only.
    pub newer: String,
    /// The footer's note a key brings up: Settings works by clicking only.
    pub click_only: String,
    /// The pager's back and a choice's previous.
    pub previous: String,
    /// The pager's on and a choice's next.
    pub next: String,
    /// A stepper's minus.
    pub minus: String,
    /// A stepper's plus.
    pub plus: String,
    /// The keycap of a row that opens a sub-page.
    pub go: String,
    /// The chosen card's check.
    pub chosen: String,
    /// Arrange shortcuts' Clear.
    pub clear: String,
    /// Arrange shortcuts' Save order.
    pub save: String,
    /// Arrange shortcuts' line once its order is saved.
    pub saved: String,
    /// Each section's icon, on the rail and the page's heading, by the section's id.
    pub sections: BTreeMap<String, String>,
    /// A button row's keycap, by the act it does.
    pub acts: BTreeMap<String, String>,
    /// The tile of each of the About page's rows, by the row's key.
    pub about: BTreeMap<String, String>,
    /// The lists' rows, actions, typed line and a feature's status.
    pub lists: SettingsListIcons,
    /// Each feature's tile on Features on or off, by its module's id.
    pub features: BTreeMap<String, String>,
}

/// The lists' icons: Apps that need real key presses, Email endings and its typed line, and Features on or off.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsListIcons {
    /// An app whose window shows no icon of its own.
    pub app: String,
    /// An email ending's tile.
    pub ending: String,
    /// A ticked row's check.
    pub ticked: String,
    /// Remove.
    pub remove: String,
    /// Add and Add (n).
    pub add: String,
    /// Cancel on the typed line.
    pub cancel: String,
    /// The typed line's check as it passes.
    pub ok: String,
    /// The typed line's check as it fails.
    pub bad: String,
    /// The typed line's hint: type it with the keyboard.
    pub typed: String,
    /// A feature's status while it is not running.
    pub waiting: String,
    /// A feature's status while it starts again.
    pub starting: String,
    /// Try again.
    pub retry: String,
}

impl SettingsListIcons {
    /// Every name with where it is used, such as `settings.lists.app`.
    fn named(&self) -> Vec<(String, &str)> {
        let all = [
            ("app", &self.app),
            ("ending", &self.ending),
            ("ticked", &self.ticked),
            ("remove", &self.remove),
            ("add", &self.add),
            ("cancel", &self.cancel),
            ("ok", &self.ok),
            ("bad", &self.bad),
            ("typed", &self.typed),
            ("waiting", &self.waiting),
            ("starting", &self.starting),
            ("retry", &self.retry),
        ];
        let all = all.into_iter();
        all.map(|(at, v)| (format!("settings.lists.{at}"), v.as_str()))
            .collect()
    }
}

impl SettingsIcons {
    /// Every name with where it is used, such as `settings.grip` or `settings.sections.look`.
    pub(super) fn named(&self) -> Vec<(String, &str)> {
        let fixed = [
            ("grip", &self.grip),
            ("minimise", &self.minimise),
            ("close", &self.close),
            ("back", &self.back),
            ("advanced", &self.advanced),
            ("crumb", &self.crumb),
            ("applies", &self.applies),
            ("newer", &self.newer),
            ("click_only", &self.click_only),
            ("previous", &self.previous),
            ("next", &self.next),
            ("minus", &self.minus),
            ("plus", &self.plus),
            ("go", &self.go),
            ("chosen", &self.chosen),
            ("clear", &self.clear),
            ("save", &self.save),
            ("saved", &self.saved),
        ];
        let fixed = fixed
            .into_iter()
            .map(|(at, v)| (format!("settings.{at}"), v.as_str()));
        let sections = super::by_id("settings.sections", &self.sections);
        fixed
            .chain(sections)
            .chain(super::by_id("settings.acts", &self.acts))
            .chain(super::by_id("settings.about", &self.about))
            .chain(self.lists.named())
            .chain(super::by_id("settings.features", &self.features))
            .collect()
    }
}
