use super::place::{caret, lines, near, placed};
use kx_module_api::ports::{BASE_DPI, Rect, Screen};

const fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

/// A selection of three lines: its whole box, its first character's and its last one's.
const ALL: Rect = rect(100, 200, 400, 60);
const FIRST: Rect = rect(300, 200, 10, 20);
const LAST: Rect = rect(100, 240, 10, 20);

/// True when `line` spans from `from` to `to` across.
fn spans(line: Rect, from: i32, to: i32) -> bool {
    line.x <= from && line.x + line.w >= to
}

#[test]
fn a_selection_on_many_lines_gives_its_first_and_its_last_line_across_its_whole_box() {
    let (first, last) = lines(ALL, Some(FIRST), Some(LAST));
    assert_eq!(first, rect(100, 200, 400, 20), "the first character's line");
    assert_eq!(last, rect(100, 240, 400, 20), "the last character's line");
}

#[test]
fn an_arabic_selection_s_lines_hold_what_it_selects_as_a_left_to_right_one_s_do() {
    // A right-to-left line runs on to the left: the first line is selected up to its left edge, the last from its right.
    let (a, b) = (rect(300, 200, 10, 20), rect(450, 240, 10, 20));
    let (first, last) = lines(ALL, Some(a), Some(b));
    assert!(spans(first, ALL.x, a.x + a.w), "{first:?}");
    assert!(spans(last, b.x, ALL.x + ALL.w), "{last:?}");
    let (first, last) = lines(ALL, Some(FIRST), Some(LAST));
    assert!(spans(first, FIRST.x, ALL.x + ALL.w) && spans(last, ALL.x, LAST.x + LAST.w));
}

#[test]
fn a_selection_on_one_line_or_without_character_boxes_is_its_whole_box_twice() {
    let one = rect(100, 200, 300, 20);
    let (a, b) = (rect(100, 200, 10, 20), rect(390, 202, 10, 18));
    assert_eq!(lines(one, Some(a), Some(b)), (one, one));
    assert_eq!(lines(ALL, None, Some(LAST)), (ALL, ALL));
    assert_eq!(lines(ALL, Some(FIRST), None), (ALL, ALL));
}

#[test]
fn a_character_outside_the_whole_box_never_gives_a_negative_width() {
    let (first, last) = lines(
        ALL,
        Some(rect(600, 200, 10, 20)),
        Some(rect(40, 240, 10, 20)),
    );
    assert!(first.w >= 0 && last.w >= 0, "{first:?} {last:?}");
}

#[test]
fn only_a_box_with_a_height_places_anything() {
    assert_eq!(placed(Some(ALL), None, false), Some(ALL));
    assert_eq!(
        placed(Some(rect(80, 76, 31, 0)), None, false),
        None,
        "Qt's box of no height"
    );
    assert_eq!(placed(None, None, false), None);
}

#[test]
fn on_wayland_a_box_counts_only_when_the_app_knows_its_window_place() {
    let window = rect(12, 101, 8, 16);
    let moved = rect(412, 301, 8, 16);
    assert_eq!(
        placed(Some(moved), Some(window), true),
        Some(moved),
        "an X11 app"
    );
    assert_eq!(
        placed(Some(window), Some(window), true),
        None,
        "a Wayland app tells its window place twice"
    );
    assert_eq!(
        placed(Some(moved), None, true),
        None,
        "no window box to tell them apart"
    );
    assert_eq!(
        placed(Some(window), Some(window), false),
        Some(window),
        "X11 trusts the screen place"
    );
}

#[test]
fn a_caret_is_its_own_character_else_the_whole_one_before_on_either_side() {
    let own = rect(50, 10, 7, 16);
    let before = rect(43, 10, 7, 16);
    assert_eq!(caret(Some(own), Some(before)), Some(own));
    assert_eq!(
        caret(None, Some(before)),
        Some(before),
        "an Arabic caret stands at its left, a Latin one at its right"
    );
    assert_eq!(caret(None, None), None);
}

fn screen(x: i32, primary: bool) -> Screen {
    Screen {
        rect: rect(x, 0, 1000, 800),
        dpi: BASE_DPI,
        primary,
    }
}

#[test]
fn a_box_lies_on_the_screen_that_holds_its_middle_else_the_primary() {
    let both = [screen(0, true), screen(1000, false)];
    assert_eq!(near(&both, Some(rect(1200, 10, 50, 20))), Some(both[1]));
    assert_eq!(
        near(&both, Some(rect(990, 10, 40, 20))),
        Some(both[1]),
        "its middle is past the edge"
    );
    assert_eq!(
        near(&both, Some(rect(5000, 10, 50, 20))),
        Some(both[0]),
        "off every screen"
    );
    assert_eq!(
        near(&[screen(0, false)], Some(rect(-900, 0, 5, 5))),
        Some(screen(0, false))
    );
    assert_eq!(near(&[], Some(ALL)), None);
}

#[test]
fn a_selection_with_no_box_lies_on_the_primary_screen_whose_scale_the_strip_takes() {
    let both = [screen(0, false), screen(1000, true)];
    assert_eq!(near(&both, None), Some(both[1]));
    assert_eq!(near(&both[..1], None), Some(both[0]), "no primary named");
}
