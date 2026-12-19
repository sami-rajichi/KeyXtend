//! A text's press plan: each character by a key of the group in use with the modifiers its level needs, held ones left
//! as they are; else by a dead key then Space where Compose types it; else, on the Unicode route only, by the spare
//! keycode, bound for one press and given back once the text is done. With none to borrow, as on Wayland, an accented
//! letter goes as its dead key and letter, and a capital with no level of its own under Caps Lock.

use super::{Board, Op, taps};
use crate::keymap::{self, LEVEL3, LOCK, SHIFT, Sym};
use kx_module_api::ports::{InjectError, TextRoute};

/// Line feed, which goes as Enter, as on Windows.
const LINE_FEED: char = '\n';
/// The character Enter types.
const ENTER: char = '\r';
/// The key after a dead key that makes Compose type the table's spacing character for it.
const SPACE: char = ' ';
/// The modifier mixes tried for a character's key, fewest presses first.
const NEEDS: [u8; 4] = [0, SHIFT, LEVEL3, SHIFT | LEVEL3];

/// The plan that types `text` by `route` on `board`; `Unmappable` when a character has no key and none may be borrowed,
/// before anything is sent.
pub(crate) fn text(
    board: &Board<'_>,
    text: &str,
    route: TextRoute,
) -> Result<Vec<Op>, InjectError> {
    let spare = board.spare.filter(|_| route == TextRoute::Unicode);
    let (mut ops, mut lent) = (Vec::new(), None);
    for c in line_breaks(text) {
        let own = press(board, c).or_else(|| dead_then_space(board, c));
        if let Some(press) = own.or_else(|| joined(board, c, spare)) {
            ops.extend(press);
            continue;
        }
        let k = spare.ok_or(InjectError::Unmappable)?;
        ops.extend(borrowed(board, k, c));
        lent = Some(k);
    }
    ops.extend(lent.map(Op::Unbind));
    Ok(ops)
}

/// The press of the spare keycode `k`, bound to `c`, with Caps Lock off around it where that would lift `c`.
fn borrowed(board: &Board<'_>, k: u8, c: char) -> Vec<Op> {
    let press = vec![Op::Bind(k, c), Op::Down(k), Op::Up(k), Op::Settle];
    let lifts = board.mix & LOCK != 0 && c.is_lowercase();
    let Some(caps) = board.caps.filter(|_| lifts) else {
        return press;
    };
    let turn = taps(&[], caps);
    [turn.clone(), press, turn].concat()
}

/// The presses of the first key of the group in use that types `c`, with the modifier keys its level needs beyond
/// those already acting.
fn press(board: &Board<'_>, c: char) -> Option<Vec<Op>> {
    first(board, |s| !s.dead && s.ch == Some(c))
}

/// `c` as a dead key followed by Space, only where X11's Compose table types `c` for that pair.
fn dead_then_space(board: &Board<'_>, c: char) -> Option<Vec<Op>> {
    let table = keymap::TABLE.as_ref()?;
    let mut ops = first(board, |s| s.dead && table.spaced(s.code) == Some(c))?;
    ops.extend(press(board, SPACE)?);
    Some(ops)
}

/// `c` by more than one key of the group in use, where no keycode may be borrowed or Caps Lock would lift a borrowed
/// one's letter too.
fn joined(board: &Board<'_>, c: char, spare: Option<u8>) -> Option<Vec<Op>> {
    let needed = spare.is_none() || board.mix & LOCK != 0;
    let ways = || turned(board, c).or_else(|| accented(board, c));
    needed.then(ways).flatten()
}

/// `c`'s key between two taps of Caps Lock, as AZERTY types É; `None` where that types it no more.
fn turned(board: &Board<'_>, c: char) -> Option<Vec<Op>> {
    let caps = taps(&[], board.caps?);
    let other = Board {
        mix: board.mix ^ LOCK,
        ..*board
    };
    Some([caps.clone(), press(&other, c)?, caps].concat())
}

/// `c` as its accent's dead key, then its letter, as X11's Compose table joins them.
fn accented(board: &Board<'_>, c: char) -> Option<Vec<Op>> {
    let (dead, letter) = keymap::TABLE.as_ref()?.accent(c)?;
    let mut ops = first(board, |s| s.dead && s.code == dead)?;
    ops.extend(press(board, letter)?);
    Some(ops)
}

/// The presses of the first key of the group in use whose keysym `wanted` takes, with the modifier keys its level
/// needs beyond those already acting.
fn first(board: &Board<'_>, wanted: impl Fn(Sym) -> bool) -> Option<Vec<Op>> {
    for &code in board.map.keys.keys() {
        for need in NEEDS {
            let sym = board.map.sym(code, board.group, board.mix | need);
            if !sym.is_some_and(&wanted) {
                continue;
            }
            if let Some(held) = held(board, need & !board.mix) {
                return Some(taps(&held, code));
            }
        }
    }
    None
}

/// The keycodes that hold the modifiers in `need`; `None` when the group lacks one.
fn held(board: &Board<'_>, need: u8) -> Option<Vec<u8>> {
    let mut held = Vec::new();
    if need & SHIFT != 0 {
        held.push(board.shift?);
    }
    if need & LEVEL3 != 0 {
        held.push(board.level3?);
    }
    Some(held)
}

/// The characters of `text`, with each line break (LF or CR LF) as one Enter.
fn line_breaks(text: &str) -> impl Iterator<Item = char> + '_ {
    let mut after_enter = false;
    text.chars().filter_map(move |c| {
        let crlf = after_enter && c == LINE_FEED;
        after_enter = c == ENTER;
        match c {
            _ if crlf => None,
            LINE_FEED => Some(ENTER),
            _ => Some(c),
        }
    })
}
