//! The guard's watch: a window that comes over ours is lifted back, past the cap only once the pause ends, and never
//! over a window in a higher layer.

use super::rig::{Display, guard, me, other};
use kx_platform::ui::WindowGuard;
use std::time::{Duration, Instant};
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ConfigureWindowAux, ConnectionExt as _, EventMask, StackMode, Window,
};

/// The cap's window in the pause test: long enough to measure, short enough to wait out.
const PAUSE: Duration = Duration::from_millis(300);

/// Raises `theirs` over everything, then lists `stack` as the window manager's stacking list, bottom to top.
pub(super) fn cover(d: &Display, theirs: Window, stack: &[Window]) {
    let over = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
    d.conn
        .configure_window(theirs, &over)
        .unwrap()
        .check()
        .unwrap();
    d.put(
        d.root,
        d.atom("_NET_CLIENT_LIST_STACKING"),
        AtomEnum::WINDOW,
        stack,
    );
}

/// The guard's next restack of `kb`, as the root hears it.
pub(super) fn lifted(d: &Display, kb: Window) -> Option<Event> {
    d.wait_for(|e| matches!(e, Event::ConfigureNotify(c) if c.window == kb))
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_that_comes_over_ours_is_lifted_back() {
    let (d, _turn) = Display::open();
    let (kb, theirs) = (
        d.window("kx-keyboard", me()),
        d.window("an above window", other()),
    );
    let guard = guard();
    assert_eq!(guard.guard_own(&[], None), Ok(1));
    d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
    cover(&d, theirs, &[kb, theirs]);
    assert!(lifted(&d, kb).is_some(), "the guard lifted our window back");
    assert_eq!(d.stack().last(), Some(&kb));
    d.drop_prop(d.atom("_NET_CLIENT_LIST_STACKING"));
    drop(guard);
    d.gone(&[kb, theirs]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_in_a_higher_layer_is_left_above_ours() {
    let (d, _turn) = Display::open();
    let kb = d.window("kx-keyboard", me());
    let (full, theirs) = (
        d.window("a full-screen game", other()),
        d.window("an above window", other()),
    );
    let fullscreen = d.atom("_NET_WM_STATE_FULLSCREEN");
    d.put(full, d.atom("_NET_WM_STATE"), AtomEnum::ATOM, &[fullscreen]);
    let guard = guard();
    assert_eq!(guard.guard_own(&[], None), Ok(1));
    d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
    cover(&d, full, &[kb, full]);
    cover(&d, theirs, &[kb, full, theirs]);
    let Some(Event::ConfigureNotify(c)) = lifted(&d, kb) else {
        panic!("the above window still covers ours");
    };
    assert_eq!(
        c.above_sibling, theirs,
        "lifted once, for the above window alone"
    );
    d.drop_prop(d.atom("_NET_CLIENT_LIST_STACKING"));
    drop(guard);
    d.gone(&[kb, full, theirs]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn past_the_cap_a_lift_waits_out_the_pause() {
    let (d, _turn) = Display::open();
    let (kb, theirs) = (
        d.window("kx-keyboard", me()),
        d.window("an above window", other()),
    );
    let guard = guard();
    guard.cap_lifts(1, PAUSE);
    assert_eq!(guard.guard_own(&[], None), Ok(1));
    d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
    cover(&d, theirs, &[kb, theirs]);
    assert!(lifted(&d, kb).is_some(), "the first lift passes");
    let start = Instant::now();
    cover(&d, theirs, &[kb, theirs]);
    assert!(lifted(&d, kb).is_some(), "lifted again as the pause ends");
    assert!(start.elapsed() >= PAUSE, "not before the pause ends");
    d.drop_prop(d.atom("_NET_CLIENT_LIST_STACKING"));
    drop(guard);
    d.gone(&[kb, theirs]);
}
