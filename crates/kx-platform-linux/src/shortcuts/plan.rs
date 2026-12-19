//! What a shortcut does at a keymap (P15): the presses of its keys, or a desktop call; and which chord is KDE's
//! history chord. Pure, so tested everywhere.

use super::{Call, Desk, Table};
use crate::inject::{Op, taps};
use crate::keycodes::Keycodes;
use crate::keymap::Keymap;
use kx_module_api::ports::{KeyName, Scan, ShortcutError, ShortcutId};
use std::collections::BTreeSet;

/// Where a shortcut's keys are read: the desktop, the server's keymap, the layout in use, a keycode with no keysym that
/// may be borrowed, which Wayland never has, and whether a terminal is in front.
#[derive(Copy, Clone)]
pub(crate) struct Here<'a> {
    pub desk: Desk,
    pub map: &'a Keymap,
    pub layout: u32,
    pub spare: Option<u8>,
    pub terminal: bool,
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
    let id = t.meant(id, here.terminal);
    let entry = t.find(here.desk, id).ok_or(ShortcutError::Unknown)?;
    if let Some(call) = entry.call {
        return Ok(Plan::Call(call));
    }
    let last = entry.steps.last().and_then(|keys| keys.last());
    let typed = last.is_none_or(|key| t.plain(here, key).is_some());
    let steps = entry.sent(here.desk, typed);
    let shown = steps.iter().chain(entry.any.first());
    let total = shown.map(|s| 2 * (s.len() + latched.len())).sum();
    let refused = ShortcutError::Refused { sent: 0, total };
    let mut ops = Vec::new();
    for keys in steps {
        let (key, held) = keys.split_last().ok_or(ShortcutError::Unknown)?;
        let press = t
            .code(here, key)
            .and_then(|k| chord(t, here, latched, held, k));
        ops.extend(press.ok_or(refused)?);
    }
    if !entry.any.is_empty() {
        ops.extend(any_of(t, here, &entry.any, latched).ok_or(refused)?);
    }
    Ok(Plan::Keys(ops))
}

/// The presses of keycode `key` with the `latched` keys and those named `held` around it, each once; `None` when a held
/// one has no keycode.
fn chord(t: &Table, here: Here<'_>, latched: &[u8], held: &[KeyName], key: u8) -> Option<Vec<Op>> {
    let held: Vec<u8> = held
        .iter()
        .map(|k| t.code(here, k))
        .collect::<Option<_>>()?;
    let mut all: Vec<u8> = Vec::new();
    for &c in latched.iter().chain(&held) {
        if c != key && !all.contains(&c) {
            all.push(c);
        }
    }
    Some(taps(&all, key))
}

/// The first chord of `any` whose last key the layout in use types plainly, as the desktop matches these by character;
/// else the first chord on the spare keycode, bound to that character for the press.
fn any_of(t: &Table, here: Here<'_>, any: &[Vec<KeyName>], latched: &[u8]) -> Option<Vec<Op>> {
    let plain = |keys: &Vec<KeyName>| {
        let (key, held) = keys.split_last()?;
        chord(t, here, latched, held, t.plain(here, key)?)
    };
    if let Some(ops) = any.iter().find_map(plain) {
        return Some(ops);
    }
    let (key, held) = any.first()?.split_last()?;
    let (spare, c) = (here.spare?, latin1(t.sym(key)?)?);
    let mut ops = vec![Op::Bind(spare, c)];
    ops.extend(chord(t, here, latched, held, spare)?);
    ops.extend([Op::Settle, Op::Unbind(spare)]);
    Some(ops)
}

/// The character of a Latin-1 keysym, whose number is the character's own (X11's protocol, appendix A).
fn latin1(sym: u32) -> Option<char> {
    let c = u8::try_from(sym).ok().map(char::from)?;
    (!c.is_control()).then_some(c)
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
