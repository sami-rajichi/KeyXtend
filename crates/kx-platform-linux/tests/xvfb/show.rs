//! A window of ours that comes on screen again (ADR-0092): on top with those it owns, as on Windows, while one laid low
//! goes back under the others, and one pixel of ours stays under everything, so GNOME follows the order.

use super::rig::{Display, guard, me, other};
use kx_platform::ui::WindowGuard;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, EventMask, Window};

/// Hides `win` and shows it again, as Qt does.
fn again(d: &Display, win: Window) {
    d.conn.unmap_window(win).unwrap().check().unwrap();
    d.conn.map_window(win).unwrap().check().unwrap();
}

/// Waits for the watch to restack `win`.
fn moved(d: &Display, win: Window) {
    let got = d.wait_for(|e| matches!(e, Event::ConfigureNotify(c) if c.window == win));
    assert!(got.is_some(), "the watch put it in its place");
}

/// Whether `stack` has `wins` in this order, bottom to top.
fn rising(stack: &[Window], wins: &[Window]) -> bool {
    let at = |w: &Window| stack.iter().position(|s| s == w).unwrap();
    wins.is_sorted_by_key(at)
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_that_shows_again_goes_on_top_with_the_one_it_shadows() {
    let (d, _turn) = Display::open();
    let shadow = d.free_window("kx-shadow", me());
    let strip = d.free_window("kx-strip", me());
    d.put(
        strip,
        AtomEnum::WM_TRANSIENT_FOR,
        AtomEnum::WINDOW,
        &[shadow],
    );
    let kb = d.free_window("kx-keyboard", me());
    let guard = guard();
    assert_eq!(guard.guard_own(&["kx-strip"], Some("kx-keyboard")), Ok(1));
    d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
    again(&d, shadow);
    moved(&d, strip);
    let stack = d.stack();
    assert!(rising(&stack, &[kb, shadow, strip]), "{stack:?}");
    drop(guard);
    d.gone(&[shadow, strip, kb]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn frozen_screens_that_show_again_never_cover_the_keyboard() {
    let (d, _turn) = Display::open();
    let kb = d.free_window("kx-keyboard", me());
    let frozen = d.free_window("kx-frozen", me());
    let guard = guard();
    assert_eq!(guard.guard_own(&["kx-frozen"], None), Ok(1));
    assert_eq!(guard.lay_low("kx-frozen"), Ok(()));
    let late = d.free_window("kx-notice", me());
    d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
    // As Qt may make the window anew, it comes on top of the others.
    d.gone(&[frozen]);
    let frozen = d.free_window("kx-frozen", me());
    moved(&d, frozen);
    let stack = d.stack();
    assert!(rising(&stack, &[frozen, kb, late]), "{stack:?}");
    drop(guard);
    d.gone(&[kb, frozen, late]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn an_outline_laid_under_the_keyboard_stays_there_as_the_others_come_up() {
    let (d, _turn) = Display::open();
    let shadow = d.free_window("kx-shadow", me());
    let kb = d.free_window("kx-keyboard", me());
    d.put(kb, AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW, &[shadow]);
    let edges = ["kx-edge"; 2].map(|title| d.free_window(title, me()));
    let guard = guard();
    assert_eq!(guard.guard_own(&[], None), Ok(4));
    assert_eq!(guard.lay_under("kx-edge", "kx-keyboard"), Ok(()));
    let tip = d.free_window("kx-tip", me());
    d.put(tip, AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW, &[kb]);
    assert_eq!(guard.guard_own(&[], None), Ok(5), "guarded all the same");
    let stack = d.stack();
    for edge in edges {
        assert!(rising(&stack, &[shadow, edge, kb, tip]), "{stack:?}");
    }
    drop(guard);
    d.gone(&[shadow, kb, tip]);
    d.gone(&edges);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn one_pixel_lies_under_every_window_once_ours_are_ordered() {
    let (d, _turn) = Display::open();
    let theirs = d.window("an editor", other());
    let kb = d.free_window("kx-keyboard", me());
    let guard = guard();
    assert_eq!(guard.lift_alone("kx-keyboard"), Ok(()));
    let low = d.stack()[0];
    let size = d.conn.get_geometry(low).unwrap().reply().unwrap();
    let kind = d.conn.get_window_attributes(low).unwrap().reply().unwrap();
    assert_eq!((size.width, size.height), (1, 1));
    assert!(size.x < 0 && size.y < 0, "off the screen");
    assert!(kind.override_redirect, "no window manager lists it");
    assert!(rising(&d.stack(), &[low, theirs, kb]));
    d.gone(&[kb, theirs]);
}
