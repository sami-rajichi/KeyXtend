//! The X11 guard and screens on a live X server with no window manager, where the test plays one when it needs to.
//! Run under `xvfb-run -a cargo test -p kx-platform-linux --test xvfb -- --ignored`; the tests share the root window,
//! so they take turns.
#![cfg(target_os = "linux")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

mod clip;
mod focus;
mod lift;
mod place;
mod rig;
mod scale;
mod screens;
mod show;
mod snip;
mod task;
mod wheel;

use kx_platform::ui::WindowGuard;
use rig::{Display, guard, me, other};
use x11rb::protocol::xproto::{AtomEnum, EventMask};

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_guarded_window_keeps_above_on_every_desktop_and_never_takes_the_focus() {
    let (d, _turn) = Display::open();
    let kb = d.window("kx-keyboard", me());
    assert_eq!(guard().guard_own(&[], None), Ok(1));
    let hints = d.longs(kb, AtomEnum::WM_HINTS);
    assert_eq!(
        (hints[0] & 1, hints[1]),
        (1, 0),
        "the input hint is set, to false"
    );
    let protocols = d.longs(kb, d.atom("WM_PROTOCOLS"));
    assert_eq!(protocols, [d.atom("WM_DELETE_WINDOW")]);
    let states = d.longs(kb, d.atom("_NET_WM_STATE"));
    for name in ["ABOVE", "SKIP_TASKBAR", "SKIP_PAGER", "STICKY"] {
        assert!(
            states.contains(&d.atom(&format!("_NET_WM_STATE_{name}"))),
            "{name}"
        );
    }
    d.gone(&[kb]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_spared_window_and_other_apps_windows_are_left_alone() {
    let (d, _turn) = Display::open();
    let settings = d.window("Settings", me());
    let theirs = d.window("an editor", other());
    let elsewhere = d.window_on("a remote app", me(), b"another-machine");
    assert_eq!(
        guard().guard_own(&["Settings"], None),
        Ok(0),
        "our pid on another machine is not ours"
    );
    for w in [settings, theirs, elsewhere] {
        let protocols = d.longs(w, d.atom("WM_PROTOCOLS"));
        assert!(protocols.contains(&d.atom("WM_TAKE_FOCUS")));
    }
    d.gone(&[settings, theirs, elsewhere]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_window_named_top_ends_in_front() {
    let (d, _turn) = Display::open();
    let (tip, kb) = (d.window("kx-tip", me()), d.window("kx-keyboard", me()));
    assert_eq!(guard().guard_own(&[], Some("kx-tip")), Ok(2));
    let stack = d.stack();
    let at = |w| stack.iter().position(|&s| s == w).unwrap();
    assert!(at(tip) > at(kb), "{stack:?}");
    d.gone(&[tip, kb]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn with_a_window_manager_the_guard_asks_it_as_a_pager_does() {
    let (d, _turn) = Display::open();
    let kb = d.window("kx-keyboard", me());
    let check = d.atom("_NET_SUPPORTING_WM_CHECK");
    d.put(d.root, check, AtomEnum::WINDOW, &[kb]);
    d.hear(EventMask::SUBSTRUCTURE_REDIRECT);
    assert_eq!(guard().guard_own(&[], None), Ok(1));
    let got = d.messages();
    let (state, restack) = (d.atom("_NET_WM_STATE"), d.atom("_NET_RESTACK_WINDOW"));
    let asked = |m: &&(u32, u32, [u32; 5])| m.0 == kb && m.1 == state;
    let asks: Vec<[u32; 5]> = got.iter().filter(asked).map(|m| m.2).collect();
    for name in ["ABOVE", "STICKY"] {
        let wanted = d.atom(&format!("_NET_WM_STATE_{name}"));
        let pager = |a: &[u32; 5]| a[0] == 1 && a[1..3].contains(&wanted) && a[3] == 2;
        assert!(asks.iter().any(pager), "{name}: {asks:?}");
    }
    let raised = got
        .iter()
        .any(|m| m.0 == kb && m.1 == restack && m.2[0] == 2);
    assert!(raised, "a pager's restack");
    d.drop_prop(check);
    d.gone(&[kb]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_no_manager_manages_is_found_and_raised_without_asking_one() {
    let (d, _turn) = Display::open();
    let (shadow, kb) = (
        d.free_window("kx-shadow", me()),
        d.free_window("kx-keyboard", me()),
    );
    let menu = d.free_window("another app's menu", other());
    let settings = d.window("Settings", me());
    let (check, list) = (
        d.atom("_NET_SUPPORTING_WM_CHECK"),
        d.atom("_NET_CLIENT_LIST_STACKING"),
    );
    d.put(d.root, check, AtomEnum::WINDOW, &[settings]);
    d.put(d.root, list, AtomEnum::WINDOW, &[settings]);
    d.hear(EventMask::SUBSTRUCTURE_REDIRECT);
    assert_eq!(guard().guard_own(&["Settings"], None), Ok(2));
    assert_eq!(d.messages(), [], "the window manager hears nothing of them");
    let stack = d.stack();
    assert_eq!(stack[stack.len() - 2..], [shadow, kb], "over {menu}");
    d.drop_prop(list);
    d.drop_prop(check);
    d.gone(&[shadow, kb, menu, settings]);
}
