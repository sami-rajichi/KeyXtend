//! Plans over the real `us`, `fr` and `ara` keymaps, compiled by xkbcommon: a letter goes as its key, and a character
//! outside the layout borrows the spare keycode once.

use super::{SPARE, borrowed, typed};
use crate::inject::{Board, Op, taps};
use crate::keymap::tests::defaults;
use crate::keymap::{Keymap, Now, compile};
use kx_module_api::ports::{InjectError, TextRoute};

/// The X11 keycodes of the A, Q, 2 and left Shift keys (evdev plus 8).
const KEY_A: u8 = 38;
const KEY_Q: u8 = 24;
const KEY_2: u8 = 11;
const SHIFT_L: u8 = 50;

/// `layout` compiled alone with xkeyboard-config's default rules and model.
fn real(layout: &str) -> Keymap {
    compile(&defaults(layout, "")).unwrap()
}

/// The board of `map` in its first group with nothing held, as the injector reads it.
fn board(map: &Keymap) -> Board<'_> {
    let first = Now { group: 0, mix: 0 };
    crate::inject::board(map, first, Some(SPARE)).unwrap()
}

#[test]
fn us_types_its_letters_and_borrows_for_arabic() {
    let map = real("us");
    let b = board(&map);
    assert_eq!(b.shift, Some(SHIFT_L));
    assert_eq!(typed(&b, "a"), Ok(taps(&[], KEY_A)));
    assert_eq!(typed(&b, "Q"), Ok(taps(&[SHIFT_L], KEY_Q)));
    assert_eq!(typed(&b, "ش"), Ok(borrowed(&['ش'])));
}

#[test]
fn fr_types_azerty_letters_and_its_third_level() {
    let map = real("fr");
    let b = board(&map);
    assert_eq!(
        typed(&b, "a"),
        Ok(taps(&[], KEY_Q)),
        "AZERTY's a sits where QWERTY's q does"
    );
    assert_eq!(typed(&b, "é"), Ok(taps(&[], KEY_2)));
    let level3 = b.level3.expect("fr has a third-level key");
    assert_eq!(
        typed(&b, "~").map(|p| p.contains(&Op::Down(level3))),
        Ok(true)
    );
}

#[test]
fn ara_types_arabic_and_borrows_once_for_letters_outside_it() {
    let map = real("ara");
    let b = board(&map);
    assert_eq!(typed(&b, "ش"), Ok(taps(&[], KEY_A)));
    let plan = typed(&b, "éش€").unwrap();
    assert_eq!(
        plan.iter().filter(|&&op| op == Op::Unbind(SPARE)).count(),
        1
    );
    assert_eq!(plan.last(), Some(&Op::Unbind(SPARE)));
    assert_eq!(
        crate::inject::text(&b, "é", TextRoute::Keys),
        Err(InjectError::Unmappable)
    );
}
