//! Shortcuts by id on macOS (P15, ADR-0031): the compiled-in table, each send planned as presses of the keys that type
//! its letters in the layout in use. The plans are pure and tested everywhere; `mac` posts them.

#[cfg(target_os = "macos")]
mod mac;

#[cfg(target_os = "macos")]
pub use mac::MacShortcuts;

use crate::inject::{Op, taps};
use crate::keycodes::Code;
use crate::keymap::Keymap;
use kx_module_api::ports::{KeyName, ShortcutError, ShortcutId, ShortcutInfo, Step};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("shortcuts.toml");

/// The shipped table; a test proves it parses.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| Table::parse(TEXT));

/// What macOS opens in place of keys.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Call {
    /// The home folder in Finder.
    Files,
    /// Activity Monitor.
    Monitor,
}

/// Where each call goes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Places {
    pub home: String,
    pub monitor: PathBuf,
}

/// A named key: the one that types a character in the layout in use, or a fixed one.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
enum Key {
    Char(char),
    Code(Code),
}

/// One shortcut as TOML holds it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: ShortcutId,
    #[serde(default)]
    steps: Vec<Vec<KeyName>>,
    call: Option<Call>,
}

impl Entry {
    /// Its steps by name, each key last, as a tip names them.
    fn info(&self) -> ShortcutInfo {
        let step = |keys: &Vec<KeyName>| {
            let (key, held) = keys.split_last()?;
            let (held, key) = (held.to_vec(), key.clone());
            Some(Step { held, key })
        };
        ShortcutInfo {
            id: self.id.clone(),
            steps: self.steps.iter().filter_map(step).collect(),
        }
    }
}

/// The table: each shortcut in table order, the places and the key names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    shortcuts: Vec<Entry>,
    pub places: Places,
    keys: BTreeMap<KeyName, Key>,
}

/// What a shortcut does: keys to press, or a place to open.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    Keys(Vec<Op>),
    Call(Call),
}

impl Table {
    /// Reads the table; `None` when it does not parse, has an id twice, or a shortcut has an empty step, an unknown key
    /// or neither keys nor a call.
    fn parse(text: &str) -> Option<Self> {
        let t: Self = toml::from_str(text).ok()?;
        let mut ids = BTreeSet::new();
        let once = t.shortcuts.iter().all(|e| ids.insert(&e.id));
        let keyed = |s: &Vec<KeyName>| !s.is_empty() && s.iter().all(|k| t.keys.contains_key(k));
        let sound =
            |e: &Entry| e.steps.iter().all(keyed) && (e.call.is_some() == e.steps.is_empty());
        let ok = once && t.shortcuts.iter().all(sound);
        ok.then_some(t)
    }

    /// Every shortcut with its steps, in table order, but a call `able` says it cannot do here.
    pub(crate) fn known(&self, able: impl Fn(Call) -> bool) -> Vec<ShortcutInfo> {
        let here = |e: &&Entry| e.call.is_none_or(&able);
        self.shortcuts
            .iter()
            .filter(here)
            .map(Entry::info)
            .collect()
    }

    /// The plan of shortcut `id` on layout `map`, with the `latched` keys pressed around each step, a key held twice
    /// pressed once.
    ///
    /// # Errors
    /// `Unknown` for an id the table lacks, `Failed` when the layout has no key for one of its letters.
    pub(crate) fn plan(
        &self,
        map: &Keymap,
        id: &ShortcutId,
        latched: &[Code],
    ) -> Result<Plan, ShortcutError> {
        let entry = self.shortcuts.iter().find(|e| e.id == *id);
        let entry = entry.ok_or(ShortcutError::Unknown)?;
        if let Some(call) = entry.call {
            return Ok(Plan::Call(call));
        }
        let step = |keys: &Vec<KeyName>| {
            let codes: Option<Vec<Code>> = keys.iter().map(|k| self.code(map, k)).collect();
            let codes = codes?;
            let (&key, named) = codes.split_last()?;
            let mut held: Vec<Code> = Vec::new();
            for &k in latched.iter().chain(named) {
                if k != key && !held.contains(&k) {
                    held.push(k);
                }
            }
            Some(taps(&held, key))
        };
        let steps: Option<Vec<Vec<Op>>> = entry.steps.iter().map(step).collect();
        Ok(Plan::Keys(steps.ok_or(ShortcutError::Failed)?.concat()))
    }

    /// The key `name` is on layout `map`.
    fn code(&self, map: &Keymap, name: &KeyName) -> Option<Code> {
        match *self.keys.get(name)? {
            Key::Char(c) => map.shortcut(c),
            Key::Code(code) => Some(code),
        }
    }
}

#[cfg(test)]
mod tests;
