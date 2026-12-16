//! What a shortcut does at a keymap (P15): the presses of its keys, or a desktop call; which chord is KDE's history
//! chord; and the home folder's URI. Pure, so tested everywhere.

use super::{Call, Desk, Files, Table};
use crate::inject::{Op, taps};
use crate::keycodes::Keycodes;
use crate::keymap::Keymap;
use kx_module_api::ports::{KeyName, Scan, ShortcutError, ShortcutId};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Where a shortcut's keys are read: the desktop, the server's keymap, the layout in use, and a keycode with no keysym
/// that may be borrowed, which Wayland never has.
#[derive(Copy, Clone)]
pub(crate) struct Here<'a> {
    pub desk: Desk,
    pub map: &'a Keymap,
    pub layout: u32,
    pub spare: Option<u8>,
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
    let shown = entry.steps.iter().chain(entry.any.first());
    let total = shown.map(|s| 2 * (s.len() + latched.len())).sum();
    let refused = ShortcutError::Refused { sent: 0, total };
    let mut ops = Vec::new();
    for keys in &entry.steps {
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
        let code = here.map.base_key(t.sym(key)?, here.layout)?;
        chord(t, here, latched, held, code)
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
