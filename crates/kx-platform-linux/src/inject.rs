//! Typing on Linux (P15, ADR-0009, ADR-0075): taps, chords and text as a plan of presses from the keymap and state read
//! once, so every key goes up by the keycode it went down with. On X11 a character outside the keymap borrows a spare
//! keycode for one press, as xdotool does, while Wayland refuses it; `x11` sends plans by `XTest`, `eis` by EIS.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        unused_imports,
        reason = "Only the Linux injectors send plans; tests cover them everywhere."
    )
)]

mod alone;
#[cfg(target_os = "linux")]
mod eis;
mod text;
#[cfg(target_os = "linux")]
mod x11;

#[cfg(target_os = "linux")]
pub use eis::EisInjector;
pub(crate) use text::text;
#[cfg(target_os = "linux")]
pub use x11::X11Injector;

use crate::keycodes::KEYCODES;
use crate::keymap::{self, Keymap, Now};
use kx_module_api::REDACTED_MARKER;
use kx_module_api::ports::{InjectError, Scan, TextRoute};
use serde::Deserialize;
use std::fmt;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};

/// The table's text.
const TEXT: &str = include_str!("inject.toml");

/// The shipped table; a test proves it reads.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The typing table (`inject.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    pub borrow: Borrow,
    pub proc: Proc,
    pub alone: alone::Alone,
}

/// How long a borrowed keycode keeps its character.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Borrow {
    pub settle_ms: u64,
}

/// Where a process's program shows.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Proc {
    pub root: String,
    pub exe: String,
}

/// The file name of the program process `pid` runs; `None` for one that ended or is another user's.
#[cfg(target_os = "linux")]
pub(crate) fn program_of(pid: u32) -> Option<String> {
    let t = &TABLE.as_ref()?.proc;
    let link = PathBuf::from(&t.root).join(pid.to_string()).join(&t.exe);
    let exe = std::fs::read_link(link).ok()?;
    Some(exe.file_name()?.to_string_lossy().into_owned())
}

/// One step of a plan, as the X server takes it.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Op {
    /// The key at this keycode goes down.
    Down(u8),
    /// The key at this keycode goes up.
    Up(u8),
    /// The keycode is bound to this character's keysym on both levels, so it types it in every layout and case.
    Bind(u8, char),
    /// A wait, so the app in front reads the new keymap before it changes again.
    Settle,
    /// The keycode is given back with no keysym.
    Unbind(u8),
}

/// Shows the step's kind only, as a plan would show what was typed.
impl fmt::Debug for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::Down(_) => "Down",
            Self::Up(_) => "Up",
            Self::Bind(..) => "Bind",
            Self::Settle => "Settle",
            Self::Unbind(_) => "Unbind",
        };
        write!(f, "{kind}({REDACTED_MARKER})")
    }
}

/// What a plan is made from: the keymap and the keyboard's state, read once before the plan.
#[derive(Copy, Clone)]
pub(crate) struct Board<'a> {
    /// The server's keymap.
    pub map: &'a Keymap,
    /// The group in use, the layout's place in the keymap.
    pub group: u32,
    /// Shift, the third level and Caps Lock as they act now.
    pub mix: u8,
    /// The keycodes that hold Shift and the third level in this group, when it has them.
    pub shift: Option<u8>,
    pub level3: Option<u8>,
    /// The keycode of Caps Lock in this group, when it has one.
    pub caps: Option<u8>,
    /// A keycode with no keysym that may be borrowed.
    pub spare: Option<u8>,
}

/// Where a plan goes on this session, over its own keymap: X11's `XTest` or Wayland's EIS keyboard.
pub(crate) trait Route: Send + Sync {
    /// Asks for the route's keyboard again when it went, and waits a moment for it; call it before typing. Nothing where
    /// a keyboard never goes.
    fn wake(&self) {}

    /// The keymap and the keyboard's group and modifiers now; `None` when they cannot be read.
    fn read(&self) -> Option<(Arc<Keymap>, Now)>;

    /// A keycode with no keysym that a text may borrow for one press; none where no client may rebind a key.
    fn spare(&self) -> Option<u8>;

    /// Sends `plan` and says how much went; a cut plan holds no key down.
    ///
    /// # Errors
    /// `Refused` with what went, or `Unmappable` with nothing sent.
    fn send(&self, plan: &[Op]) -> Result<(), InjectError>;
}

/// The board of `map` in state `now`: its Shift and third-level keys in that group, and `spare` to borrow.
pub(crate) fn board(map: &Keymap, now: Now, spare: Option<u8>) -> Option<Board<'_>> {
    let keys = &keymap::TABLE.as_ref()?.keys;
    let find = |syms: &[u32]| syms.iter().find_map(|&s| map.base_key(s, now.group));
    Some(Board {
        map,
        group: now.group,
        mix: now.mix,
        shift: find(&keys.shift),
        level3: find(&keys.level3),
        caps: find(&[keys.caps]),
        spare,
    })
}

/// Nothing of `total` went.
pub(crate) fn none_sent(total: usize) -> InjectError {
    InjectError::Refused { sent: 0, total }
}

/// Presses `held` in order, taps `key`, then lets them go, on `route`; nothing goes when a key has no keycode.
pub(crate) fn press_on(route: &dyn Route, held: &[Scan], key: Scan) -> Result<(), InjectError> {
    let total = 2 * (held.len() + 1);
    let codes = KEYCODES.as_ref().ok_or(none_sent(total))?;
    let code = |s: &Scan| codes.x11(*s).ok_or(none_sent(total));
    let held: Vec<u8> = held.iter().map(code).collect::<Result<_, _>>()?;
    route.wake();
    route.send(&taps(&held, code(&key)?))
}

/// Types `typed` by `by` on `route`, planned once from its keymap and state; nothing goes when a character has no key.
pub(crate) fn type_on(route: &dyn Route, typed: &str, by: TextRoute) -> Result<(), InjectError> {
    route.wake();
    let (map, now) = route.read().ok_or(none_sent(1))?;
    let board = board(&map, now, route.spare()).ok_or(none_sent(1))?;
    route.send(&text(&board, typed, by)?)
}

/// `held` pressed in order, a tap of `key`, then `held` let go in reverse.
pub(crate) fn taps(held: &[u8], key: u8) -> Vec<Op> {
    let downs = held.iter().chain([&key]).map(|&k| Op::Down(k));
    let ups = held.iter().chain([&key]).rev().map(|&k| Op::Up(k));
    downs.chain(ups).collect()
}

/// False when `typed` by `by` has a character no key of `route`'s keymap types now; true when that cannot be told.
pub(crate) fn types_on(route: &dyn Route, typed: &str, by: TextRoute) -> bool {
    let Some((map, now)) = route.read() else {
        return true;
    };
    let plan = board(&map, now, route.spare()).map(|b| text(&b, typed, by));
    !matches!(plan, Some(Err(InjectError::Unmappable)))
}

/// What sets right the steps `sent` left: the keys still down let go, newest first, then each keycode still bound given
/// back, so a cut plan holds no key and keeps no borrowed keycode.
pub(crate) fn undo(sent: &[Op]) -> Vec<Op> {
    let (mut down, mut bound): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
    for op in sent {
        match *op {
            Op::Down(k) => down.push(k),
            Op::Up(k) => down.retain(|&d| d != k),
            Op::Bind(k, _) if !bound.contains(&k) => bound.push(k),
            Op::Unbind(k) => bound.retain(|&b| b != k),
            Op::Bind(..) | Op::Settle => {}
        }
    }
    let ups = down.into_iter().rev().map(Op::Up);
    ups.chain(bound.into_iter().map(Op::Unbind)).collect()
}

/// The highest keycode with no keysym in a core keyboard mapping from keycode `first`, `per` keysyms to a keycode.
pub(crate) fn spare(first: u8, per: u8, syms: &[u32]) -> Option<u8> {
    let per = usize::from(per).max(1);
    let empty = syms.chunks(per).map(|k| k.iter().all(|&s| s == 0));
    let codes = (first..=u8::MAX).zip(empty);
    codes.filter(|&(_, e)| e).map(|(c, _)| c).next_back()
}

#[cfg(test)]
mod tests;
