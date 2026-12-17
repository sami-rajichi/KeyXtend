//! The boxes' edges, and the push off the keyboard, on two screens with dead zones between them: the main one, and one
//! left of it and higher.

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
fn a_box_holds_its_near_edges_but_not_its_far_ones() {
    let left = Rect {
        x: -1920,
        y: -200,
        w: 1920,
        h: 1080,
    };
    let at = |x, y| contains(left, Point { x, y });
    assert!(
        at(-1920, -200) && at(-1, 879),
        "near edges and the last pixel"
    );
    assert!(!at(0, 0) && !at(-1, 880), "far edges");
    assert!(!at(-1921, 0) && !at(-100, -201), "before the near edges");
    let thin = Rect {
        x: 5,
        y: 5,
        w: 0,
        h: 4,
    };
    assert!(!contains(thin, Point { x: 5, y: 6 }), "empty");
}

#[test]
fn far_edges_stay_in_range() {
    let far = Rect {
        x: i32::MAX,
        y: i32::MAX,
        w: 10,
        h: 10,
    };
    assert_eq!(edges(far), [i32::MAX; 4], "saturated, never wrapped");
}

#[test]
fn a_miss_pushes_the_entry_point_edge_px_past_the_nearest_edge() {
    assert_eq!(push(900, 1002, KB), p(900, 1000 - EDGE), "top");
    assert_eq!(push(403, 1200, KB), p(400 - EDGE, 1200), "left");
    assert_eq!(push(1998, 1200, KB), p(1999 + EDGE, 1200), "right");
    assert_eq!(push(900, 1357, KB), p(900, 1359 + EDGE), "bottom");
    assert_eq!(
        push(9000, 1002, KB),
        p(1999 + EDGE, 1002),
        "an entry past the right"
    );
}

#[test]
fn a_push_off_every_work_area_takes_the_next_nearest_edge() {
    let low = Rect {
        y: 1100,
        h: 300,
        ..KB
    };
    assert_eq!(
        push(900, 1398, low),
        p(900, 1100 - EDGE),
        "not onto the taskbar"
    );
}

#[test]
fn a_push_into_a_dead_zone_between_screens_takes_the_next_nearest_edge() {
    let kb = Rect {
        x: 0,
        y: 1000,
        w: 1600,
        h: 400,
    };
    assert_eq!(
        push(5, 1300, kb),
        p(5, 1000 - EDGE),
        "(-8, 1300) is on no screen"
    );
}

#[test]
fn a_miss_with_no_screen_past_any_edge_finds_none() {
    assert_eq!(
        push(5, 1000, MAIN),
        None,
        "dead zones, the taskbar and past the right"
    );
    assert_eq!(
        pushed_out(Point { x: 900, y: 1002 }, KB, &[], 8),
        None,
        "no screen"
    );
}

#[test]
fn an_edge_of_0_still_leaves_the_keyboard() {
    let got = pushed_out(Point { x: 900, y: 1002 }, KB, &screens(), 0);
    assert_eq!(got, p(900, 999));
}

#[test]
fn boxes_at_the_ends_of_the_range_never_panic() {
    let far = Rect {
        x: i32::MAX - 4,
        y: i32::MAX - 4,
        w: 100,
        h: 100,
    };
    let near = Rect {
        x: i32::MIN,
        y: i32::MIN,
        w: 3,
        h: 3,
    };
    let rim = Rect {
        x: i32::MAX,
        y: i32::MAX,
        w: 5,
        h: 5,
    };
    let at = |x, y| Point { x, y };
    let screens = [far, near, rim].map(|rect| Screen {
        rect,
        ..screens()[0]
    });
    let (top, bottom) = (at(i32::MAX, i32::MAX), at(i32::MIN, i32::MIN));
    for (entry, kb) in [(top, far), (bottom, near), (top, rim)] {
        for edge in [0, EDGE.unsigned_abs(), u32::MAX] {
            let got = pushed_out(entry, kb, &screens, edge);
            assert!(got.is_none_or(|p| !contains(kb, p)), "{edge}");
        }
    }
    let got = pushed_out(at(i32::MAX - 2, 0), near, &screens, EDGE.unsigned_abs());
    assert!(got.is_none_or(|p| screens.iter().any(|s| contains(s.rect, p))));
}
