//! `icons.toml`: the icon each part shows, as a file name without its extension.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

mod chips;
mod clip;
mod fill;
mod settings;
mod snip;
mod tray;
mod voice;
mod voicepanel;

pub use chips::ChipsIcons;
pub use clip::ClipIcons;
pub use fill::FillIcons;
pub use settings::{SettingsIcons, SettingsListIcons};
pub use snip::SnipIcons;
pub use tray::TrayIcons;
pub use voice::VoiceIcons;
pub use voicepanel::VoicePanelIcons;

/// The top bar's buttons, the resize corner and the bubble.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BarIcons {
    /// Moves the keyboard.
    pub grip: String,
    /// The light or dark switch while light.
    pub mode: String,
    /// The same switch while dark.
    pub mode_on: String,
    /// One size smaller.
    pub smaller: String,
    /// One size larger.
    pub bigger: String,
    /// Shrinks the keyboard to the bubble.
    pub minimise: String,
    /// Hides the keyboard to the tray.
    pub close: String,
    /// The resize corner.
    pub corner: String,
    /// The bubble, which brings the keyboard back.
    pub bubble: String,
}

/// The D-pad's arrows and its Stop button.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DpadIcons {
    /// Scroll up.
    pub up: String,
    /// Scroll right.
    pub right: String,
    /// Scroll left.
    pub left: String,
    /// Scroll down.
    pub down: String,
    /// Stop scrolling.
    pub stop: String,
}

/// The language key's designs that show an icon, and the language list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LangIcons {
    /// The Cycle design's globe.
    pub cycle: String,
    /// The List design's chevron.
    pub list: String,
    /// The tick on the language list's current row.
    pub current: String,
}

/// A paged list's page buttons.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PageIcons {
    /// Back a page.
    pub back: String,
    /// On a page.
    pub on: String,
}

/// The notice banner's icon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeIcons {
    /// Before each notice's text.
    pub icon: String,
}

/// The shortcuts layer's own keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LayerIcons {
    /// The Next key, with its page dots under it.
    pub next: String,
}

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
    fn named(&self) -> [(&'static str, &str); 13] {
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

/// Every icon name, by the part that shows it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Icons {
    /// Named keys by board id; a key not listed shows a text label.
    pub keys: BTreeMap<String, String>,
    /// The shortcuts layer's keys by shortcut id; a shortcut not listed shows its name.
    pub shortcuts: BTreeMap<String, String>,
    /// The system key's icon by host name (ADR-0065); an empty name shows the key's word instead.
    pub system_key: BTreeMap<String, String>,
    /// The shortcuts layer's Next key.
    pub layer: LayerIcons,
    /// The top bar, the resize corner and the bubble.
    pub bar: BarIcons,
    /// The D-pad.
    pub dpad: DpadIcons,
    /// The language key and its list.
    pub lang: LangIcons,
    /// Paged lists.
    pub page: PageIcons,
    /// The notice banner.
    pub notice: NoticeIcons,
    /// The tray icon and its menu.
    pub tray: TrayIcons,
    /// The chip lane and its menu.
    pub words: WordsIcons,
    /// The selection strip's keycaps.
    pub chips: ChipsIcons,
    /// The clipboard panel.
    pub clip: ClipIcons,
    /// Quick-fill.
    pub fill: FillIcons,
    /// The dictation bar.
    pub voice: VoiceIcons,
    /// Snip's capture windows and editor.
    pub snip: SnipIcons,
    /// The Settings window's header.
    pub settings: SettingsIcons,
}

impl Icons {
    /// Every name with where it is used, such as `bar.grip` or `shortcuts.copy`.
    fn named(&self) -> Vec<(String, &str)> {
        let (b, d, l) = (&self.bar, &self.dpad, &self.lang);
        let fixed = [
            ("bar.grip", &b.grip),
            ("bar.mode", &b.mode),
            ("bar.mode_on", &b.mode_on),
            ("bar.smaller", &b.smaller),
            ("bar.bigger", &b.bigger),
            ("bar.minimise", &b.minimise),
            ("bar.close", &b.close),
            ("bar.corner", &b.corner),
            ("bar.bubble", &b.bubble),
            ("dpad.up", &d.up),
            ("dpad.right", &d.right),
            ("dpad.left", &d.left),
            ("dpad.down", &d.down),
            ("dpad.stop", &d.stop),
            ("lang.cycle", &l.cycle),
            ("lang.list", &l.list),
            ("lang.current", &l.current),
            ("layer.next", &self.layer.next),
            ("page.back", &self.page.back),
            ("page.on", &self.page.on),
            ("notice.icon", &self.notice.icon),
        ];
        let fixed = fixed.into_iter().chain(self.tray.named());
        let fixed = fixed.map(|(at, v)| (at.to_string(), v.as_str()));
        let panels = self.words.named().into_iter().chain(self.chips.named());
        let panels = panels.chain(self.clip.named()).chain(self.fill.named());
        let keys = by_id("keys", &self.keys);
        let system = by_id(SYSTEM_GROUP, &self.system_key).filter(|(_, n)| !n.is_empty());
        keys.chain(by_id("shortcuts", &self.shortcuts))
            .chain(system)
            .chain(fixed)
            .chain(panels.map(|(at, v)| (at.to_string(), v)))
            .chain(self.voice.named())
            .chain(self.voice.panel.named())
            .chain(self.snip.named())
            .chain(self.settings.named())
            .collect()
    }

    /// The file at icon key `at`, such as `system_key.macos`; `None` when none is named there or the name is empty.
    #[must_use]
    pub fn at(&self, at: &str) -> Option<&str> {
        self.named()
            .into_iter()
            .find_map(|(k, n)| (k == at).then_some(n))
    }

    /// Every icon name, once for each place that shows it.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.named().into_iter().map(|(_, n)| n).collect()
    }
}

/// The group of the system key's icons, by host name.
const SYSTEM_GROUP: &str = "system_key";

/// Each name in `m` by its id, with where it is used: `group.id`.
fn by_id<'a>(
    group: &'static str,
    m: &'a BTreeMap<String, String>,
) -> impl Iterator<Item = (String, &'a str)> {
    m.iter()
        .map(move |(k, v)| (format!("{group}.{k}"), v.as_str()))
}

/// True for a plain file name: lower-case ASCII letters, digits and `-`, never empty.
pub(crate) fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The checked icons in `text`; a name that is not a plain file name, or a host that is not a plain name, is refused
/// with where it is used.
pub(crate) fn parse(text: &str) -> Result<Icons, String> {
    let icons: Icons = toml::from_str(text).map_err(|e| e.to_string())?;
    let hosts = icons
        .system_key
        .keys()
        .map(|h| (format!("{SYSTEM_GROUP}.{h}"), h.as_str()));
    match icons
        .named()
        .into_iter()
        .chain(hosts)
        .find(|(_, n)| !plain(n))
    {
        Some((at, n)) => Err(format!(
            "{at}: {n:?} is not lower-case letters, digits and -"
        )),
        None => Ok(icons),
    }
}

#[cfg(test)]
mod tests;
