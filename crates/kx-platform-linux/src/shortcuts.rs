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
use std::slice;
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

/// A chord, the key last, and the desktops that take it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Chord {
    keys: Vec<KeyName>,
    on: Vec<Desk>,
}

impl Chord {
    /// Its keys when `desk` takes it.
    fn at(&self, desk: Desk) -> Option<&Vec<KeyName>> {
        self.on.contains(&desk).then_some(&self.keys)
    }
}

/// One shortcut as TOML holds it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: ShortcutId,
    #[serde(default)]
    steps: Vec<Vec<KeyName>>,
    /// Sent in place of `steps` while the layout in use has not their last key's letter.
    foreign: Option<Chord>,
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

    /// Its steps on `desk`, whose layout has their last key's letter or not, as `typed` says.
    fn sent(&self, desk: Desk, typed: bool) -> &[Vec<KeyName>] {
        let foreign = self.foreign.as_ref().filter(|_| !typed);
        let keys = foreign.and_then(|f| f.at(desk));
        keys.map_or(&self.steps, slice::from_ref)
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
    history: Option<Chord>,
    #[serde(default)]
    terminal: BTreeMap<ShortcutId, ShortcutId>,
    bus_timeout_ms: u64,
    shortcuts: Vec<Entry>,
    files: Files,
    monitor: Monitor,
    emoji: Invoke,
}

/// The parsed tables: each shortcut in table order, the history chord, what a terminal sends instead, the file manager,
/// the system monitor, KDE's Emoji Selector, and each key name's keysym.
#[derive(Debug)]
pub(crate) struct Table {
    entries: Vec<Entry>,
    history: Option<Chord>,
    terminal: BTreeMap<ShortcutId, ShortcutId>,
    pub bus_timeout_ms: u64,
    pub files: Files,
    pub monitor: Monitor,
    pub emoji: Invoke,
    syms: BTreeMap<KeyName, u32>,
}

impl Table {
    /// Reads `shortcuts` against the key names `names`; `None` when either does not parse, a desktop has an id
    /// twice, a step is empty, a key name has no keysym, a shortcut has neither keys nor a call, or one a terminal sends
    /// is missing.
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
        let foreign = raw.shortcuts.iter().filter_map(|e| e.foreign.as_ref());
        let chords = raw.history.iter().chain(foreign).all(|c| keyed(&c.keys));
        let there = |id: &ShortcutId| {
            let has = |desk: Desk| raw.shortcuts.iter().any(|e| e.id == *id && e.on(desk));
            Desk::ALL.into_iter().all(has)
        };
        let terminal = raw.terminal.values().all(there);
        let ok = Desk::ALL.into_iter().all(once)
            && raw.shortcuts.iter().all(sound)
            && chords
            && terminal;
        ok.then_some(Self {
            entries: raw.shortcuts,
            history: raw.history,
            terminal: raw.terminal,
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
        self.history.as_ref()?.at(desk).cloned()
    }

    /// The id that does `id`'s work, a terminal's own while one is in front.
    fn meant<'a>(&'a self, id: &'a ShortcutId, terminal: bool) -> &'a ShortcutId {
        let own = self.terminal.get(id).filter(|_| terminal);
        own.unwrap_or(id)
    }

    /// Shortcut `id` on `desk`.
    fn find(&self, desk: Desk, id: &ShortcutId) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == *id && e.on(desk))
    }

    /// Key name `name`'s keysym.
    fn sym(&self, name: &KeyName) -> Option<u32> {
        self.syms.get(name).copied()
    }

    /// The keycode that types key name `name`'s keysym plainly in the layout in use at `here`.
    fn plain(&self, here: plan::Here<'_>, name: &KeyName) -> Option<u8> {
        here.map.base_key(self.sym(name)?, here.layout)
    }

    /// The keycode that types key name `name`'s keysym at `here`, else in another layout of its keymap.
    fn code(&self, here: plan::Here<'_>, name: &KeyName) -> Option<u8> {
        here.map.shortcut_key(self.sym(name)?, here.layout)
    }
}

#[cfg(test)]
mod tests;
