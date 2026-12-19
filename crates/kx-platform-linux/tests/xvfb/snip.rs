//! A freeze on X11: the screen's own pixels, the windows a pick may take, and the frozen screens under our windows.

use super::rig::{Display, guard, me, other};
use kx_module_api::ports::Rect;
use kx_platform::snip::{Desk, Seen, offered};
use kx_platform::ui::{UiError, WindowGuard};
use kx_platform_linux::snip::LinuxDesk;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConfigureWindowAux, ConnectionExt as _, Window,
};

/// A colour with three different parts, as X11 names it and as a frozen pixel holds it.
const COLOUR: u32 = 0x0011_2233;
const BGR: [u8; 3] = [0x33, 0x22, 0x11];

/// Moves `win` to `rect`.
fn put_at(d: &Display, win: Window, rect: Rect) {
    let aux = ConfigureWindowAux::new()
        .x(rect.x)
        .y(rect.y)
        .width(u32::try_from(rect.w).unwrap())
        .height(u32::try_from(rect.h).unwrap());
    let moved = d.conn.configure_window(win, &aux);
    moved.unwrap().check().unwrap();
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_freeze_holds_the_pixels_on_the_screen() {
    let (d, _turn) = Display::open();
    let win = d.window("an editor", other());
    put_at(&d, win, rect(20, 10, 100, 50));
    let paint = ChangeWindowAttributesAux::new().background_pixel(COLOUR);
    let painted = d.conn.change_window_attributes(win, &paint);
    painted.unwrap().check().unwrap();
    let cleared = d.conn.clear_area(false, win, 0, 0, 0, 0);
    cleared.unwrap().check().unwrap();
    let desk = LinuxDesk::x11();
    let screens = desk.screens();
    let got = desk.grab(&screens).unwrap();
    assert_eq!(got.len(), screens.len());
    let wide = usize::try_from(screens[0].0.w).unwrap();
    let at = (11 * wide + 21) * 4;
    let pixels = got[0].shot().bgrx().expose();
    assert_eq!(pixels[at..at + 3], BGR);
    d.gone(&[win]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_windows_come_front_first_without_ours_hidden_ones_or_the_shadow() {
    let (d, _turn) = Display::open();
    let name = |n: &str| d.atom(n);
    let (low, top) = (d.window("behind", other()), d.window("in front", other()));
    let (small, away) = (d.window("small", other()), d.window("away", other()));
    let ours = d.window("kx-keyboard", me());
    put_at(&d, low, rect(0, 0, 300, 200));
    put_at(&d, top, rect(100, 100, 300, 200));
    let shadow = name("_GTK_FRAME_EXTENTS");
    d.put(top, shadow, AtomEnum::CARDINAL, &[10, 10, 5, 15]);
    let hidden = [name("_NET_WM_STATE_HIDDEN")];
    d.put(small, name("_NET_WM_STATE"), AtomEnum::ATOM, &hidden);
    d.put(away, name("_NET_WM_DESKTOP"), AtomEnum::CARDINAL, &[1]);
    let (desktop, list) = (
        name("_NET_CURRENT_DESKTOP"),
        name("_NET_CLIENT_LIST_STACKING"),
    );
    d.put(d.root, desktop, AtomEnum::CARDINAL, &[0]);
    let stack = [low, small, away, top, ours];
    d.put(d.root, list, AtomEnum::WINDOW, &stack);
    let told = LinuxDesk::x11().windows();
    let seen: Vec<Seen> = told.iter().map(|t| t.1).collect();
    let want = [
        Seen::Ours,
        Seen::Shown,
        Seen::Cloaked,
        Seen::Minimised,
        Seen::Shown,
    ];
    assert_eq!(seen, want);
    assert_eq!(
        offered(told),
        [rect(110, 105, 280, 180), rect(0, 0, 300, 200)]
    );
    d.drop_prop(list);
    d.drop_prop(desktop);
    d.gone(&stack);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_frozen_screens_lie_under_our_windows_and_over_every_app() {
    let (d, _turn) = Display::open();
    let kb = d.free_window("kx-keyboard", me());
    let theirs = d.window("an editor", other());
    let frozen = d.free_window("kx-frozen", me());
    let bar = d.free_window("kx-bar", me());
    let guard = guard();
    assert_eq!(guard.lay_low("kx-none"), Err(UiError::NoWindow));
    assert_eq!(guard.lay_low("kx-frozen"), Ok(()));
    let stack = d.stack();
    let at = |w| stack.iter().position(|&s| s == w).unwrap();
    assert!(at(frozen) < at(kb) && at(kb) < at(bar), "{stack:?}");
    d.gone(&[kb, bar]);
    assert_eq!(guard.lay_low("kx-frozen"), Ok(()));
    assert_eq!(d.stack().last(), Some(&frozen), "alone, over {theirs}");
    d.gone(&[frozen, theirs]);
}
