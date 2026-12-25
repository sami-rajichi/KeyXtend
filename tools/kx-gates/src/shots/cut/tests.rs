//! Tests of where a picture lies around its thing, and of the cutting itself.

use kx_theme::Rgba;

use super::*;
use crate::shots::table::{Page, Spot, tests::shipped};

/// The crop of shot `name` in the shipped table.
fn crop(name: &str) -> Crop {
    let s = shipped();
    let shot = s
        .scene
        .iter()
        .flat_map(|c| &c.shot)
        .find(|s| s.name == name);
    shot.expect("the shot").crop.clone()
}

/// `page` pixels to a page unit and `app` to one of the app's.
fn grid(page: f64, app: f64) -> Grid {
    Grid {
        page,
        app,
        out: 12.0,
    }
}

/// The cut of `from` as a picture `to` wide and high, whole.
fn plain(from: Rect, to: (i32, i32)) -> Cut {
    Cut {
        from,
        to,
        gap: None,
    }
}

/// The ground between two parts, and how far they go over into it.
const ON: (Rgba, f64) = (Rgba::WHITE, 14.0);

/// The pointer's tip on the screen.
const TIP: Rect = Rect {
    x: 1000,
    y: 500,
    w: 0,
    h: 0,
};

#[test]
fn a_page_lies_around_the_pointer_two_and_a_half_times_as_large_as_the_app() {
    let ring = Cut::new(
        &crop("mouse-ring"),
        TIP,
        grid(1.5, 3.75),
        Reads::day("en", false),
    );
    assert_eq!(ring.to, (552, 294));
    assert_eq!(ring.from, area::rect(1000 - 276, 500 - 143, 552, 294));
    let tip = area::point(TIP, [0.0; 2]);
    let ring_box = ring.mark(area::around(tip, 285)).expect("in it");
    assert_eq!((ring_box.w, ring_box.h), (285, 285), "the whole ring");
}

/// A crop of 100 by 40 units around `at`, with `more` in its entry.
fn page(at: &str, more: &str) -> Crop {
    let crop = format!("at = {at}, point = [0.0, 0.5], put = [10, 20], size = [100, 40]{more}");
    let t: toml::Table = format!("crop = {{ {crop} }}").parse().expect("TOML");
    t["crop"].clone().try_into().expect("a crop")
}

#[test]
fn arabic_mirrors_the_box_around_what_lies_on_the_desk_unless_it_has_its_own_place() {
    let left = |crop: &Crop, rtl| {
        Cut::new(crop, TIP, grid(2.0, 2.0), Reads::day("", rtl))
            .from
            .x
    };
    let pointer = page("\"pointer\"", "");
    assert_eq!((left(&pointer, false), left(&pointer, true)), (980, 820));
    let key = page("{ id = \"ctrl\" }", "");
    assert_eq!(left(&key, true), 980, "the keyboard is not mirrored");
    let own = page(
        "\"pointer\"",
        ", rtl = { point = [0.0, 0.5], put = [40, 20] }",
    );
    assert_eq!((left(&own, false), left(&own, true)), (980, 920));
}

#[test]
fn a_language_whose_words_end_elsewhere_has_its_own_place() {
    let at = |left| format!("{{ point = [0.0, 0.5], put = [{left}, 20] }}");
    let own = format!("{{ fr = {}, \"fr evening\" = {} }}", at(30), at(40));
    let crop = page("\"pointer\"", &format!(", own = {own}"));
    let left = |reads| Cut::new(&crop, TIP, grid(2.0, 2.0), reads).from.x;
    let of = |lang, rtl| left(Reads::day(lang, rtl));
    assert_eq!(
        [of("en", false), of("fr", false), of("ar", true)],
        [980, 940, 820]
    );
    let look = "evening";
    let evening = Reads {
        look,
        ..Reads::day("fr", false)
    };
    assert_eq!(left(evening), 920, "its own in that look");
}

#[test]
fn a_text_counts_its_points_from_its_own_start() {
    let line = area::rect(500, 100, 300, 30);
    let cut = |rtl| {
        Cut::new(
            &page("\"line\"", ""),
            line,
            grid(2.0, 2.0),
            Reads::day("", rtl),
        )
        .from
    };
    assert_eq!(cut(false), area::rect(500 - 20, 115 - 40, 200, 80));
    assert_eq!(cut(true), area::rect(800 - 180, 115 - 40, 200, 80));
}

#[test]
fn the_keyboard_comes_out_736_pixels_wide_with_a_rim_of_ground() {
    let kb = area::rect(289, 588, 1342, 392);
    let cut = Cut::new(
        &crop("mouse-keyboard"),
        kb,
        grid(2.0, 2.0),
        Reads::day("en", false),
    );
    assert_eq!(cut.from, area::rect(289 - 13, 588 - 13, 1368, 418));
    assert_eq!(cut.to, (736, 225));
    let all = cut.mark(kb).expect("the keyboard");
    assert_eq!((all.x, all.y, all.w), (7, 7, 722));
}

#[test]
fn what_reaches_past_the_picture_is_marked_as_far_as_it_lies_in_it() {
    let cut = plain(area::rect(100, 100, 50, 50), (100, 100));
    let part = |x, w| cut.part(area::rect(x, 110, w, 20));
    assert_eq!(part(90, 200), Some(area::rect(0, 20, 100, 40)));
    assert_eq!(part(110, 20), Some(area::rect(20, 20, 40, 40)));
    assert_eq!(part(160, 20), None);
    assert_eq!(
        cut.clear(7.0),
        area::rect(104, 104, 42, 42),
        "3.5 of its own"
    );
}

#[test]
fn a_mark_that_does_not_lie_whole_in_the_picture_is_none() {
    let cut = plain(area::rect(100, 100, 50, 50), (50, 50));
    let mark = |x, y| cut.mark(area::rect(x, y, 20, 30));
    assert_eq!(
        mark(130, 120),
        Some(area::rect(30, 20, 20, 30)),
        "up to its edge"
    );
    for (x, y) in [(131, 120), (130, 121), (99, 120), (0, 0)] {
        assert_eq!(mark(x, y), None, "{x} {y}");
    }
}

#[test]
fn a_cut_of_the_same_size_keeps_each_pixel() {
    let mut c = Canvas::new(4, 3, Rgba::WHITE);
    c.lay(2, 1, Rgba::BLACK, 1.0);
    let area = area::rect(10, 20, 4, 3);
    let cut = plain(area::rect(11, 21, 2, 2), (2, 2));
    let got = cut.take(&c, area, ON).expect("a cut");
    assert_eq!(
        got.bgra
            .as_chunks::<PIXEL>()
            .0
            .iter()
            .map(|p| p[0])
            .collect::<Vec<_>>(),
        [255, 0, 255, 255]
    );
    let out = plain(area::rect(9, 21, 2, 2), (2, 2));
    assert!(
        out.take(&c, area, ON)
            .expect_err("past it")
            .contains("past the copied box")
    );
}

#[test]
fn a_smaller_picture_is_the_mean_of_what_it_covers() {
    let mut c = Canvas::new(3, 3, Rgba::BLACK);
    c.lay(0, 0, Rgba::WHITE, 1.0);
    let got = shrunk(&c, (2, 2));
    let first = got.bgra[0];
    assert_eq!(first, 113, "1 of 2.25 pixels is white");
    assert!(got.bgra[PIXEL..].iter().step_by(PIXEL).all(|v| *v == 0));
    let flat = shrunk(&Canvas::new(1368, 40, Rgba::WHITE), (736, 21));
    assert!(
        flat.bgra.iter().all(|v| *v == 255),
        "one colour stays that colour"
    );
}

/// A picture of 100 page units with two parts of a panel 200 units wide, whose corner is `TIP`.
fn halves() -> Cut {
    let page = Page {
        at: Spot::Window("window.clip".into()),
        point: [0.0; 2],
        put: [0.0, 5.0],
        size: [100, 40],
        split: Some(Split {
            left: 60.0,
            of: 200.0,
            down: false,
            fade: None,
        }),
        rtl: None,
        own: std::collections::BTreeMap::new(),
    };
    Cut::new(
        &Crop::Page(page),
        TIP,
        grid(2.0, 1.6),
        Reads::day("ar", true),
    )
}

#[test]
fn a_picture_of_two_parts_runs_over_the_panel_and_leaves_out_what_does_not_fit() {
    let cut = halves();
    assert_eq!(
        (cut.from, cut.to),
        (area::rect(1000, 492, 320, 80), (200, 80))
    );
    let gap = cut.gap.expect("two parts");
    assert_eq!((gap.at, gap.skip, gap.ground), (96, 139, 19));
    let mark = |x, w| cut.mark(area::rect(1000 + x, 500, w, 10));
    assert_eq!(mark(10, 20), Some(area::rect(10, 8, 20, 10)));
    assert_eq!(mark(240, 80), Some(area::rect(120, 8, 80, 10)));
    assert_eq!(mark(90, 150), Some(area::rect(90, 8, 30, 10)), "over both");
    assert_eq!(mark(90, 30), None, "its end is left out");
    let part = cut.part(area::rect(1090, 500, 30, 10));
    assert_eq!(part, Some(area::rect(90, 8, 6, 10)));
    assert_eq!(cut.clear(14.0), area::rect(1014, 506, 292, 52));
}

#[test]
fn a_crop_knows_what_it_goes_by() {
    assert_eq!(crop("mouse-menu-open").spot(), &Spot::Pointer);
    assert_eq!(crop("mouse-keyboard").spot(), &Spot::Keyboard);
}
