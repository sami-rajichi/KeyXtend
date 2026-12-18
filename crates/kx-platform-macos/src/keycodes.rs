//! The board's scan codes as macOS virtual key codes, and the flags a key's events carry (P15): one table, read once and
//! tested everywhere.

use kx_module_api::ports::Scan;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("keycodes.toml");

/// The shipped key codes; a test proves the table parses.
pub(crate) static KEYCODES: LazyLock<Option<Keycodes>> = LazyLock::new(|| Keycodes::parse(TABLE));

/// A macOS virtual key code, which names a key by its place.
pub(crate) type Code = u16;

/// What a modifier key does.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Shift,
    Control,
    Option,
    Command,
}

impl Kind {
    /// Every kind, which the tests walk.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 4] = [Self::Shift, Self::Control, Self::Option, Self::Command];

    /// The mask an event's flags carry while this is held (`CGEventTypes.h`, `kCGEventFlagMask*`).
    pub(crate) const fn flag(self) -> u64 {
        match self {
            Self::Shift => 0x2_0000,
            Self::Control => 0x4_0000,
            Self::Option => 0x8_0000,
            Self::Command => 0x10_0000,
        }
    }
}

/// One modifier key: its code, what it does and the flag bit of its own side.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Modifier {
    key: Code,
    pub kind: Kind,
    side: u64,
}

impl Modifier {
    /// What an event's flags carry while this key is held.
    pub(crate) const fn flags(self) -> u64 {
        self.kind.flag() | self.side
    }
}

/// A flag that the events of `keys` carry of their own, modifiers or not.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mark {
    mask: u64,
    keys: Vec<Code>,
}

/// The table as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    keys: Vec<(u16, Code)>,
    iso: Vec<(u16, Code)>,
    marks: Vec<Mark>,
    modifiers: Vec<Modifier>,
}

/// Each scan code's virtual key code, on an ANSI keyboard and on an ISO one, the modifier keys, and the other marks.
#[derive(Debug)]
pub(crate) struct Keycodes {
    keys: BTreeMap<u16, Code>,
    iso: BTreeMap<u16, Code>,
    marks: Vec<Mark>,
    modifiers: Vec<Modifier>,
}

impl Keycodes {
    /// Reads the table; `None` when it does not parse, names a scan code twice, or swaps a key it does not have.
    fn parse(text: &str) -> Option<Self> {
        let raw: Raw = toml::from_str(text).ok()?;
        let (n, swaps) = (raw.keys.len(), raw.iso.len());
        let keys: BTreeMap<u16, Code> = raw.keys.into_iter().collect();
        let iso: BTreeMap<u16, Code> = raw.iso.into_iter().collect();
        let sound =
            keys.len() == n && iso.len() == swaps && iso.keys().all(|k| keys.contains_key(k));
        sound.then_some(Self {
            keys,
            iso,
            marks: raw.marks,
            modifiers: raw.modifiers,
        })
    }

    /// The virtual key code of `scan`, on an ISO keyboard when `iso`; `None` for a key macOS has no place for.
    pub(crate) fn code(&self, scan: Scan, iso: bool) -> Option<Code> {
        let swapped = iso.then(|| self.iso.get(&scan.code())).flatten();
        swapped.or_else(|| self.keys.get(&scan.code())).copied()
    }

    /// The modifier key `code` is, if it is one.
    pub(crate) fn modifier(&self, code: Code) -> Option<Modifier> {
        self.modifiers.iter().find(|m| m.key == code).copied()
    }

    /// What an event of key `code` carries of its own, whatever is held.
    pub(crate) fn marks(&self, code: Code) -> u64 {
        let on = self.marks.iter().filter(|m| m.keys.contains(&code));
        on.fold(0, |all, m| all | m.mask)
    }

    /// Every flag a plan says for itself: the modifier keys' and the marks.
    pub(crate) fn said(&self) -> u64 {
        let held = self.modifiers.iter().map(|m| m.flags());
        held.chain(self.marks.iter().map(|m| m.mask))
            .fold(0, |all, m| all | m)
    }

    /// The first key that holds `kind` down, the left one.
    pub(crate) fn key_of(&self, kind: Kind) -> Option<Code> {
        let mut all = self.modifiers.iter();
        all.find(|m| m.kind == kind).map(|m| m.key)
    }

    /// Every key's code on this shape of keyboard, in code order.
    pub(crate) fn codes(&self, iso: bool) -> Vec<Code> {
        let mut all: Vec<Code> = self
            .keys
            .keys()
            .filter_map(|&s| self.code(Scan::new(s), iso))
            .collect();
        all.sort_unstable();
        all
    }
}

#[cfg(test)]
mod tests;
