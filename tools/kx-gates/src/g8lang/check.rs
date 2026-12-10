//! `g8 lang`'s check pass: after the measured steps, one switch to each language, then which layout the
//! keyboard's character keys name, as the product names what each layout types in the Caps Lock state it reads. A
//! check whose keys name another layout, or none, is behind.

use kx_module_api::ports::LayoutId;
use serde::Serialize;

use crate::keymap::KeyRead;
use crate::walk::{self, CharKey};

/// What the keyboard showed after one check switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Checked {
    /// The check, from 1.
    pub check: usize,
    /// The layout it switched to.
    pub want: LayoutId,
    /// The checked layout the keys named; none when they named none of them.
    pub shown: Option<LayoutId>,
}

/// Each checked layout with its character keys as the keyboard names them, with Caps Lock off, then on.
pub type Wants = [Vec<(LayoutId, Vec<CharKey>)>; 2];

/// Each of `ids` with its keys from `keys_in` (`walk::char_keys_in`) in both Caps Lock states, built once before
/// anything changes, so a board or table error stops the run first.
pub fn both(
    ids: &[LayoutId],
    keys_in: impl Fn(LayoutId, bool) -> Result<Vec<CharKey>, String>,
) -> Result<Wants, String> {
    let state = |caps| -> Result<Vec<_>, String> {
        let keys = |&id: &LayoutId| keys_in(id, caps).map(|k| (id, k));
        ids.iter().map(keys).collect()
    };
    Ok([state(false)?, state(true)?])
}

/// The keys of `wants` named in Caps Lock state `caps`, so a Caps Lock left on never counts as behind.
pub fn in_state(wants: &Wants, caps: bool) -> &[(LayoutId, Vec<CharKey>)] {
    &wants[usize::from(caps)]
}

/// True when `read` lists every key of `keys` that types something and names each as the product names it.
fn names(read: &[KeyRead], keys: &[CharKey]) -> bool {
    let typing: Vec<CharKey> = keys
        .iter()
        .filter(|k| !k.base.is_empty())
        .cloned()
        .collect();
    let ids: Vec<String> = typing.iter().map(|k| k.id.clone()).collect();
    !typing.is_empty()
        && walk::missing(read, &ids).is_empty()
        && walk::misnamed(read, &typing).is_empty()
}

/// The layout of `wants` whose keys `read` names, `want` first; none when it names none of them.
pub fn shown(
    read: &[KeyRead],
    wants: &[(LayoutId, Vec<CharKey>)],
    want: LayoutId,
) -> Option<LayoutId> {
    let first = wants.iter().filter(|(id, _)| *id == want);
    let rest = wants.iter().filter(|(id, _)| *id != want);
    first
        .chain(rest)
        .find(|(_, keys)| names(read, keys))
        .map(|(id, _)| *id)
}

/// The checks whose keys named another layout or none.
pub fn behind(checks: &[Checked]) -> Vec<Checked> {
    checks
        .iter()
        .filter(|c| c.shown != Some(c.want))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests;
