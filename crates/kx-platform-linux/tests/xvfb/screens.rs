//! The screens' work areas and DPI, and the keyboard's click-through shape.

use super::rig::{Display, guard, me, other};
use kx_module_api::ports::Rect;
use kx_platform::ui::{Screens, WindowGuard};
use kx_platform_linux::x11::X11Screens;
use x11rb::protocol::Event;
use x11rb::protocol::shape::{ConnectionExt as _, SK};
use x11rb::protocol::xproto::{AtomEnum, EventMask};

/// The height the tests' panels take at the top.
const PANEL: i32 = 24;

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_screens_follow_the_work_area_and_xft_dpi() {
    let (d, _turn) = Display::open();
    let screens = X11Screens::new();
    let first = screens.work_areas();
    assert_eq!(first.iter().filter(|s| s.primary).count(), 1, "{first:?}");
    let whole = first[0].rect;
    assert_eq!((whole.x, whole.y, first[0].dpi), (0, 0, 96));
    let (resources, workarea) = (d.atom("RESOURCE_MANAGER"), d.atom("_NET_WORKAREA"));
    d.put_text(
        d.root,
        resources,
        AtomEnum::STRING,
        b"Xft.antialias:\t1\nXft.dpi:\t192\n",
    );
    let area = [0, PANEL, whole.w, whole.h - PANEL].map(|n| u32::try_from(n).unwrap());
    d.put(d.root, workarea, AtomEnum::CARDINAL, &area);
    let now = screens.work_areas();
    assert_eq!(
        now[0].rect,
        Rect {
            y: PANEL,
            h: whole.h - PANEL,
            ..whole
        }
    );
    assert_eq!(now[0].dpi, 192);
    assert!(screens.cursor().is_ok());
    d.drop_prop(resources);
    d.drop_prop(workarea);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_work_area_left_in_the_old_scale_fills_the_screen_again() {
    let (d, _turn) = Display::open();
    let screens = X11Screens::new();
    let whole = screens.work_areas()[0].rect;
    let (size, workarea) = (d.atom("_NET_DESKTOP_GEOMETRY"), d.atom("_NET_WORKAREA"));
    let half = |n: i32| u32::try_from(n / 2).unwrap();
    let units = [half(whole.w), half(whole.h)];
    d.put(d.root, size, AtomEnum::CARDINAL, &units);
    let old = [0, half(PANEL * 2), units[0], half(whole.h - PANEL * 2)];
    d.put(d.root, workarea, AtomEnum::CARDINAL, &old);
    let cut = Rect {
        y: PANEL * 2,
        h: whole.h - PANEL * 2,
        ..whole
    };
    assert_eq!(screens.work_areas()[0].rect, cut);
    for prop in [size, workarea] {
        d.drop_prop(prop);
    }
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_new_scale_moves_each_of_our_windows_a_pixel_and_back() {
    let (d, _turn) = Display::open();
    let wins = ["kx-shadow", "kx-keyboard"].map(|title| d.free_window(title, me()));
    let theirs = d.free_window("a menu", other());
    let guard = guard();
    assert_eq!(guard.guard_own(&[], None), Ok(2));
    d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
    let resources = d.atom("RESOURCE_MANAGER");
    d.put_text(d.root, resources, AtomEnum::STRING, b"Xft.dpi:\t120\n");
    let mut seen = Vec::new();
    while seen.len() < wins.len() * 2 {
        let moved = d.wait_for(|e| matches!(e, Event::ConfigureNotify(_)));
        let Some(Event::ConfigureNotify(c)) = moved else {
            panic!("each window moves and comes back: {seen:?}");
        };
        // The floor and a restack tell the same event with the window where it was.
        if c.window == theirs || wins.contains(&c.window) {
            seen.push((c.window, c.x));
        }
    }
    let [shadow, kb] = wins;
    assert_eq!(seen, [(shadow, 1), (shadow, 0), (kb, 1), (kb, 0)]);
    drop(guard);
    d.drop_prop(resources);
    d.gone(&[shadow, kb, theirs]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn mutters_per_monitor_work_area_wins_where_it_is_published() {
    let (d, _turn) = Display::open();
    let screens = X11Screens::new();
    let whole = screens.work_areas()[0].rect;
    let (supported, desktop) = (d.atom("_NET_SUPPORTED"), d.atom("_NET_CURRENT_DESKTOP"));
    let listed = d.atom("_GTK_WORKAREAS_D1");
    d.put(d.root, desktop, AtomEnum::CARDINAL, &[1]);
    let area = [0, PANEL * 2, whole.w, whole.h - PANEL * 2].map(|n| u32::try_from(n).unwrap());
    d.put(d.root, listed, AtomEnum::CARDINAL, &area);
    assert_eq!(
        screens.work_areas()[0].rect,
        whole,
        "only while the manager says it publishes them"
    );
    d.put(
        d.root,
        supported,
        AtomEnum::ATOM,
        &[d.atom("_GTK_WORKAREAS")],
    );
    let cut = Rect {
        y: PANEL * 2,
        h: whole.h - PANEL * 2,
        ..whole
    };
    assert_eq!(screens.work_areas()[0].rect, cut);
    for prop in [supported, desktop, listed] {
        d.drop_prop(prop);
    }
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_shape_lets_clicks_through_outside_its_rects() {
    let (d, _turn) = Display::open();
    let kb = d.window("kx-shaped", me());
    let keys = Rect {
        x: 10,
        y: 5,
        w: 30,
        h: 20,
    };
    assert_eq!(guard().shape("kx-shaped", &[keys]), Ok(()));
    let ask = d.conn.shape_get_rectangles(kb, SK::INPUT);
    let got = ask.unwrap().reply().unwrap().rectangles;
    let got: Vec<_> = got.iter().map(|r| (r.x, r.y, r.width, r.height)).collect();
    assert_eq!(got, [(10, 5, 30, 20)]);
    d.gone(&[kb]);
}
