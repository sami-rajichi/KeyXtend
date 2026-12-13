//! The EIS keyboard as a route over the wire fake: it sends only while the compositor lets it, and a write the
//! compositor does not take shuts the link and ends typing.

use super::FakeWire;
use crate::inject::{Op, Route, none_sent, taps};
use crate::keymap::tests::{Kind, MASKS, group, keymap, sym};
use crate::wayland::device::Held;
use crate::wayland::keyboard::{Keyboard, Live};
use std::sync::Arc;

/// The device the keyboard types through, and another the compositor names.
const ONE: u32 = 1;
const TWO: u32 = 2;

/// Left Shift (X11 50) held over A (X11 38), as the wire is given it.
const SENT: [&str; 7] = [
    "start", "down 42", "down 30", "up 30", "up 42", "stop", "flush",
];

fn plan() -> Vec<Op> {
    taps(&[50], 38)
}

/// A keyboard on device `ONE`, paused as a new device is, over `wire`.
fn keyboard(wire: FakeWire) -> Keyboard<FakeWire> {
    let a = group(Kind::Alpha, &[sym('a'), sym('A')]);
    let held = Held::new(Arc::new(keymap(vec![(38, vec![a])])));
    let board = Keyboard::default();
    board.set(Live {
        id: ONE,
        held,
        wire,
    });
    board
}

#[test]
fn no_keyboard_yet_reads_nothing_and_sends_nothing() {
    let board = Keyboard::<FakeWire>::default();
    assert!(board.read().is_none());
    assert!(!board.caps_on());
    assert_eq!(board.spare(), None, "no client may rebind a key");
    assert_eq!(board.send(&plan()), Err(none_sent(4)));
}

#[test]
fn a_paused_keyboard_refuses_and_sends_once_the_compositor_resumes_it() {
    let wire = FakeWire::default();
    let board = keyboard(wire.clone());
    assert_eq!(board.send(&plan()), Err(none_sent(4)));
    assert!(wire.noted().is_empty(), "nothing went while paused");
    board.update(&TWO, |h| h.resumed = true);
    assert_eq!(board.send(&plan()), Err(none_sent(4)), "another device");
    board.update(&ONE, |h| h.resumed = true);
    assert_eq!(board.send(&[Op::Bind(200, 'ش')]), Err(none_sent(1)));
    assert!(wire.noted().is_empty(), "a bind never reaches the wire");
    assert_eq!(board.send(&plan()), Ok(()));
    assert_eq!(wire.noted(), SENT);
}

#[test]
fn a_write_the_compositor_does_not_take_shuts_the_link_and_ends_typing() {
    let wire = FakeWire {
        refuse: true,
        ..FakeWire::default()
    };
    let board = keyboard(wire.clone());
    board.update(&ONE, |h| h.resumed = true);
    assert_eq!(board.send(&plan()), Err(none_sent(4)));
    let mut want = SENT.to_vec();
    want.push("close");
    assert_eq!(wire.noted(), want, "the held keys go with the link");
    assert!(board.read().is_none(), "the keyboard is gone");
    assert_eq!(board.send(&plan()), Err(none_sent(4)));
    assert_eq!(wire.noted().len(), want.len(), "nothing more went");
}

#[test]
fn only_the_device_in_use_going_ends_typing_and_its_modifiers_show_caps_lock() {
    let board = keyboard(FakeWire::default());
    let [_, _, caps] = MASKS.map(u32::from);
    board.update(&ONE, |h| h.modifiers(0, 0, caps, 0));
    assert!(board.caps_on());
    board.gone(&TWO);
    assert!(board.read().is_some(), "another device went");
    board.clear();
    assert!(board.read().is_none());
    let board = keyboard(FakeWire::default());
    board.gone(&ONE);
    assert!(board.read().is_none());
}
