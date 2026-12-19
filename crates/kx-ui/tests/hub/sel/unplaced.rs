//! A strip whose app hides where its text is (ADR-0099): it sits by the first box QML lists, the keyboard's or the
//! bubble's, at the scale of the screen that holds that box, and with no box listed, or an empty first, it sits nowhere.

use super::{AREA, heard, screen, strip};
use crate::Rig;
use kx_module_api::ports::{BASE_DPI, Legend, Point, Rect, Screen, StripSpot, physical};
use kx_theme::Themes;

/// The strip's measured size in these tests, in physical pixels, and the keyboard's size.
const W: i32 = 120;
const H: i32 = 40;
const S: f64 = 1.0;

/// The theme's gap between a box and the strip at `dpi` for a keyboard at size `S`, in physical pixels.
fn gap(dpi: u32) -> i32 {
    let px = Themes::shipped().unwrap().shape.chips.gap_px;
    physical(f64::from(px) * S, dpi)
}

/// A strip with no line box, by the keyboard, as the module sends it.
fn by_board() -> StripSpot {
    StripSpot {
        first: Rect::default(),
        last: Rect::default(),
        screen: Screen::default(),
        board: true,
    }
}

/// The keyboard's box at the bottom of `AREA`.
fn keyboard() -> Rect {
    Rect {
        x: 400,
        y: AREA.h - 300,
        w: 1000,
        h: 300,
    }
}

#[test]
fn an_unplaced_strip_sits_above_the_keyboard_centred_on_it() {
    let rig = Rig::new();
    rig.screens.set_areas(vec![screen(BASE_DPI)]);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&strip(1, by_board(), None, Legend::Both))
        .unwrap();
    let kb = keyboard();
    let want = Point {
        x: kb.x + kb.w / 2 - W / 2,
        y: kb.y - gap(BASE_DPI) - H,
    };
    assert_eq!(rig.hub.sel_at(1, W, H, S, &[kb]), Some(want));
}

#[test]
fn an_unplaced_strip_stays_above_a_keyboard_moved_up_and_goes_below_one_at_the_top() {
    let rig = Rig::new();
    rig.screens.set_areas(vec![screen(BASE_DPI)]);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&strip(1, by_board(), None, Legend::Both))
        .unwrap();
    let least = H + gap(BASE_DPI);
    for y in [AREA.h / 2, AREA.y + least] {
        let kb = Rect { y, ..keyboard() };
        let at = rig.hub.sel_at(1, W, H, S, &[kb]).unwrap();
        assert_eq!(at.y, y - least, "room above and below");
    }
    let top = Rect {
        y: AREA.y + least - 1,
        ..keyboard()
    };
    let at = rig.hub.sel_at(1, W, H, S, &[top]).unwrap();
    assert_eq!(at.y, top.y + top.h + gap(BASE_DPI), "no room above");
}

#[test]
fn an_unplaced_strip_takes_the_scale_of_the_keyboards_screen() {
    let rig = Rig::new();
    let side = Screen {
        rect: Rect { x: AREA.w, ..AREA },
        dpi: BASE_DPI * 2,
        primary: false,
    };
    rig.screens.set_areas(vec![screen(BASE_DPI), side]);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&strip(1, by_board(), None, Legend::Both))
        .unwrap();
    let kb = Rect {
        x: AREA.w + 400,
        ..keyboard()
    };
    let at = rig.hub.sel_at(1, W, H, S, &[kb]).unwrap();
    assert_eq!(at.y, kb.y - gap(BASE_DPI * 2) - H);
    assert!(at.x >= AREA.w, "on the keyboard's screen");
}

#[test]
fn an_unplaced_strip_with_no_box_listed_sits_nowhere() {
    let rig = Rig::new();
    rig.screens.set_areas(vec![screen(BASE_DPI)]);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&strip(1, by_board(), None, Legend::Both))
        .unwrap();
    assert_eq!(rig.hub.sel_at(1, W, H, S, &[]), None);
}

#[test]
fn an_unplaced_strip_climbs_over_a_notice_that_covers_its_place_above_the_keyboard() {
    let rig = Rig::new();
    rig.screens.set_areas(vec![screen(BASE_DPI)]);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&strip(1, by_board(), None, Legend::Both))
        .unwrap();
    let kb = keyboard();
    let notice = Rect {
        x: kb.x + 100,
        y: kb.y - 60,
        w: 600,
        h: 50,
    };
    let aside = Rect {
        x: 0,
        y: 0,
        w: 50,
        h: 50,
    };
    let want = Point {
        x: kb.x + kb.w / 2 - W / 2,
        y: notice.y - gap(BASE_DPI) - H,
    };
    assert_eq!(rig.hub.sel_at(1, W, H, S, &[kb, aside, notice]), Some(want));
}

#[test]
fn an_unplaced_strip_sits_nowhere_while_neither_the_keyboard_nor_its_bubble_shows() {
    let rig = Rig::new();
    rig.screens.set_areas(vec![screen(BASE_DPI)]);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&strip(1, by_board(), None, Legend::Both))
        .unwrap();
    let notice = Rect {
        x: 400,
        y: 100,
        w: 600,
        h: 50,
    };
    let none = Rect::default();
    assert_eq!(
        rig.hub.sel_at(1, W, H, S, &[none, notice]),
        None,
        "never by the notice"
    );
}
