//! The EIS keyboard as a route over the wire fake: it sends only while the compositor lets it, and a write the
//! compositor does not take shuts the link and ends typing; and the layout and Caps Lock a compositor never says.

use super::FakeWire;
use crate::inject::{Op, Route, none_sent, taps};
use crate::keymap::tests::{Kind, MASKS, bare, group, keymap, sym};
use crate::keymap::{self, Keymap, LOCK, Now};
use crate::wayland::InFront;
use crate::wayland::again::Again;
use crate::wayland::device::Held;
use crate::wayland::keyboard::{Keyboard, Light, Live};
use crate::wayland::known::Known;
use std::sync::Arc;
use std::thread;

/// The device the keyboard types through, and another the compositor names.
const ONE: u32 = 1;
const TWO: u32 = 2;

/// Left Shift (X11 50) held over A (X11 38), as the wire is given it.
const SENT: [&str; 7] = [
    "start", "down 42", "down 30", "up 30", "up 42", "stop", "flush",
];

/// Caps Lock (X11 66).
const CAPS: u8 = 66;

fn plan() -> Vec<Op> {
    taps(&[50], 38)
}

/// A keyboard on device `ONE`, paused as a new device is, over `wire`, on a PC with no Caps Lock light.
fn keyboard(wire: FakeWire) -> Keyboard<FakeWire> {
    lit(wire, || None)
}

/// The same on a PC whose Caps Lock light is `light`.
fn lit(wire: FakeWire, light: Light) -> Keyboard<FakeWire> {
    let a = group(Kind::Alpha, &[sym('a'), sym('A')]);
    let caps = bare(keymap::TABLE.as_ref().unwrap().keys.caps);
    let keys = vec![(38, vec![a]), (CAPS, vec![group(Kind::One, &[caps])])];
    let held = Held::new(Arc::new(keymap(keys)));
    let board = Keyboard::new(light, Arc::default());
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

#[test]
fn caps_lock_the_compositor_never_says_is_the_light_s_until_it_says() {
    let board = lit(FakeWire::default(), || Some(true));
    assert!(board.caps_on());
    board.update(&ONE, |h| h.modifiers(0, 0, 0, 0));
    assert!(!board.caps_on(), "the compositor's word wins");
    assert!(!lit(FakeWire::default(), || Some(false)).caps_on());
}

#[test]
fn with_no_light_our_own_presses_tell_caps_lock() {
    let board = keyboard(FakeWire::default());
    let _ = board.send(&taps(&[], CAPS));
    assert!(!board.caps_on(), "a refused press changed nothing");
    board.update(&ONE, |h| h.resumed = true);
    board.send(&taps(&[], CAPS)).unwrap();
    assert!(board.caps_on());
    board.send(&plan()).unwrap();
    assert!(board.caps_on(), "another key leaves it");
    board.send(&taps(&[], CAPS)).unwrap();
    assert!(!board.caps_on());
}

#[test]
fn the_next_key_brings_back_a_keyboard_that_went() {
    let (wire, again) = (FakeWire::default(), Arc::new(Again::default()));
    let board = Arc::new(Keyboard::new(|| None, Arc::clone(&again)));
    let asks = {
        let (board, wire) = (Arc::clone(&board), wire.clone());
        let held = Held::new(Arc::new(keymap(Vec::new())));
        thread::spawn(move || {
            assert!(again.rest(), "a key wants it");
            board.set(Live {
                id: ONE,
                held,
                wire,
            });
            board.update(&ONE, |h| h.resumed = true);
            again.told();
        })
    };
    while !board.ready() {
        board.wake();
        thread::yield_now();
    }
    asks.join().unwrap();
    assert_eq!(board.send(&plan()), Ok(()));
    assert_eq!(wire.noted(), SENT);
}

/// The layout in front, known at this group or not at all.
struct At(Option<u32>);

impl InFront for At {
    fn group_in(&self, _: &Keymap) -> Option<u32> {
        self.0
    }
}

#[test]
fn the_layout_in_front_stands_in_until_the_compositor_says_one() {
    let keyboard = Arc::new(lit(FakeWire::default(), || Some(true)));
    let on = |at| Known {
        keyboard: Arc::clone(&keyboard),
        front: Arc::new(At(at)),
    };
    let now = |at| on(at).read().unwrap().1;
    assert_eq!(
        now(Some(2)),
        Now {
            group: 2,
            mix: LOCK
        }
    );
    assert_eq!(now(None).group, 0, "nothing knows it");
    keyboard.update(&ONE, |h| h.modifiers(0, 0, 0, 1));
    assert_eq!(now(Some(2)), Now { group: 1, mix: 0 });
    keyboard.clear();
    assert!(on(Some(2)).read().is_none());
}
