//! The point before the keyboard, on two screens with dead zones between them: the main one, and one left of it and
//! higher.

use super::*;

/// The main screen's work area at 125 %, in physical pixels: 2560 × 1440 with a 40-pixel taskbar at the bottom.
const MAIN: Rect = Rect {
    x: 0,
    y: 0,
    w: 2560,
    h: 1400,
};
/// The left screen's work area at 100 %, 360 pixels higher: y runs from -360 to 719.
const LEFT: Rect = Rect {
    x: -1920,
    y: -360,
    w: 1920,
    h: 1080,
};
/// The keyboard near the bottom of the main screen: x 400 to 1999, y 1000 to 1359.
const KB: Rect = Rect {
    x: 400,
    y: 1000,
    w: 1600,
    h: 360,
};
/// The `[scroll]` default `edge_px`.
const EDGE: i32 = 8;

/// Both screens.
fn screens() -> [Screen; 2] {
    let main = Screen {
        rect: MAIN,
        dpi: 120,
        primary: true,
    };
    let left = Screen {
        rect: LEFT,
        dpi: 96,
        primary: false,
    };
    [main, left]
}

/// The push on both screens with the default edge.
fn push(x: i32, y: i32, kb: Rect) -> Option<Point> {
    pushed_out(Point { x, y }, kb, &screens(), EDGE.unsigned_abs())
}

/// A point found.
#[allow(
    clippy::unnecessary_wraps,
    reason = "It stands for what the calls return."
)]
const fn p(x: i32, y: i32) -> Option<Point> {
    Some(Point { x, y })
}

#[test]
fn history_words_above_i16_max_are_negative() {
    assert_eq!(from_history(65535, 65176), Point { x: -1, y: -360 });
    assert_eq!(
        from_history(-1, -360),
        Point { x: -1, y: -360 },
        "already signed"
    );
    assert_eq!(from_history(2559, 1439), Point { x: 2559, y: 1439 });
    assert_eq!(to_history(Point { x: -1920, y: -360 }), (63616, 65176));
    assert_eq!(to_history(Point { x: 2559, y: 0 }), (2559, 0));
}

#[test]
fn the_newest_history_point_outside_the_keyboard_wins() {
    let left_screen = (63716, 65216);
    let history = [(800, 1100), (800, 1001), left_screen, (500, 500)];
    let got = last_outside(history, KB, &screens());
    assert_eq!(got, Some(Point { x: -1820, y: -320 }));
}

#[test]
fn a_history_inside_the_keyboard_or_off_every_work_area_misses() {
    let all = screens();
    assert_eq!(last_outside([], KB, &all), None);
    assert_eq!(last_outside([(800, 1100), (400, 1000)], KB, &all), None);
    let off = [(3000, 100), (-100, 1000), (100, -100), (900, 1420)];
    assert_eq!(
        last_outside(off, KB, &all),
        None,
        "past, dead zones, taskbar"
    );
    let after = [(900, 1420), (900, 500)];
    assert_eq!(
        last_outside(after, KB, &all),
        p(900, 500),
        "older than the taskbar"
    );
}

#[test]
fn the_target_takes_the_history_before_the_push() {
    let (entry, all) = (Point { x: 900, y: 1002 }, screens());
    let edge = EDGE.unsigned_abs();
    assert_eq!(target(&[(500, 500)], entry, KB, &all, edge), p(500, 500));
    assert_eq!(target(&[], entry, KB, &all, edge), p(900, 1000 - EDGE));
    let inside = [(800, 1100)];
    assert_eq!(target(&inside, entry, KB, &all, edge), p(900, 1000 - EDGE));
}

#[test]
fn the_guard_keeps_the_newest_history_point_outside_else_the_push() {
    let all = screens();
    let entry = Point { x: 800, y: 1010 };
    let kept = Kept::new(&[(800, 1010), (800, 990), (900, 500)], entry, KB, &all);
    assert_eq!(kept.outside, p(800, 990));
    assert_eq!(kept.target(&all, EDGE.unsigned_abs()), p(800, 990));
    let missed = Kept::new(&[(800, 1010)], entry, KB, &all);
    assert_eq!(missed.outside, None);
    assert_eq!(
        missed.target(&all, EDGE.unsigned_abs()),
        push(800, 1010, KB)
    );
    let whole = target(&[(800, 1010)], entry, KB, &all, EDGE.unsigned_abs());
    assert_eq!(
        missed.target(&all, EDGE.unsigned_abs()),
        whole,
        "as target does"
    );
}

#[test]
fn a_kept_point_on_a_screen_gone_since_falls_back_to_the_push() {
    let [main, _] = screens();
    let entry = Point { x: 800, y: 1010 };
    let kept = Kept::new(&[(800, 1010), (63716, 65216)], entry, KB, &screens());
    assert_eq!(kept.outside, p(-1820, -320), "on the left screen");
    let push = pushed_out(entry, KB, &[main], EDGE.unsigned_abs());
    assert_eq!(kept.target(&[main], EDGE.unsigned_abs()), push);
}

/// A point on our banner, just above the keyboard.
fn on_banner(p: Point) -> bool {
    p == Point { x: 700, y: 990 }
}

#[test]
fn an_entry_passes_over_our_windows_to_the_app_before_them() {
    let (all, entry) = (screens(), Point { x: 800, y: 1010 });
    let last = Kept::new(&[(800, 1010), (900, 500)], entry, KB, &all);
    let history = [(800, 1010), (700, 990), (600, 400)];
    let via = Kept::past(&history, entry, KB, &all, on_banner);
    assert_eq!(via.outside, p(600, 400), "the app before the banner");
    assert_eq!(via.after(Some(last)), via);
}

#[test]
fn an_entry_from_our_windows_alone_keeps_the_last_and_one_with_nothing_outside_pushes_out() {
    let (all, entry) = (screens(), Point { x: 800, y: 1010 });
    let last = Kept::new(&[(800, 1010), (900, 500)], entry, KB, &all);
    let banner = Kept::past(&[(800, 1010), (700, 990)], entry, KB, &all, on_banner);
    assert_eq!(banner.after(Some(last)), last, "back from our banner");
    assert_eq!(banner.after(None).outside, None, "a first entry pushes out");
    let missed = Kept::past(&[(800, 1010)], entry, KB, &all, |_| true);
    assert_eq!(missed.after(Some(last)), missed, "nothing outside");
}

#[test]
fn a_kept_entry_hides_every_point_in_debug() {
    let kept = Kept::new(&[(812, 913)], Point { x: 814, y: 1015 }, KB, &screens());
    let shown = format!("{kept:?}");
    for number in ["812", "913", "814", "1015", "1600"] {
        assert!(!shown.contains(number), "{shown}");
    }
    assert!(shown.contains("Kept"), "{shown}");
}
