//! A layout's keys as macOS types them (P15): each virtual key code in each modifier mix, read once from the layout's own
//! table, then used for labels, text and shortcuts alike, so all three agree. Pure; `layouts` reads the real ones.

use crate::keycodes::{Code, Kind};
use kx_module_api::REDACTED_MARKER;
use kx_module_api::ports::{KeyChars, Slot};
use std::collections::BTreeMap;
use std::fmt;

/// The modifiers a key is read with.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Mix {
    Plain,
    Shift,
    Option,
    ShiftOption,
    Caps,
    CapsShift,
    /// Command, as a menu reads its shortcuts: an Arabic layout types Latin letters here.
    Command,
}

impl Mix {
    /// Every mix a layout is read in.
    pub(crate) const ALL: [Self; 7] = [
        Self::Plain,
        Self::Shift,
        Self::Option,
        Self::ShiftOption,
        Self::Caps,
        Self::CapsShift,
        Self::Command,
    ];

    /// The mixes text is typed with, fewest keys first.
    const TYPED: [Self; 4] = [Self::Plain, Self::Shift, Self::Option, Self::ShiftOption];

    /// The modifier keys held for this mix; Caps Lock is a state, not a held key.
    pub(crate) const fn held(self) -> &'static [Kind] {
        match self {
            Self::Plain | Self::Caps => &[],
            Self::Shift | Self::CapsShift => &[Kind::Shift],
            Self::Option => &[Kind::Option],
            Self::ShiftOption => &[Kind::Shift, Kind::Option],
            Self::Command => &[Kind::Command],
        }
    }

    /// True while Caps Lock is on in this mix.
    pub(crate) const fn caps(self) -> bool {
        matches!(self, Self::Caps | Self::CapsShift)
    }

    /// The mix of the held modifier `kinds`, where Control and Command win as they type a shortcut.
    fn of(kinds: &[Kind]) -> Self {
        let has = |k| kinds.contains(&k);
        match (has(Kind::Shift), has(Kind::Option)) {
            _ if has(Kind::Command) || has(Kind::Control) => Self::Command,
            (true, true) => Self::ShiftOption,
            (true, false) => Self::Shift,
            (false, true) => Self::Option,
            (false, false) => Self::Plain,
        }
    }
}

/// What a key types in one mix: its text, or a dead key's accent as it stands alone.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Typed {
    pub text: String,
    pub dead: bool,
}

/// Shows whether it is a dead key only, as the text may be what the user typed.
impl fmt::Debug for Typed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.dead { "Dead" } else { "Typed" };
        write!(f, "{kind}({REDACTED_MARKER})")
    }
}

/// How text is pressed on a layout: the keys in order, each with its mix.
pub(crate) type Presses = Vec<(Code, Mix)>;

/// One layout's keys, each by its code and mix; a key that types nothing is left out.
#[derive(Debug, Default)]
pub(crate) struct Keymap(BTreeMap<(Mix, Code), Typed>);

impl Keymap {
    /// The keymap `read` gives for each of `codes` in each mix.
    pub(crate) fn new(codes: &[Code], read: impl Fn(Code, Mix) -> Option<Typed>) -> Self {
        let each = Mix::ALL
            .into_iter()
            .flat_map(|m| codes.iter().map(move |&c| (m, c)));
        Self(
            each.filter_map(|(m, c)| Some(((m, c), read(c, m)?)))
                .collect(),
        )
    }

    /// What key `code` types in `mix`.
    pub(crate) fn typed(&self, code: Code, mix: Mix) -> Option<&Typed> {
        self.0.get(&(mix, code))
    }

    /// What key `code` shows in each slot: a visible character, or a dead key's accent. Option shows only where it
    /// types other than the plain key, as `AltGr` does elsewhere (P3).
    pub(crate) fn chars(&self, code: Code) -> KeyChars {
        let mut chars = KeyChars::default();
        let plain = self.typed(code, Mix::Plain);
        for slot in Slot::ALL {
            let typed = self.typed(code, mix(slot));
            let own = slot != Slot::AltGr || typed != plain;
            let Some(t) = typed.filter(|t| own && (t.dead || visible(&t.text))) else {
                continue;
            };
            text_of(&mut chars, slot).clone_from(&t.text);
            if t.dead {
                chars.dead.push(slot);
            }
        }
        chars
    }

    /// True when key `code` types anything with the modifiers `held` down, even a control such as Return's.
    pub(crate) fn types_any(&self, code: Code, held: &[Kind]) -> bool {
        self.typed(code, Mix::of(held)).is_some()
    }

    /// The keys that type `c`: one key with the fewest modifiers, else a dead key then `space`; `None` when the layout
    /// has neither.
    pub(crate) fn press(&self, c: char, space: Code) -> Option<Presses> {
        let one = self.key(&Mix::TYPED, |t| !t.dead && is(t, c));
        let dead = || {
            Some(vec![
                self.key(&Mix::TYPED, |t| t.dead && is(t, c))?,
                (space, Mix::Plain),
            ])
        };
        one.map(|key| vec![key]).or_else(dead)
    }

    /// The key a menu shortcut on `c` is: by what it types with Command held, else plainly.
    pub(crate) fn shortcut(&self, c: char) -> Option<Code> {
        let key = self.key(&[Mix::Command, Mix::Plain], |t| !t.dead && is(t, c));
        key.map(|(code, _)| code)
    }

    /// The first key `wanted` takes, its mixes tried in the order `mixes`.
    fn key(&self, mixes: &[Mix], wanted: impl Fn(&Typed) -> bool) -> Option<(Code, Mix)> {
        let in_mix = |m: Mix| self.0.range((m, Code::MIN)..=(m, Code::MAX));
        let mut all = mixes.iter().flat_map(|&m| in_mix(m));
        all.find(|(_, t)| wanted(t)).map(|(&(m, c), _)| (c, m))
    }
}

/// True when `t` types exactly `c`.
fn is(t: &Typed, c: char) -> bool {
    let mut chars = t.text.chars();
    chars.next() == Some(c) && chars.next().is_none()
}

/// True when `text` shows something: no control and no space.
fn visible(text: &str) -> bool {
    !text.is_empty() && !text.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// The mix that reads `slot`; macOS' Option is the keyboard's `AltGr`.
const fn mix(slot: Slot) -> Mix {
    match slot {
        Slot::Base => Mix::Plain,
        Slot::Shift => Mix::Shift,
        Slot::AltGr => Mix::Option,
        Slot::Caps => Mix::Caps,
        Slot::CapsShift => Mix::CapsShift,
    }
}

/// The text of `slot` in `chars`, to fill in.
fn text_of(chars: &mut KeyChars, slot: Slot) -> &mut String {
    match slot {
        Slot::Base => &mut chars.base,
        Slot::Shift => &mut chars.shift,
        Slot::AltGr => &mut chars.altgr,
        Slot::Caps => &mut chars.caps,
        Slot::CapsShift => &mut chars.caps_shift,
    }
}

#[cfg(test)]
pub(crate) mod tests;
