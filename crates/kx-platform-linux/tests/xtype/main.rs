//! The X11 injector on a live X server: an ASCII letter, an AZERTY letter, a French dead key, and letters outside the
//! keymap, which borrow a spare keycode for one press, keep their case and give it back. Run under
//! `xvfb-run -a cargo test -p kx-platform-linux --test xtype -- --ignored`; the tests take turns on the one keyboard.
#![cfg(target_os = "linux")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

mod dead;
mod rig;

use kx_module_api::Redacted;
use kx_module_api::ports::{InputInjector, TextRoute};
use kx_platform_linux::inject::X11Injector;
use rig::{Desk, Heard};
use xkbcommon::xkb::{Keysym, keysym_to_utf32};

/// The X11 keycodes of the A, Q and 2 keys on a 105-key board (evdev plus 8).
const KEY_A: u8 = 38;
const KEY_Q: u8 = 24;
const KEY_2: u8 = 11;
/// Left Shift's keycode, and X11's Shift bit in a key event's state.
const SHIFT_L: u8 = 50;
const SHIFT_MASK: u16 = 1;

/// The character keysym `sym` types; `None` for none.
fn typed(sym: u32) -> Option<char> {
    char::from_u32(keysym_to_utf32(Keysym::new(sym))).filter(|&c| c != '\0')
}

/// Types `text` into the focused window and hears until `ups` keys went up and, when `borrows`, the keycode went back.
fn type_into(d: &Desk, text: &str, ups: usize, borrows: bool) -> Vec<Heard> {
    // The last key up's keycode emptied after it, not the server's own notice from the first keycode.
    let given_back = |h: &[Heard]| {
        let up = h.iter().rev().find_map(|e| match e {
            Heard::Up(code) => Some(*code),
            _ => None,
        });
        matches!(h.last(), Some(Heard::Bound(c, s)) if Some(*c) == up && s.iter().all(|&k| k == 0))
    };
    let enough = |h: &[Heard]| {
        let up = h.iter().filter(|e| matches!(e, Heard::Up(_))).count() >= ups;
        up && (!borrows || given_back(h))
    };
    let text = Redacted::new(text.to_owned());
    let (sent, heard) = d.hear(
        || X11Injector::new().text(&text, TextRoute::Unicode),
        enough,
    );
    assert_eq!(sent, Ok(()));
    heard
}

/// The keycodes that went down, in order.
fn downs(heard: &[Heard]) -> Vec<u8> {
    let down = |h: &Heard| {
        if let Heard::Down(code, _) = h {
            Some(*code)
        } else {
            None
        }
    };
    heard.iter().filter_map(down).collect()
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn an_ascii_letter_goes_as_its_own_key() {
    let (d, _turn) = Desk::open("us");
    let heard = type_into(&d, "a", 1, false);
    assert_eq!(heard, [Heard::Down(KEY_A, 0), Heard::Up(KEY_A)]);
    assert_eq!(typed(d.syms(KEY_A)[0]), Some('a'));
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn azerty_letters_go_as_their_french_keys() {
    let (d, _turn) = Desk::open("fr");
    let heard = type_into(&d, "aé", 2, false);
    assert_eq!(downs(&heard), [KEY_Q, KEY_2]);
    assert_eq!(
        (typed(d.syms(KEY_Q)[0]), typed(d.syms(KEY_2)[0])),
        (Some('a'), Some('é'))
    );
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn an_arabic_letter_outside_the_keymap_borrows_a_keycode_and_gives_it_back() {
    let (d, _turn) = Desk::open("us");
    let heard = type_into(&d, "ش", 1, true);
    let lent = heard.iter().find_map(|h| match h {
        Heard::Bound(code, syms) if syms.iter().any(|&s| s != 0) => Some(*code),
        _ => None,
    });
    let lent = lent.expect("a keycode bound to the letter");
    // The server also tells of its whole keymap from the first keycode on; only the lent keycode's story counts.
    let on = |h: &&Heard| matches!(h, Heard::Bound(c, _) | Heard::Down(c, _) | Heard::Up(c) if *c == lent);
    let story: Vec<&Heard> = heard.iter().filter(on).collect();
    let [
        Heard::Bound(_, syms),
        Heard::Down(..),
        Heard::Up(_),
        Heard::Bound(_, none),
    ] = story[..]
    else {
        panic!("bound, pressed, released, given back: {heard:?}");
    };
    let letter = syms.iter().find(|&&s| s != 0).copied().and_then(typed);
    assert_eq!(letter, Some('ش'));
    assert!(none.iter().all(|&s| s == 0));
    assert!(
        d.syms(lent).iter().all(|&s| s == 0),
        "the keycode is empty again"
    );
}

/// What the lent keycode typed: its keysyms as the server held them once bound, read at the level its press's Shift
/// reached, as a core client reads them.
fn lent_typed(heard: &[Heard]) -> Option<char> {
    let (lent, syms) = heard.iter().find_map(|h| match h {
        Heard::Bound(code, syms) if syms.iter().any(|&s| s != 0) => Some((*code, syms)),
        _ => None,
    })?;
    let state = heard.iter().find_map(|h| match h {
        Heard::Down(code, state) if *code == lent => Some(*state),
        _ => None,
    })?;
    let level = usize::from(state & SHIFT_MASK != 0);
    let sym = syms.get(level).copied().filter(|&s| s != 0);
    typed(sym.or_else(|| syms.first().copied())?)
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_capital_outside_the_keymap_types_as_a_capital() {
    let (d, _turn) = Desk::open("us");
    assert_eq!(lent_typed(&type_into(&d, "É", 1, true)), Some('É'));
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_latin_capital_with_arabic_in_front_types_as_a_capital() {
    let (d, _turn) = Desk::open("ara");
    assert_eq!(lent_typed(&type_into(&d, "A", 1, true)), Some('A'));
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_lent_small_letter_stays_small_while_shift_is_held() {
    let (d, _turn) = Desk::open("ara");
    let shift = d.hold(SHIFT_L);
    let heard = type_into(&d, "a", 1, true);
    drop(shift);
    assert_eq!(lent_typed(&heard), Some('a'));
}
