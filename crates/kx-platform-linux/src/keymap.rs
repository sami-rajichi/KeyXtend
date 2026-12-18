//! A compiled keymap as plain data (P15): each key's keysym per layout and level, and the level each modifier mix
//! reaches, which xkbcommon fills on Linux and the layouts and typing read everywhere. Nothing here prints a character,
//! as a keymap read can show what is typed.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux layouts and typing read keymaps; tests cover them everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod compile;

#[cfg(target_os = "linux")]
pub(crate) use compile::{compile, from_text};

use kx_module_api::REDACTED_MARKER;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::sync::LazyLock;

/// The table's text.
const TEXT: &str = include_str!("keymap.toml");

/// The shipped table; a test proves it reads.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// Shift held, in a modifier mix.
pub(crate) const SHIFT: u8 = 1;
/// The third level (`AltGr`) held, in a modifier mix.
pub(crate) const LEVEL3: u8 = 2;
/// Caps Lock on, in a modifier mix.
pub(crate) const LOCK: u8 = 4;
/// How many modifier mixes a key records: every mix of the three above.
pub(crate) const MIXES: usize = 8;

/// The keymap table (`keymap.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    /// xkbcommon's names of the three modifiers.
    pub mods: Mods,
    /// The keysyms of the keys that hold Shift and the third level, and of Caps Lock.
    pub keys: ModKeys,
    /// The names compiled when X11 names none.
    pub defaults: Defaults,
    /// The letters each ligature a keysym types is spelled as.
    pub spelled: BTreeMap<char, String>,
    /// Dead keysyms and their characters.
    pub dead: Vec<Dead>,
}

/// xkbcommon's names of the modifiers a level depends on.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mods {
    pub shift: String,
    pub lock: String,
    pub level3: String,
}

/// The keysyms of the Shift and third-level keys, the typing pressing the first one a keymap has, and Caps Lock's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ModKeys {
    pub shift: Vec<u32>,
    pub level3: Vec<u32>,
    pub caps: u32,
}

impl ModKeys {
    /// The modifier mix a held key with base keysym `sym` adds: Shift, the third level or nothing.
    pub(crate) fn mix(&self, sym: u32) -> u8 {
        if self.shift.contains(&sym) {
            SHIFT
        } else if self.level3.contains(&sym) {
            LEVEL3
        } else {
            0
        }
    }
}

/// xkeyboard-config's default rules and model.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Defaults {
    pub rules: String,
    pub model: String,
}

/// A dead keysym, the character it shows, the one it types before Space, and its accented letters, each over its own
/// letter at the same place.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Dead {
    pub sym: u32,
    pub ch: char,
    pub space: char,
    #[serde(default)]
    pub typed: String,
    #[serde(default)]
    pub letters: String,
}

impl Table {
    /// The character dead keysym `sym` shows; `None` for any other keysym.
    pub(crate) fn dead(&self, sym: u32) -> Option<char> {
        self.row(sym).map(|d| d.ch)
    }

    /// The character dead keysym `sym` types before Space; `None` for any other keysym.
    pub(crate) fn spaced(&self, sym: u32) -> Option<char> {
        self.row(sym).map(|d| d.space)
    }

    /// The dead keysym and the letter that type accented letter `c`, one after the other; `None` for any other character.
    pub(crate) fn accent(&self, c: char) -> Option<(u32, char)> {
        self.dead.iter().find_map(|d| {
            let mut pairs = d.typed.chars().zip(d.letters.chars());
            pairs
                .find(|&(typed, _)| typed == c)
                .map(|(_, l)| (d.sym, l))
        })
    }

    /// What character `c` is typed as: its letters when it is a ligature, else itself.
    pub(crate) fn spell(&self, c: char) -> String {
        self.spelled
            .get(&c)
            .cloned()
            .unwrap_or_else(|| String::from(c))
    }

    /// Dead keysym `sym`'s row.
    fn row(&self, sym: u32) -> Option<&Dead> {
        self.dead.iter().find(|d| d.sym == sym)
    }
}

/// The XKB names a keymap is compiled from: rules, model, layouts, variants and options, layouts and variants
/// comma-split, as X11's `_XKB_RULES_NAMES` and `setxkbmap` hold them.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Rmlvo {
    pub rules: String,
    pub model: String,
    pub layout: String,
    pub variant: String,
    pub options: String,
}

/// Shows the layouts only, which are public, so a log can say which keymap failed.
impl fmt::Debug for Rmlvo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rmlvo({}({}))", self.layout, self.variant)
    }
}

/// One keysym a key gives: its number, the character it types, and whether it is dead, which shows its character and
/// waits for the next key.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) struct Sym {
    pub code: u32,
    pub ch: Option<char>,
    pub dead: bool,
}

/// Shows no keysym or character, as one can be a typed character.
impl fmt::Debug for Sym {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sym({REDACTED_MARKER})")
    }
}

/// One key in one layout: its keysym per level, and the level each modifier mix reaches.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Group {
    pub levels: Vec<Option<Sym>>,
    pub reach: [u8; MIXES],
}

impl Group {
    /// The level that gives `typed`, what the key types with Caps Lock on: `level`, or the one that holds it, added when
    /// none does, as Caps Lock lifts AZERTY's é to an É on no level of its key.
    pub(crate) fn lifted(&mut self, level: u8, typed: Sym) -> u8 {
        let own = self.levels.get(usize::from(level)).copied().flatten();
        if own.is_none_or(|s| s.code == typed.code) {
            return level;
        }
        let at = self.levels.iter().position(|s| *s == Some(typed));
        let at = at.unwrap_or_else(|| {
            self.levels.push(Some(typed));
            self.levels.len() - 1
        });
        u8::try_from(at).unwrap_or(level)
    }
}

/// One key: its own layouts, the first being layout 0. A layout past them wraps, as XKB's default `GroupsWrap` does.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Key {
    pub groups: Vec<Group>,
}

/// A keymap: its keys by X11 keycode, in order, and the X11 modifier masks of Shift, the third level and Caps Lock.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Keymap {
    pub keys: BTreeMap<u8, Key>,
    pub masks: [u16; 3],
}

/// The keyboard's state now: its group (the layout in use) and the modifier mix in effect.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Now {
    /// The effective group, which is the layout's place in the keymap.
    pub group: u32,
    /// Shift, the third level and Caps Lock as they act now.
    pub mix: u8,
}

impl Keymap {
    /// The modifier mix that the modifier state `mods` acts as, read through this keymap's masks.
    pub(crate) fn mix(&self, mods: u32) -> u8 {
        let has = |mask: u16| mask != 0 && mods & u32::from(mask) == u32::from(mask);
        let [shift, level3, caps] = self.masks;
        [(shift, SHIFT), (level3, LEVEL3), (caps, LOCK)]
            .into_iter()
            .filter(|&(mask, _)| has(mask))
            .fold(0, |m, (_, bit)| m | bit)
    }

    /// True when this keymap's layout `group` types as `other`'s layout `theirs`: each key that shows a character here
    /// gives the same keysyms there, alone and with Shift.
    pub(crate) fn types_like(&self, group: u32, other: &Self, theirs: u32) -> bool {
        let shows = |code: &u8| {
            let ch = self.sym(*code, group, 0).and_then(|s| s.ch);
            ch.is_some_and(|c| !c.is_control() && !c.is_whitespace())
        };
        let same = |code: u8| {
            [0, SHIFT]
                .into_iter()
                .all(|mix| self.sym(code, group, mix) == other.sym(code, theirs, mix))
        };
        let keys: Vec<u8> = self.keys.keys().copied().filter(shows).collect();
        !keys.is_empty() && keys.into_iter().all(same)
    }

    /// Key `code` in `layout`, wrapped into the key's own layouts.
    fn group(&self, code: u8, layout: u32) -> Option<&Group> {
        let groups = &self.keys.get(&code)?.groups;
        let len = u32::try_from(groups.len()).ok().filter(|&n| n > 0)?;
        groups.get(usize::try_from(layout % len).ok()?)
    }

    /// The keysym key `code` gives in `layout` with modifier mix `mix`; `None` when it gives none.
    pub(crate) fn sym(&self, code: u8, layout: u32, mix: u8) -> Option<Sym> {
        let group = self.group(code, layout)?;
        let level = group.reach.get(usize::from(mix))?;
        group.levels.get(usize::from(*level)).copied().flatten()
    }

    /// The first key whose base level in `layout` is keysym `sym`, such as Shift's or a shortcut's letter.
    pub(crate) fn base_key(&self, sym: u32, layout: u32) -> Option<u8> {
        let base = |&code: &u8| self.sym(code, layout, 0).is_some_and(|s| s.code == sym);
        self.keys.keys().copied().find(base)
    }

    /// The keymap's layouts, by number.
    pub(crate) fn layouts(&self) -> Range<u32> {
        let most = self.keys.values().map(|k| k.groups.len()).max();
        0..u32::try_from(most.unwrap_or_default()).unwrap_or_default()
    }

    /// The first key whose base level is keysym `sym` in `layout`, else in the keymap's other layouts in order, as apps
    /// read a shortcut's letter on a layout without it, such as Arabic.
    pub(crate) fn shortcut_key(&self, sym: u32, layout: u32) -> Option<u8> {
        let others = self.layouts().filter(|&l| l != layout);
        std::iter::once(layout)
            .chain(others)
            .find_map(|l| self.base_key(sym, l))
    }
}

#[cfg(test)]
pub(crate) mod tests;
