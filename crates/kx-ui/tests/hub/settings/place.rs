//! Where the Settings window opens: its saved place, moved so the whole window lies in a screen's work area, else the
//! middle of the work area of the keyboard's screen, the main one without a keyboard. A window cannot be dragged
//! back (ADR-0008), so none opens partly off a screen or under the taskbar.

use crate::{Rig, main_screen};
use kx_module_api::ports::{Point, Rect, Screen};

/// Windows' 150 % DPI.
const DPI_150: u32 = 144;
/// The window's size in Qt units, as `shape.toml [settings] size_px` gives it.
const SIZE: (f64, f64) = (880.0, 560.0);

fn at(x: i32, y: i32) -> Point {
    Point { x, y }
}

/// A second screen right of the main one, at 150 %, with its taskbar at the bottom.
fn right() -> Screen {
    Screen {
        rect: Rect {
            x: 1920,
            y: 0,
            w: 2560,
            h: 1380,
        },
        dpi: DPI_150,
        primary: false,
    }
}

/// Where a window of `SIZE` opens beside keyboard `over`.
fn place(rig: &Rig, over: Option<Rect>) -> Option<Point> {
    rig.hub.settings_place(over, SIZE.0, SIZE.1)
}

#[test]
fn with_no_saved_place_it_opens_in_the_middle_of_the_keyboards_work_area() {
    let rig = Rig::new();
    rig.screens.set_areas(vec![main_screen(), right()]);
    assert_eq!(place(&rig, None), Some(at(520, 240)), "the main screen's");
    let kb = Rect {
        x: 2200,
        y: 900,
        w: 1500,
        h: 400,
    };
    // 880 by 560 Qt units are 1320 by 840 pixels at 150 %.
    let mid = at(1920 + (2560 - 1320) / 2, (1380 - 840) / 2);
    assert_eq!(place(&rig, Some(kb)), Some(mid), "the keyboard's screen's");
}

#[test]
fn a_saved_place_holds_when_the_whole_window_fits_there() {
    let (rig, _face, _host) = Rig::with_face();
    rig.screens.set_areas(vec![main_screen()]);
    rig.hub.settings_moved(at(100, 50));
    assert_eq!(place(&rig, None), Some(at(100, 50)));
}

#[test]
fn a_saved_place_partly_off_its_screen_or_under_the_taskbar_moves_wholly_inside() {
    let (rig, _face, _host) = Rig::with_face();
    rig.screens.set_areas(vec![main_screen()]);
    rig.hub.settings_moved(at(1500, 900));
    assert_eq!(place(&rig, None), Some(at(1920 - 880, 1040 - 560)));
    rig.hub.settings_moved(at(-300, -20));
    assert_eq!(place(&rig, None), Some(at(0, 0)));
}

#[test]
fn a_saved_place_off_every_screen_goes_to_the_nearest_work_area() {
    let (rig, _face, _host) = Rig::with_face();
    rig.screens.set_areas(vec![main_screen(), right()]);
    rig.hub.settings_moved(at(5000, 200));
    assert_eq!(place(&rig, None), Some(at(1920 + 2560 - 1320, 200)));
}

#[test]
fn with_no_screen_it_has_no_place() {
    let rig = Rig::new();
    rig.screens.set_areas(Vec::new());
    assert_eq!(place(&rig, None), None);
}
