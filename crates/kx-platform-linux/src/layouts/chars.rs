//! What a key shows in each slot of a compiled layout, as `KeyChars`, with P3's rule: a slot that types nothing shows
//! empty, a dead key shows its own character, and `AltGr` shows one only where it types other than the base level.

use crate::keymap::{Keymap, LEVEL3, LOCK, ModKeys, SHIFT, Sym, TABLE};
use kx_module_api::ports::{KeyChars, Slot};

/// The modifier mix that reads `slot`.
fn mix(slot: Slot) -> u8 {
    match slot {
        Slot::Base => 0,
        Slot::Shift => SHIFT,
        Slot::AltGr => LEVEL3,
        Slot::Caps => LOCK,
        Slot::CapsShift => LOCK | SHIFT,
    }
}

/// What key `code` shows in `layout` of `map`, each slot by its mix; all empty for no key.
pub(crate) fn key_chars(map: &Keymap, code: Option<u8>, layout: u32) -> KeyChars {
    let mut chars = KeyChars::default();
    let Some(code) = code else {
        return chars;
    };
    for slot in Slot::ALL {
        let mix = mix(slot);
        let own = slot != Slot::AltGr || map.sym(code, layout, mix) != map.sym(code, layout, 0);
        let (text, dead) = if own {
            shown(map.sym(code, layout, mix))
        } else {
            (String::new(), false)
        };
        *slot_text(&mut chars, slot) = text;
        if dead {
            chars.dead.push(slot);
        }
    }
    chars
}

/// The text of `slot` in `chars`, to fill in.
fn slot_text(chars: &mut KeyChars, slot: Slot) -> &mut String {
    match slot {
        Slot::Base => &mut chars.base,
        Slot::Shift => &mut chars.shift,
        Slot::AltGr => &mut chars.altgr,
        Slot::Caps => &mut chars.caps,
        Slot::CapsShift => &mut chars.caps_shift,
    }
}

/// What `sym` shows and whether it is dead: a visible character (a ligature spelled as its letters), or empty for a
/// control, a space or no keysym.
fn shown(sym: Option<Sym>) -> (String, bool) {
    let Some(sym) = sym else {
        return (String::new(), false);
    };
    let visible = sym
        .ch
        .filter(|&c| sym.dead || !(c.is_control() || c.is_whitespace()));
    let spell = |c| {
        TABLE
            .as_ref()
            .map_or_else(|| String::from(c), |t| t.spell(c))
    };
    (visible.map(spell).unwrap_or_default(), sym.dead)
}

/// True when key `code` types anything in `layout` with the keys `held` down, even a control such as Enter's; `keys`
/// names the keysyms of the Shift and third-level keys among them.
pub(crate) fn types_any(map: &Keymap, code: u8, layout: u32, held: &[u8], keys: &ModKeys) -> bool {
    let base = |h: &u8| map.sym(*h, layout, 0).map_or(0, |s| keys.mix(s.code));
    let mix = held.iter().map(base).fold(0, |m, b| m | b);
    map.sym(code, layout, mix)
        .is_some_and(|s| s.dead || s.ch.is_some())
}
