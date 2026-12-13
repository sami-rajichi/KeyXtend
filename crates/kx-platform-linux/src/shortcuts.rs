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
mod service;

#[cfg(target_os = "linux")]
pub use service::LinuxShortcuts;

use crate::Desktop;
use crate::inject::{Op, taps};
use crate::keycodes::Keycodes;
use crate::keymap::Keymap;
use kx_module_api::ports::{KeyName, Scan, ShortcutError, ShortcutId, ShortcutInfo, Step};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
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
}

/// The file manager's D-Bus names and how the home folder's URI is written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Files {
    pub bus: String,
    pub path: String,
    pub interface: String,
    pub method: String,
    pub home: String,
    pub scheme: String,
    pub keep: String,
    pub timeout_ms: u64,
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
    steps: Vec<Vec<KeyName>>,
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
        let steps = self.steps.iter().filter_map(step).collect();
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
    shortcuts: Vec<Entry>,
    files: Files,
}

/// The parsed tables: each shortcut in table order, the history chord, the file manager, and each key name's keysym.
#[derive(Debug)]
pub(crate) struct Table {
    entries: Vec<Entry>,
    history: Option<History>,
    pub files: Files,
    syms: BTreeMap<KeyName, u32>,
}

impl Table {
    /// Reads `shortcuts` against the key names `names`; `None` when either does not parse, an id is listed twice, a
    /// step is empty, a key name has no keysym, or a shortcut has neither keys nor a call.
    pub(crate) fn parse(shortcuts: &str, names: &str) -> Option<Self> {
        let syms: BTreeMap<KeyName, u32> = toml::from_str(names).ok()?;
        let raw: Raw = toml::from_str(shortcuts).ok()?;
        let ids: BTreeSet<&ShortcutId> = raw.shortcuts.iter().map(|e| &e.id).collect();
        let keyed =
            |keys: &Vec<KeyName>| !keys.is_empty() && keys.iter().all(|k| syms.contains_key(k));
        let sound =
            |e: &Entry| e.steps.iter().all(keyed) && (e.call.is_some() || !e.steps.is_empty());
        let history = raw.history.as_ref().is_none_or(|h| keyed(&h.keys));
        let ok = ids.len() == raw.shortcuts.len() && raw.shortcuts.iter().all(sound) && history;
        ok.then_some(Self {
            entries: raw.shortcuts,
            history: raw.history,
            files: raw.files,
            syms,
        })
    }

    /// Every shortcut `desk` has, with its steps, in table order.
    pub(crate) fn known(&self, desk: Desk) -> Vec<ShortcutInfo> {
        self.entries
            .iter()
            .filter(|e| e.on(desk))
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

    /// The keycode that types key name `name`'s keysym at `here`, else in another layout of its keymap.
    fn code(&self, here: Here<'_>, name: &KeyName) -> Option<u8> {
        here.map.shortcut_key(*self.syms.get(name)?, here.layout)
    }
}

/// Where a shortcut's keys are read: the desktop, the server's keymap and the layout in use.
#[derive(Copy, Clone)]
pub(crate) struct Here<'a> {
    pub desk: Desk,
    pub map: &'a Keymap,
    pub layout: u32,
}

/// What a send does: presses, or a desktop call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    /// Every step's presses, in order, with the latched keys around each.
    Keys(Vec<Op>),
    /// The call.
    Call(Call),
}

/// Plans `id` at `here` with the keycodes of the `latched` keys held around each step.
///
/// # Errors
/// `Unknown` for an id the desktop lacks, `Refused` with nothing sent when a key has no keycode here.
pub(crate) fn plan(
    t: &Table,
    here: Here<'_>,
    id: &ShortcutId,
    latched: &[u8],
) -> Result<Plan, ShortcutError> {
    let entry = t.find(here.desk, id).ok_or(ShortcutError::Unknown)?;
    if let Some(call) = entry.call {
        return Ok(Plan::Call(call));
    }
    let total = entry
        .steps
        .iter()
        .map(|s| 2 * (s.len() + latched.len()))
        .sum();
    let mut ops = Vec::new();
    for keys in &entry.steps {
        let codes: Option<Vec<u8>> = keys.iter().map(|k| t.code(here, k)).collect();
        let codes = codes.ok_or(ShortcutError::Refused { sent: 0, total })?;
        let (&key, held) = codes.split_last().ok_or(ShortcutError::Unknown)?;
        let mut all: Vec<u8> = Vec::new();
        for &c in latched.iter().chain(held) {
            if c != key && !all.contains(&c) {
                all.push(c);
            }
        }
        ops.extend(taps(&all, key));
    }
    Ok(Plan::Keys(ops))
}

/// True when `key` with exactly the `held` scans, in any order, is the desktop's history chord, read at `here`.
pub(crate) fn is_history(
    t: &Table,
    here: Here<'_>,
    codes: &Keycodes,
    held: &[Scan],
    key: Scan,
) -> bool {
    let names = t.history_keys(here.desk).unwrap_or_default();
    let Some((last, mods)) = names.split_last() else {
        return false;
    };
    let at = |n: &KeyName| t.code(here, n).and_then(|c| codes.scan(c)).map(Scan::code);
    let want: BTreeSet<Option<u16>> = mods.iter().map(at).collect();
    let have: BTreeSet<Option<u16>> = held.iter().map(|s| Some(s.code())).collect();
    at(last) == Some(key.code()) && want == have
}

/// The `file` URI of the absolute folder `path`, each byte outside the letters, digits and `files.keep` as %XX.
pub(crate) fn file_uri(files: &Files, path: &[u8]) -> Option<String> {
    if !path.starts_with(b"/") {
        return None;
    }
    let mut uri = files.scheme.clone();
    for &b in path {
        if b.is_ascii_alphanumeric() || files.keep.as_bytes().contains(&b) {
            uri.push(char::from(b));
        } else {
            let _ = write!(uri, "%{b:02X}");
        }
    }
    Some(uri)
}

#[cfg(test)]
mod tests;
