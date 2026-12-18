//! The EIS keyboard device, pure (P15, ADR-0075): a plan's presses as evdev codes in one emulation sequence, each key in
//! a frame of its own as EIS asks, the device's state they are planned from, and its keymap's text. `eis` gives the wire.

use crate::inject::Op;
use crate::keycodes::Keycodes;
use crate::keymap::{Keymap, Now};
use std::sync::Arc;

/// What carries input to the compositor: one EIS device.
pub(crate) trait Wire {
    /// The device, as the compositor's events name it.
    type Id: PartialEq;
    /// Starts one emulation sequence.
    fn start(&mut self);
    /// Ends the sequence.
    fn stop(&mut self);
    /// Sends what was written; false when the compositor did not take it in time.
    fn flush(&mut self) -> bool;
    /// Shuts the link, so the compositor removes the device and lets go of every key it holds.
    fn close(&mut self);
}

/// A keyboard device's wire.
pub(crate) trait Keys: Wire {
    /// Key `code`, an evdev code, goes down or up, in a frame of its own.
    fn key(&mut self, code: u32, down: bool);
}

/// A pointer device's wire.
pub(crate) trait Wheel: Wire {
    /// The pointer moves by `away`, in the compositor's pixels, in a frame of its own.
    fn go(&mut self, away: [f64; 2]);
    /// The wheel turns by `by`, in the compositor's pixels, in a frame of its own.
    fn nudge(&mut self, by: [f64; 2]);
    /// The wheel turns one notch by `step`, in a frame of its own.
    fn notch(&mut self, step: [i32; 2]);
}

/// Each step of `plan` as an evdev code going down or up; `None` when a step binds a keycode, which Wayland allows no
/// client, or a keycode has no evdev code.
pub(crate) fn keys(plan: &[Op], codes: &Keycodes) -> Option<Vec<(u32, bool)>> {
    let key = |op: &Op| match *op {
        Op::Down(code) => codes.evdev_of(code).map(|c| (c, true)),
        Op::Up(code) => codes.evdev_of(code).map(|c| (c, false)),
        Op::Bind(..) | Op::Settle | Op::Unbind(_) => None,
    };
    plan.iter().map(key).collect()
}

/// Sends `keys` on `wire` in one sequence; false when the compositor did not take them.
pub(crate) fn emit(keys: &[(u32, bool)], wire: &mut impl Keys) -> bool {
    wire.start();
    for &(code, down) in keys {
        wire.key(code, down);
    }
    wire.stop();
    wire.flush()
}

/// The keyboard device as EIS tells it: its keymap, the group and modifiers once said, and whether it may send now.
pub(crate) struct Held {
    pub map: Arc<Keymap>,
    pub said: Option<Now>,
    pub resumed: bool,
}

impl Held {
    /// A new device over `map`: paused, with nothing said yet.
    pub(crate) fn new(map: Arc<Keymap>) -> Self {
        Self {
            map,
            said: None,
            resumed: false,
        }
    }

    /// The modifier state and effective group the compositor sent.
    pub(crate) fn modifiers(&mut self, depressed: u32, latched: u32, locked: u32, group: u32) {
        let mix = self.map.mix(depressed | latched | locked);
        self.said = Some(Now { group, mix });
    }
}

/// The size `size` a keymap names, when it holds something and stays within `max` bytes.
pub(crate) fn keymap_len(size: u32, max: usize) -> Option<usize> {
    usize::try_from(size).ok().filter(|&n| n > 0 && n <= max)
}

/// The keymap text in `bytes`, up to the NUL a C string ends with; `None` when it is not UTF-8.
pub(crate) fn keymap_text(mut bytes: Vec<u8>) -> Option<String> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    bytes.truncate(end);
    String::from_utf8(bytes).ok()
}
