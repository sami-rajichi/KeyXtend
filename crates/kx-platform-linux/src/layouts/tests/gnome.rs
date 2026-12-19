//! GNOME's switch planned with no desktop: the shell's order, our prediction standing in for it, the one press that
//! reaches a source, and the shipped bindings' keys.

use super::super::gnome::{Predicted, Source, Step, Way, current, order, presses, step, to_front};
use super::table;
use crate::inject::Op;
use crate::keymap::Keymap;
use crate::keymap::tests::{Kind, bare, group, keymap, sym};
use kx_module_api::Mono;
use std::time::Duration;

/// The X11 keycodes of left Super, left Shift and Space.
const SUPER: u8 = 133;
const SHIFT: u8 = 50;
const SPACE: u8 = 65;
/// The keysyms of left Super and left Shift.
const SUPER_L: u32 = 0xffeb;
const SHIFT_L: u32 = 0xffe1;

/// GNOME's XKB sources `ids`.
pub(super) fn xkb(ids: &[&str]) -> Vec<Source> {
    ids.iter().map(|i| ("xkb".into(), (*i).into())).collect()
}

/// A keymap with left Super, left Shift and Space, each on its usual keycode, or without Super.
pub(super) fn board(with_super: bool) -> Keymap {
    let one = |code: u8, s| (code, vec![group(Kind::One, &[s])]);
    let mut keys = vec![one(SHIFT, bare(SHIFT_L)), one(SPACE, sym(' '))];
    if with_super {
        keys.push(one(SUPER, bare(SUPER_L)));
    }
    keymap(keys)
}

/// One forward press: Super down, a tap of Space, Super up.
pub(super) fn forward() -> Vec<Op> {
    vec![
        Op::Down(SUPER),
        Op::Down(SPACE),
        Op::Up(SPACE),
        Op::Up(SUPER),
    ]
}

/// One backward press: Shift and Super down, a tap of Space, both up.
pub(super) fn backward() -> Vec<Op> {
    let (down, up) = (Op::Down, Op::Up);
    vec![
        down(SHIFT),
        down(SUPER),
        down(SPACE),
        up(SPACE),
        up(SUPER),
        up(SHIFT),
    ]
}

#[test]
fn the_order_is_the_shells_then_the_rest_of_the_sources() {
    let sources = xkb(&["us", "fr", "ara"]);
    let want = xkb(&["ara", "us", "fr"]);
    assert_eq!(order(&xkb(&["ara", "us"]), &sources), want);
    assert_eq!(
        order(&[], &sources),
        sources,
        "no order read keeps the sources' own"
    );
    let stale = xkb(&["de", "fr", "fr"]);
    let once = xkb(&["fr", "us", "ara"]);
    assert_eq!(
        order(&stale, &sources),
        once,
        "a source gone or named twice counts once"
    );
}

#[test]
fn one_press_reaches_the_second_or_the_last_source_only() {
    assert_eq!(step(3, 0), Step::Here);
    assert_eq!(step(3, 1), Step::Press(Way::Forward));
    assert_eq!(step(3, 2), Step::Press(Way::Backward));
    assert_eq!(step(2, 1), Step::Press(Way::Forward));
    assert_eq!(step(4, 2), Step::Far);
    let fronted = to_front(xkb(&["us", "fr", "ara"]), 2);
    assert_eq!(fronted, xkb(&["ara", "us", "fr"]));
    assert_eq!(to_front(xkb(&["us"]), 3), xkb(&["us"]));
}

#[test]
fn our_prediction_stands_until_the_shell_writes_or_its_time_passes() {
    let sources = xkb(&["us", "fr", "ara"]);
    let read = sources.clone();
    let at = Mono::from_us(1);
    let p = Predicted {
        at,
        read: read.clone(),
        order: xkb(&["fr", "us", "ara"]),
    };
    let keep = Duration::from_millis(table().limits.mru_ms);
    assert_eq!(current(&read, &sources, Some(&p), at, keep), p.order);
    let late = at.saturating_add(keep);
    assert_eq!(current(&read, &sources, Some(&p), late, keep), read);
    let written = xkb(&["ara", "fr", "us"]);
    assert_eq!(current(&written, &sources, Some(&p), at, keep), written);
    assert_eq!(current(&read, &sources, None, at, keep), read);
}

#[test]
fn the_shipped_bindings_press_super_space_and_shift_super_space() {
    let t = table();
    let map = board(true);
    assert_eq!(presses(&map, 0, &t.gnome.forward), Some(forward()));
    assert_eq!(presses(&map, 0, &t.gnome.backward), Some(backward()));
    assert_eq!(presses(&board(false), 0, &t.gnome.forward), None);
}
