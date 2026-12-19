//! The kernel's events that speak for the hook on a copy: the engine's acts, each a frame that ends with a report, and
//! what the hand did that passes as it came. Pure, so every system tests it.

use super::Table;
use super::frame::{Raw, Seen};
use super::place::{Place, Scale, Step};
use kx_module_api::ports::{Button, PointerAct, Scan};

/// The frame that sends `act` on a copy, from where the pointer shows, which it then moves; `key` gives a key's evdev
/// code. A key the copy lacks, or a move to where it shows, sends nothing.
pub(super) fn act(
    t: &Table,
    place: &mut Place,
    scale: Option<&Scale>,
    key: impl Fn(Scan) -> Option<u16>,
    act: PointerAct,
) -> Vec<Raw> {
    let mut out = Vec::new();
    let press = |code: u16, down: bool| Raw {
        kind: t.types.key,
        code,
        value: i32::from(down),
    };
    match act {
        PointerAct::Move(at) => step(t, &mut out, place.to(scale, at)),
        PointerAct::Down(b, at) | PointerAct::Up(b, at) => {
            step(t, &mut out, place.to(scale, at));
            out.push(press(code(t, b), matches!(act, PointerAct::Down(..))));
        }
        PointerAct::KeyDown(scan) | PointerAct::KeyUp(scan) => {
            let down = matches!(act, PointerAct::KeyDown(_));
            let copied = key(scan).filter(|c| t.keys.contains(c));
            out.extend(copied.map(|c| press(c, down)));
        }
    }
    if !out.is_empty() {
        out.push(report(t));
    }
    out
}

/// Adds the events of `seen`, which the engine let pass, to `out`.
pub(super) fn passed(t: &Table, seen: Seen, out: &mut Vec<Raw>) {
    match seen {
        Seen::Moved { dx, dy } => step(t, out, Step::By { dx, dy }),
        Seen::Placed { x, y } => {
            let axes = [(t.axes.x, x), (t.axes.y, y)];
            out.extend(axes.into_iter().filter_map(|(code, v)| {
                v.map(|value| Raw {
                    kind: t.types.abs,
                    code,
                    value,
                })
            }));
        }
        Seen::Button { raw, .. } | Seen::Other(raw) => out.push(raw),
    }
}

/// The report that ends a frame.
pub(super) const fn report(t: &Table) -> Raw {
    Raw {
        kind: t.types.syn,
        code: t.syn.report,
        value: 0,
    }
}

/// Adds the events of `step`: a move's two steps where not zero, or a tablet's two places.
fn step(t: &Table, out: &mut Vec<Raw>, step: Step) {
    let (kind, x, y, all) = match step {
        Step::By { dx, dy } => (t.types.rel, dx, dy, false),
        Step::To { x, y } => (t.types.abs, x, y, true),
    };
    let axes = [(t.axes.x, x), (t.axes.y, y)];
    let raws = axes.into_iter().filter(|&(_, v)| all || v != 0);
    out.extend(raws.map(|(code, value)| Raw { kind, code, value }));
}

/// The kernel's code of `button`.
const fn code(t: &Table, button: Button) -> u16 {
    match button {
        Button::Left => t.buttons.left,
        Button::Right => t.buttons.right,
        Button::Middle => t.buttons.middle,
    }
}
