//! Shortcuts by id on Linux (P15, ADR-0031): the compiled-in tables, each desktop's own list, each send planned as
//! presses of the keys that type the table's keysyms, and KDE's clipboard-history chord. The plans are pure and tested
//! everywhere; `service` sends them through the session's route, X11's or Wayland's.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux service sends shortcuts; tests cover the tables and plans everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod calls;
mod plan;
#[cfg(target_os = "linux")]
mod service;

#[cfg(target_os = "linux")]
pub use service::LinuxShortcuts;

use crate::Desktop;
use crate::bus::Ask;
use kx_module_api::ports::{KeyName, ShortcutId, ShortcutInfo, Step};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::LazyLock;

/// Each shortcut id with its steps, compiled in so it is never read from disk.
const SHORTCUTS: &str = include_str!("shortcuts.toml");
/// Each key name with its keysym.
const KEYNAMES: &str = include_str!("keynames.toml");

/// The shipped tables, parsed once; a test proves they parse.
pub(crate) static TABLE: LazyLock<Option<Table>> =
    LazyLock::new(|| Table::parse(SHORTCUTS, KEYNAMES));

/// A desktop as the table names it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Desk {
    Gnome,
    Kde,
    Other,
}

impl Desk {
    /// Every desktop.
    const ALL: [Self; 3] = [Self::Gnome, Self::Kde, Self::Other];
}

impl From<Desktop> for Desk {
    fn from(d: Desktop) -> Self {
        match d {
            Desktop::Gnome => Self::Gnome,
            Desktop::Kde => Self::Kde,
            Desktop::Other => Self::Other,
        }
    }
}

/// A desktop call that does a shortcut in place of its keys.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Call {
    /// Shows the home folder in the file manager.
    Files,
    /// Starts the system monitor.
    Monitor,
    /// Opens KDE's Emoji Selector by its shortcut's action, which no layout changes.
    Emoji,
}

/// How the file manager is asked, and where the home folder's path stands.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Files {
    pub ask: Ask,
    pub home: String,
}

/// A desktop shortcut's action, and how it is asked to run.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Invoke {
    pub shortcut: String,
    pub ask: Ask,
}

/// The programs that show what runs, the first installed one started, and how systemd is asked to.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Monitor {
    pub programs: Vec<PathBuf>,
    pub ask: Ask,
    pub unit: String,
    pub mode: String,
    pub exec: String,
    pub collect: String,
    pub collected: String,
}

/// The clipboard-history chord, the key last, and the desktops that have it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    keys: Vec<KeyName>,
    on: Vec<Desk>,
}

/// One shortcut as TOML holds it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: ShortcutId,
    #[serde(default)]
    steps: Vec<Vec<KeyName>>,
    /// Chords that ask the same of the desktop, which matches them by character; the first the layout types is sent.
    #[serde(default)]
    any: Vec<Vec<KeyName>>,
    call: Option<Call>,
    on: Option<Vec<Desk>>,
}

impl Entry {
    /// True when `desk` has this shortcut.
    fn on(&self, desk: Desk) -> bool {
        self.on.as_ref().is_none_or(|on| on.contains(&desk))
    }

    /// Its steps by name, each key last, as a tip names them.
    fn info(&self) -> ShortcutInfo {
        let step = |keys: &Vec<KeyName>| {
            let (key, held) = keys.split_last()?;
            Some(Step {
                held: held.to_vec(),
                key: key.clone(),
            })
        };
        let shown = self.steps.iter().chain(self.any.first());
        let steps = shown.filter_map(step).collect();
        ShortcutInfo {
            id: self.id.clone(),
            steps,
        }
    }
}

/// The shortcut table as TOML holds it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    history: Option<History>,
    bus_timeout_ms: u64,
    shortcuts: Vec<Entry>,
    files: Files,
    monitor: Monitor,
    emoji: Invoke,
}

/// The parsed tables: each shortcut in table order, the history chord, the file manager, the system monitor, KDE's
/// Emoji Selector, and each key name's keysym.
#[derive(Debug)]
pub(crate) struct Table {
    entries: Vec<Entry>,
    history: Option<History>,
    pub bus_timeout_ms: u64,
    pub files: Files,
    pub monitor: Monitor,
    pub emoji: Invoke,
    syms: BTreeMap<KeyName, u32>,
}

impl Table {
    /// Reads `shortcuts` against the key names `names`; `None` when either does not parse, a desktop has an id
    /// twice, a step is empty, a key name has no keysym, or a shortcut has neither keys nor a call.
    pub(crate) fn parse(shortcuts: &str, names: &str) -> Option<Self> {
        let syms: BTreeMap<KeyName, u32> = toml::from_str(names).ok()?;
        let raw: Raw = toml::from_str(shortcuts).ok()?;
        let once = |desk: Desk| {
            let mut ids = BTreeSet::new();
            let mut on = raw.shortcuts.iter().filter(|e| e.on(desk));
            on.all(|e| ids.insert(&e.id))
        };
        let keyed =
            |keys: &Vec<KeyName>| !keys.is_empty() && keys.iter().all(|k| syms.contains_key(k));
        let sound = |e: &Entry| {
            let mut keys = e.steps.iter().chain(&e.any).peekable();
            (e.call.is_some() || keys.peek().is_some()) && keys.all(keyed)
        };
        let history = raw.history.as_ref().is_none_or(|h| keyed(&h.keys));
        let ok = Desk::ALL.into_iter().all(once) && raw.shortcuts.iter().all(sound) && history;
        ok.then_some(Self {
            entries: raw.shortcuts,
            history: raw.history,
            bus_timeout_ms: raw.bus_timeout_ms,
            files: raw.files,
            monitor: raw.monitor,
            emoji: raw.emoji,
            syms,
        })
    }

    /// Every shortcut `desk` has, with its steps, in table order, but a call `able` says it cannot do here.
    pub(crate) fn known(&self, desk: Desk, able: impl Fn(Call) -> bool) -> Vec<ShortcutInfo> {
        self.entries
            .iter()
            .filter(|e| e.on(desk) && e.call.is_none_or(&able))
            .map(Entry::info)
            .collect()
    }

    /// The history chord's key names on `desk`, the key last; `None` where it has none.
    pub(crate) fn history_keys(&self, desk: Desk) -> Option<Vec<KeyName>> {
        let h = self.history.as_ref().filter(|h| h.on.contains(&desk))?;
        Some(h.keys.clone())
    }

    /// Shortcut `id` on `desk`.
    fn find(&self, desk: Desk, id: &ShortcutId) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == *id && e.on(desk))
    }

    /// Key name `name`'s keysym.
    fn sym(&self, name: &KeyName) -> Option<u32> {
        self.syms.get(name).copied()
    }

    /// The keycode that types key name `name`'s keysym at `here`, else in another layout of its keymap.
    fn code(&self, here: plan::Here<'_>, name: &KeyName) -> Option<u8> {
        here.map.shortcut_key(self.sym(name)?, here.layout)
    }
}

#[cfg(test)]
mod tests;
