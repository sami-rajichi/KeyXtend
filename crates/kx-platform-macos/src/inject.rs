//! Typing on macOS (P15, ADR-0009): taps, chords and text as a plan of key events, each with the modifier flags held at
//! that moment, as macOS reads modifiers from the event itself. The plans are pure and tested everywhere; `mac` posts
//! them with Core Graphics.

#[cfg(target_os = "macos")]
mod mac;

#[cfg(target_os = "macos")]
pub use mac::MacInjector;
#[cfg(target_os = "macos")]
pub(crate) use mac::post;

use crate::keycodes::{Code, Keycodes};
use crate::keymap::{Keymap, Mix};
use kx_module_api::Redacted;
use kx_module_api::ports::InjectError;
use serde::Deserialize;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("inject.toml");

/// The shipped table; a test proves it reads.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The typing table (`inject.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    pub units: usize,
}

/// The character Return types, which a line break goes as.
const RETURN: char = '\r';
/// A line break in text.
const LINE_FEED: char = '\n';
/// The key after a dead key that makes it type its accent alone.
const SPACE: char = ' ';

/// One step of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    /// The key goes down.
    Down(Code),
    /// The key goes up.
    Up(Code),
    /// A press that carries this text, whatever the layout.
    Text(Redacted<String>),
}

/// One event as Core Graphics takes it, with the flags it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub op: Op,
    pub flags: u64,
}

/// `held` pressed in order, a tap of `key`, then `held` let go in reverse.
pub(crate) fn taps(held: &[Code], key: Code) -> Vec<Op> {
    let downs = held.iter().chain([&key]).map(|&k| Op::Down(k));
    let ups = held.iter().chain([&key]).rev().map(|&k| Op::Up(k));
    downs.chain(ups).collect()
}

/// `ops` as events, each with the flags of the modifier keys held once it happened and its key's own marks, as a real
/// keyboard's carry.
pub(crate) fn events(codes: &Keycodes, ops: Vec<Op>) -> Vec<Event> {
    let mut held: Vec<Code> = Vec::new();
    let flags = |held: &[Code]| {
        let each = held.iter().filter_map(|&k| codes.modifier(k));
        each.fold(0, |all, m| all | m.flags())
    };
    let one = |op: Op| {
        let own = match op {
            Op::Down(k) | Op::Up(k) => codes.marks(k),
            Op::Text(_) => 0,
        };
        match op {
            Op::Down(k) if codes.modifier(k).is_some() => held.push(k),
            Op::Up(k) => held.retain(|&h| h != k),
            Op::Down(_) | Op::Text(_) => {}
        }
        let flags = flags(&held) | own;
        Event { op, flags }
    };
    ops.into_iter().map(one).collect()
}

/// `text` as Unicode events of at most `units` UTF-16 units, its line breaks and other controls as keys of `map`.
///
/// # Errors
/// `Unmappable` when a control has no key; nothing is planned then.
pub(crate) fn unicode(
    codes: &Keycodes,
    map: &Keymap,
    text: &str,
    units: usize,
) -> Result<Vec<Op>, InjectError> {
    let (mut ops, mut run) = (Vec::new(), String::new());
    for c in line_breaks(text) {
        if c.is_control() {
            flush(&mut run, &mut ops);
            ops.extend(key(codes, map, c)?);
            continue;
        }
        if run.encode_utf16().count() + c.len_utf16() > units {
            flush(&mut run, &mut ops);
        }
        run.push(c);
    }
    flush(&mut run, &mut ops);
    Ok(ops)
}

/// Ends a run of text as one event.
fn flush(run: &mut String, ops: &mut Vec<Op>) {
    if !run.is_empty() {
        ops.push(Op::Text(Redacted::new(std::mem::take(run))));
    }
}

/// `text` as presses of `map`'s own keys.
///
/// # Errors
/// `Unmappable` when a character has no key; nothing is planned then.
pub(crate) fn keys(codes: &Keycodes, map: &Keymap, text: &str) -> Result<Vec<Op>, InjectError> {
    let each = line_breaks(text).map(|c| key(codes, map, c));
    Ok(each.collect::<Result<Vec<_>, _>>()?.concat())
}

/// The presses that type `c` on `map`, with the modifier keys it needs.
fn key(codes: &Keycodes, map: &Keymap, c: char) -> Result<Vec<Op>, InjectError> {
    let space = map.press(SPACE, Code::MAX);
    let space = space
        .and_then(|p| p.first().map(|k| k.0))
        .unwrap_or(Code::MAX);
    let presses = map.press(c, space).ok_or(InjectError::Unmappable)?;
    let held = |mix: Mix| {
        mix.held()
            .iter()
            .map(|&k| codes.key_of(k))
            .collect::<Option<Vec<_>>>()
    };
    let one = |(code, mix): (Code, Mix)| Some(taps(&held(mix)?, code));
    let all: Option<Vec<Vec<Op>>> = presses.into_iter().map(one).collect();
    Ok(all.ok_or(InjectError::Unmappable)?.concat())
}

/// `text` with each line break as Return's character, a Windows pair as one.
fn line_breaks(text: &str) -> impl Iterator<Item = char> + '_ {
    let mut last = None;
    text.chars().filter_map(move |c| {
        let pair = c == LINE_FEED && last == Some(RETURN);
        last = Some(c);
        (!pair).then_some(if c == LINE_FEED { RETURN } else { c })
    })
}

#[cfg(test)]
mod tests;
