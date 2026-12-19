//! Noting the last window in front and giving it the focus back, on X11 and through Xwayland.

use super::lift::{cover, lifted};
use super::rig::{Display, guard, guard_on, me, other};
use kx_platform::ui::{FocusToken, WindowGuard};
use kx_platform_linux::Server;
use x11rb::protocol::xproto::{AtomEnum, EventMask};

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_watch_notes_each_window_that_comes_to_the_front() {
    let (d, _turn) = Display::open();
    let kb = d.window("kx-keyboard", me());
    let (editor, browser) = (
        d.window("an editor", other()),
        d.window("a browser", other()),
    );
    let guard = guard();
    assert_eq!(guard.guard_own(&[], None), Ok(1));
    d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
    let active = d.atom("_NET_ACTIVE_WINDOW");
    d.put(d.root, active, AtomEnum::WINDOW, &[editor]);
    // The watch answers changes in turn, so once it lifts our window back it has noted the editor.
    cover(&d, browser, &[editor, kb, browser]);
    assert!(lifted(&d, kb).is_some(), "the watch caught up");
    d.put(d.root, active, AtomEnum::WINDOW, &[kb]);
    let front = guard.last_front().map(FocusToken::raw);
    assert_eq!(
        front,
        Some(u64::from(editor)),
        "noted, though the browser lies higher"
    );
    d.drop_prop(active);
    d.drop_prop(d.atom("_NET_CLIENT_LIST_STACKING"));
    drop(guard);
    d.gone(&[kb, editor, browser]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_focus_goes_back_to_the_last_window_in_front() {
    let (d, _turn) = Display::open();
    let (editor, settings) = (d.window("an editor", other()), d.window("Settings", me()));
    let active = d.atom("_NET_ACTIVE_WINDOW");
    d.put(d.root, active, AtomEnum::WINDOW, &[settings]);
    let guard = guard();
    assert_eq!(
        guard.last_front().map(FocusToken::raw),
        Some(u64::from(editor))
    );
    guard.give_back(Some("Settings"));
    assert_ne!(d.focus(), editor, "Settings keeps it");
    guard.give_back(None);
    assert_eq!(d.focus(), editor);
    d.drop_prop(active);
    d.gone(&[editor, settings]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn on_wayland_no_window_is_guessed_from_the_stack() {
    // Through Xwayland the front window may be a Wayland app X11 cannot see, so the topmost X11 window is no guess.
    let (d, _turn) = Display::open();
    let (editor, settings) = (d.window("an editor", other()), d.window("Settings", me()));
    let active = d.atom("_NET_ACTIVE_WINDOW");
    d.put(d.root, active, AtomEnum::WINDOW, &[settings]);
    let guard = guard_on(Server::Wayland);
    assert_eq!(guard.last_front(), None);
    let before = d.focus();
    guard.give_back(None);
    assert_eq!(d.focus(), before, "nothing given");
    d.drop_prop(active);
    d.gone(&[editor, settings]);
}
