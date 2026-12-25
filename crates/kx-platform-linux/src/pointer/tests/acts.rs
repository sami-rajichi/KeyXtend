//! The engine's acts and the hand's passed input as the kernel's events on a copy.

use super::super::acts::{act, passed};
use super::super::frame::Seen;
use super::super::place::{Place, Scale};
use super::{ABS, KEY, REL, SYN, raw, table};
use kx_module_api::ports::{Button, Point, PointerAct, Rect, Scan};

const BTN_RIGHT: u16 = 0x111;
const KEY_ESC: u16 = 1;
const KEY_A: u16 = 30;

const fn p(x: i32, y: i32) -> Point {
    Point { x, y }
}

/// The evdev code of a scan code, as the shipped table's plain range gives it.
fn keys(scan: Scan) -> Option<u16> {
    crate::keycodes::KEYCODES.as_ref()?.evdev(scan)
}

#[test]
fn a_move_steps_from_where_the_pointer_shows_and_a_still_one_sends_nothing() {
    let t = table();
    let mut place = Place::at(p(100, 100));
    let out = act(t, &mut place, None, keys, PointerAct::Move(p(103, 100)));
    assert_eq!(out, vec![raw(REL, 0, 3), raw(SYN, 0, 0)]);
    assert_eq!(
        act(t, &mut place, None, keys, PointerAct::Move(p(103, 100))),
        []
    );
}

#[test]
fn a_tablet_moves_to_its_own_axis_values() {
    let t = table();
    let screen = Rect {
        x: 0,
        y: 0,
        w: 101,
        h: 101,
    };
    let scale = Scale::new((0, 1000), (0, 1000), screen);
    let mut place = Place::at(p(0, 0));
    let out = act(
        t,
        &mut place,
        Some(&scale),
        keys,
        PointerAct::Move(p(50, 100)),
    );
    assert_eq!(
        out,
        vec![raw(ABS, 0, 500), raw(ABS, 1, 1000), raw(SYN, 0, 0)]
    );
}

#[test]
fn a_button_moves_to_its_point_then_presses_in_one_frame() {
    let t = table();
    let mut place = Place::at(p(10, 10));
    let down = act(
        t,
        &mut place,
        None,
        keys,
        PointerAct::Down(Button::Right, p(8, 10)),
    );
    let want = vec![raw(REL, 0, -2), raw(KEY, BTN_RIGHT, 1), raw(SYN, 0, 0)];
    assert_eq!(down, want);
    let up = act(
        t,
        &mut place,
        None,
        keys,
        PointerAct::Up(Button::Right, p(8, 10)),
    );
    assert_eq!(up, vec![raw(KEY, BTN_RIGHT, 0), raw(SYN, 0, 0)]);
}

#[test]
fn a_key_goes_only_when_the_copy_has_it() {
    let t = table();
    let mut place = Place::at(p(0, 0));
    let esc = act(
        t,
        &mut place,
        None,
        keys,
        PointerAct::KeyDown(Scan::new(KEY_ESC)),
    );
    assert_eq!(esc, vec![raw(KEY, KEY_ESC, 1), raw(SYN, 0, 0)]);
    let a = act(
        t,
        &mut place,
        None,
        keys,
        PointerAct::KeyUp(Scan::new(KEY_A)),
    );
    assert!(a.is_empty(), "the copy has no letter keys");
}

#[test]
fn what_passed_goes_as_it_came() {
    let t = table();
    let mut out = Vec::new();
    passed(t, Seen::Moved { dx: 0, dy: -4 }, &mut out);
    passed(
        t,
        Seen::Placed {
            x: Some(7),
            y: None,
        },
        &mut out,
    );
    passed(t, Seen::Other(raw(REL, 8, 1)), &mut out);
    assert_eq!(out, vec![raw(REL, 1, -4), raw(ABS, 0, 7), raw(REL, 8, 1)]);
}
