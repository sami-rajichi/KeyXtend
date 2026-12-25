//! Typing through a route, as both sessions do: the board read once from the route's keymap and state, chords by the
//! table's keycodes, and Wayland's route, which lends no keycode, refusing a character its keymap lacks before sending.

use super::{ALTGR_KEY, SHIFT_KEY, SPARE, arabic, english};
use crate::inject::{Op, Route, board, none_sent, press_on, taps, type_on, types_on};
use crate::keymap::{Keymap, LEVEL3, Now};
use kx_module_api::ports::{InjectError, Scan, TextRoute};
use std::sync::{Arc, Mutex, PoisonError};

/// The scan codes of left Shift and A, and A's X11 keycode.
const SHIFT_SCAN: u16 = 0x2A;
const A_SCAN: u16 = 0x1E;
const KEY_A: u8 = 38;

/// A route over a fixed keymap and state that records each plan it is given.
struct FakeRoute {
    read: Option<(Arc<Keymap>, Now)>,
    spare: Option<u8>,
    sent: Mutex<Vec<Vec<Op>>>,
}

impl FakeRoute {
    /// A route over `map` in its first group with nothing held, lending `spare`.
    fn new(map: Keymap, spare: Option<u8>) -> Self {
        let now = Now { group: 0, mix: 0 };
        Self {
            read: Some((Arc::new(map), now)),
            spare,
            sent: Mutex::default(),
        }
    }

    fn sent(&self) -> Vec<Vec<Op>> {
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Route for FakeRoute {
    fn read(&self) -> Option<(Arc<Keymap>, Now)> {
        self.read.clone()
    }

    fn spare(&self) -> Option<u8> {
        self.spare
    }

    fn send(&self, plan: &[Op]) -> Result<(), InjectError> {
        let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
        sent.push(plan.to_vec());
        Ok(())
    }
}

#[test]
fn wayland_types_what_its_keymap_has_and_refuses_the_rest_sending_nothing() {
    let route = FakeRoute::new(english(), None);
    assert_eq!(type_on(&route, "a", TextRoute::Unicode), Ok(()));
    assert_eq!(route.sent(), [taps(&[], KEY_A)]);
    for by in [TextRoute::Unicode, TextRoute::Keys] {
        assert_eq!(type_on(&route, "aش", by), Err(InjectError::Unmappable));
        assert!(!types_on(&route, "aش", by) && types_on(&route, "a", by));
    }
    assert_eq!(route.sent().len(), 1, "nothing of the refused text went");
}

#[test]
fn x11_lends_its_spare_keycode_for_the_same_character() {
    let route = FakeRoute::new(english(), Some(SPARE));
    assert_eq!(type_on(&route, "ش", TextRoute::Unicode), Ok(()));
    assert!(route.sent()[0].contains(&Op::Bind(SPARE, 'ش')));
}

#[test]
fn a_route_that_cannot_read_its_keyboard_sends_nothing() {
    let route = FakeRoute {
        read: None,
        ..FakeRoute::new(english(), None)
    };
    assert_eq!(type_on(&route, "a", TextRoute::Unicode), Err(none_sent(1)));
    let told = types_on(&route, "ش", TextRoute::Unicode);
    assert!(told, "nothing is known to be missing");
    assert_eq!(route.sent(), Vec::<Vec<Op>>::new());
}

#[test]
fn a_chord_goes_by_the_tables_keycodes_and_one_it_lacks_sends_nothing() {
    let route = FakeRoute::new(english(), None);
    let (shift, a) = (Scan::new(SHIFT_SCAN), Scan::new(A_SCAN));
    assert_eq!(press_on(&route, &[shift], a), Ok(()));
    assert_eq!(route.sent(), [taps(&[SHIFT_KEY], KEY_A)]);
    assert_eq!(press_on(&route, &[Scan::new(0)], a), Err(none_sent(4)));
    assert_eq!(route.sent().len(), 1);
}

#[test]
fn the_board_finds_shift_and_the_third_level_in_the_group_in_use() {
    let map = arabic();
    let now = Now {
        group: 0,
        mix: LEVEL3,
    };
    let b = board(&map, now, None).unwrap();
    assert_eq!((b.shift, b.level3), (Some(SHIFT_KEY), Some(ALTGR_KEY)));
    assert_eq!((b.mix, b.spare), (LEVEL3, None));
    let us = english();
    let b = board(&us, now, Some(SPARE)).unwrap();
    assert_eq!(b.level3, None, "English's right Alt is Alt");
}
