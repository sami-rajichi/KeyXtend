//! Plans over the real `us`, `fr` and `ara` keymaps, compiled by xkbcommon: a letter goes as its key, and a character
//! outside the layout borrows the spare keycode once. The accent table's letters are Compose's own.

use super::{SPARE, borrowed, typed};
use crate::inject::{Board, Op, taps};
use crate::keymap::tests::defaults;
use crate::keymap::{Keymap, LOCK, Now, TABLE, compile};
use kx_module_api::ports::{InjectError, TextRoute};
use std::ffi::OsStr;
use xkbcommon::xkb::{self, compose};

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

/// The characters of `text` that `layout` alone cannot type, with no keycode to borrow, as on Wayland.
fn missing(layout: &str, text: &str) -> String {
    let map = real(layout);
    let wayland = Board {
        spare: None,
        ..board(&map)
    };
    let lacks = |c: &char| typed(&wayland, &c.to_string()).is_err();
    text.chars().filter(lacks).collect()
}

#[test]
fn fr_types_french_with_no_keycode_to_borrow_but_for_its_ligatures() {
    let letters = "ÀÂÇÈÉÊËÎÏÔÙÛÜŸàâçèéêëîïôùûüÿ";
    assert_eq!(missing("fr", letters), "");
    assert_eq!(
        missing("fr", "Être à l'École, où ça « déçoit » : 100 € !"),
        ""
    );
    assert_eq!(
        missing("fr", "œŒæÆ’“”…–—\u{a0}\u{202f}"),
        "œŒ…–—\u{a0}\u{202f}"
    );
    assert_eq!(missing("us", "It's \"fine\": café’“”…–—"), "é’“”…–—");
    assert_eq!(missing("ara", "مرحباً، كيف الحال؟ 100 ٪ «»…“”"), "“”");
}

#[test]
fn fr_lifts_its_accented_letters_under_caps_lock_as_xkbcommon_does() {
    let map = real("fr");
    assert_eq!(map.sym(KEY_2, 0, LOCK).and_then(|s| s.ch), Some('É'));
    assert_eq!(map.sym(KEY_2, 0, 0).and_then(|s| s.ch), Some('é'));
}

#[test]
fn each_accented_letter_is_what_compose_joins_from_its_dead_key_and_its_letter() {
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let locale = OsStr::new("en_US.UTF-8");
    let stock = compose::Table::new_from_locale(&context, locale, compose::COMPILE_NO_FLAGS)
        .expect("X11's own Compose table");
    for dead in &TABLE.as_ref().unwrap().dead {
        let letters = dead.typed.chars().zip(dead.letters.chars());
        for (typed, letter) in letters.chain([(dead.space, ' ')]) {
            let mut state = compose::State::new(&stock, compose::STATE_NO_FLAGS);
            state.feed(xkb::Keysym::new(dead.sym));
            state.feed(xkb::utf32_to_keysym(letter.into()));
            assert_eq!(state.utf8(), Some(typed.to_string()), "{:#x}", dead.sym);
        }
    }
}
