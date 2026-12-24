//! Where the Settings window opens and how big: its saved place moved wholly inside a work area, else the middle of
//! the keyboard's screen's work area, the main one's without a keyboard. A window cannot be dragged back (ADR-0008), so
//! none opens partly off a screen or under the taskbar, and a small work area cuts it (P15), never under `least_px`.

use crate::{Rig, main_screen};
use kx_module_api::ports::{Point, Rect, Screen, physical};
use kx_ui::SettingsAt;

/// Windows' 100 %, 150 % and 200 % DPI.
const DPI_100: u32 = 96;
const DPI_150: u32 = 144;
const DPI_200: u32 = 192;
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

/// The main screen with work area `rect`, in physical pixels, at `dpi`.
fn area(rect: Rect, dpi: u32) -> Screen {
    Screen {
        rect,
        dpi,
        primary: true,
    }
}

/// A work area `w` by `h` physical pixels from the corner.
fn sized(w: i32, h: i32) -> Rect {
    Rect { x: 0, y: 0, w, h }
}

/// Where a window of `SIZE` opens beside keyboard `over`, and its size there.
fn frame(rig: &Rig, over: Option<Rect>) -> Option<SettingsAt> {
    rig.hub.settings_place(over, SIZE.0, SIZE.1)
}

/// Where a window of `SIZE` opens beside keyboard `over`.
fn place(rig: &Rig, over: Option<Rect>) -> Option<Point> {
    frame(rig, over).map(|f| at(f.x, f.y))
}

/// True when `f` lies wholly inside `screen`'s work area.
fn inside(f: SettingsAt, screen: &Screen) -> bool {
    let (w, h, r) = (
        physical(f.w, screen.dpi),
        physical(f.h, screen.dpi),
        screen.rect,
    );
    f.x >= r.x && f.y >= r.y && f.x + w <= r.x + r.w && f.y + h <= r.y + r.h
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
fn given_a_width_it_opens_so_wide_but_never_under_its_least_and_at_its_usual_height() {
    let rig = Rig::new();
    rig.screens.set_areas(vec![main_screen()]);
    for (asked, opens) in [(700.0, 700.0), (640.0, 640.0), (100.0, 640.0)] {
        rig.hub.settings_width(asked);
        let f = frame(&rig, None).expect("a screen");
        assert_eq!((f.w, f.h), (opens, SIZE.1), "asked for {asked}");
    }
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

#[test]
fn a_small_work_area_cuts_the_window_to_lie_wholly_inside() {
    // 1920 by 1080 at 200 % and 1366 by 768 at 150 % leave about 960 by 492 and 910 by 464 Qt units.
    let cases = [
        (area(sized(1920, 1040), DPI_100), (880.0, 560.0)),
        (area(sized(960, 492), DPI_100), (880.0, 476.0)),
        (area(sized(1920, 984), DPI_200), (880.0, 476.0)),
        (area(sized(1366, 696), DPI_150), (880.0, 448.0)),
    ];
    for (screen, size) in cases {
        let rig = Rig::new();
        rig.screens.set_areas(vec![screen]);
        let f = frame(&rig, None).unwrap();
        assert_eq!((f.w, f.h), size, "{screen:?}");
        assert!(inside(f, &screen), "{f:?} in {screen:?}");
    }
}

#[test]
fn a_work_area_under_the_least_size_gets_it_at_its_start() {
    let rig = Rig::new();
    let rect = Rect {
        x: 0,
        y: 48,
        w: 600,
        h: 380,
    };
    rig.screens.set_areas(vec![area(rect, DPI_100)]);
    let f = frame(&rig, None).unwrap();
    assert_eq!((f.x, f.y, f.w, f.h), (0, 48, 640.0, 400.0));
}

#[test]
fn a_saved_place_still_wins_moved_inside_the_cut_window() {
    let (rig, _face, _host) = Rig::with_face();
    let screen = area(sized(960, 492), DPI_100);
    rig.screens.set_areas(vec![screen]);
    rig.hub.settings_moved(at(100, 30));
    let f = frame(&rig, None).unwrap();
    assert_eq!((f.x, f.y, f.w, f.h), (960 - 880, 492 - 476, 880.0, 476.0));
    assert!(inside(f, &screen), "{f:?}");
}
