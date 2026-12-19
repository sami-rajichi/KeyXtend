//! The kernel's input events as the hook reads and writes them: one event to and from its bytes, events gathered into
//! frames that end at a report, and a frame read into what the engine hears. Pure, so every system tests it.

use super::Table;
use kx_module_api::ports::Button;
use std::mem::{offset_of, size_of};

/// One kernel input event, without its time, which the kernel stamps on what we write.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Raw {
    pub kind: u16,
    pub code: u16,
    pub value: i32,
}

/// `struct input_event` as a 64-bit kernel lays it out: its time, then type, code and value.
#[repr(C)]
struct Wire {
    sec: i64,
    usec: i64,
    kind: u16,
    code: u16,
    value: i32,
}

/// How many bytes one event takes.
pub(super) const WIRE: usize = size_of::<Wire>();

impl Raw {
    /// The event in `b`.
    pub(super) fn read(b: &[u8; WIRE]) -> Self {
        let two = |at: usize| u16::from_ne_bytes([b[at], b[at + 1]]);
        let at = offset_of!(Wire, value);
        Self {
            kind: two(offset_of!(Wire, kind)),
            code: two(offset_of!(Wire, code)),
            value: i32::from_ne_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]),
        }
    }

    /// The event's bytes, its time left zero.
    pub(super) fn bytes(self) -> [u8; WIRE] {
        let mut b = [0; WIRE];
        let (k, c, v) = (
            offset_of!(Wire, kind),
            offset_of!(Wire, code),
            offset_of!(Wire, value),
        );
        b[k..k + 2].copy_from_slice(&self.kind.to_ne_bytes());
        b[c..c + 2].copy_from_slice(&self.code.to_ne_bytes());
        b[v..v + 4].copy_from_slice(&self.value.to_ne_bytes());
        b
    }
}

/// Gathers one device's events into frames, and follows which of its keys and buttons are down.
#[derive(Debug, Default)]
pub(super) struct Framer {
    now: Vec<Raw>,
    /// The kernel dropped events: everything up to the next report goes.
    lost: bool,
    down: Vec<u16>,
    /// A drop ended, so the kernel must tell which keys are still down.
    owed: bool,
}

impl Framer {
    /// Adds `raw`; a report gives the frame it ends, unless the kernel dropped some of it.
    pub(super) fn push(&mut self, t: &Table, raw: Raw) -> Option<Vec<Raw>> {
        if raw.kind != t.types.syn {
            self.now.push(raw);
            return None;
        }
        if raw.code == t.syn.dropped {
            (self.lost, self.now) = (true, Vec::new());
            return None;
        }
        if raw.code != t.syn.report {
            return None;
        }
        let frame = std::mem::take(&mut self.now);
        if std::mem::replace(&mut self.lost, false) {
            self.owed = true;
            return None;
        }
        for r in frame.iter().filter(|r| r.kind == t.types.key) {
            self.down.retain(|&c| c != r.code);
            if r.value != 0 {
                self.down.push(r.code);
            }
        }
        (!frame.is_empty()).then_some(frame)
    }

    /// True once a drop ended, until `resync` hears what the kernel holds.
    pub(super) const fn owed(&self) -> bool {
        self.owed
    }

    /// Lets go, as one frame, of each key seen down that the kernel no longer shows in `held`; none when all are.
    pub(super) fn resync(&mut self, t: &Table, held: &[u16]) -> Option<Vec<Raw>> {
        self.owed = false;
        let (kept, gone): (Vec<u16>, Vec<u16>) = self.down.iter().partition(|c| held.contains(c));
        self.down = kept;
        let kind = t.types.key;
        let lift: Vec<Raw> = gone
            .into_iter()
            .map(|code| Raw {
                kind,
                code,
                value: 0,
            })
            .collect();
        (!lift.is_empty()).then_some(lift)
    }
}

/// What the hook hears in a frame, in its order.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Seen {
    /// One of the engine's buttons went down or up; `raw` is the event itself.
    Button {
        button: Button,
        down: bool,
        raw: Raw,
    },
    /// A mouse moved by its frame's steps.
    Moved { dx: i32, dy: i32 },
    /// A tablet's pen or a virtual machine's pointer stands at its frame's places, on the axes it named.
    Placed { x: Option<i32>, y: Option<i32> },
    /// Anything else, as the wheel and the side buttons, which passes as it came.
    Other(Raw),
}

/// What `frame` tells, in order; its moves and places each count once, where their first event stood.
pub(super) fn seen(t: &Table, frame: &[Raw]) -> Vec<Seen> {
    let mut out: Vec<Seen> = Vec::with_capacity(frame.len());
    for &raw in frame {
        let axis = [t.axes.x, t.axes.y].iter().position(|&a| a == raw.code);
        match (raw.kind, axis) {
            (k, Some(i)) if k == t.types.rel => moved(&mut out, i, raw.value),
            (k, Some(i)) if k == t.types.abs => placed(&mut out, i, raw.value),
            (k, _) if k == t.types.key => out.push(button(t, raw)),
            _ => out.push(Seen::Other(raw)),
        }
    }
    out
}

/// Adds `value` on axis `i` to the frame's move, or starts it.
fn moved(out: &mut Vec<Seen>, i: usize, value: i32) {
    let at = out.iter().position(|s| matches!(s, Seen::Moved { .. }));
    let at = at.unwrap_or_else(|| {
        out.push(Seen::Moved { dx: 0, dy: 0 });
        out.len() - 1
    });
    if let Some(Seen::Moved { dx, dy }) = out.get_mut(at) {
        let d = if i == 0 { dx } else { dy };
        *d = d.saturating_add(value);
    }
}

/// Sets axis `i` of the frame's place to `value`, or starts it.
fn placed(out: &mut Vec<Seen>, i: usize, value: i32) {
    let at = out.iter().position(|s| matches!(s, Seen::Placed { .. }));
    let at = at.unwrap_or_else(|| {
        out.push(Seen::Placed { x: None, y: None });
        out.len() - 1
    });
    if let Some(Seen::Placed { x, y }) = out.get_mut(at) {
        *(if i == 0 { x } else { y }) = Some(value);
    }
}

/// A key event: one of the engine's buttons going down or up, else something that passes.
fn button(t: &Table, raw: Raw) -> Seen {
    let b = &t.buttons;
    let which = [
        (b.left, Button::Left),
        (b.right, Button::Right),
        (b.middle, Button::Middle),
    ];
    let found = which.iter().find(|(code, _)| *code == raw.code);
    match (found, raw.value) {
        (Some(&(_, button)), 0 | 1) => Seen::Button {
            button,
            down: raw.value == 1,
            raw,
        },
        _ => Seen::Other(raw),
    }
}
