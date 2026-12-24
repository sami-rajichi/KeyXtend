//! Tests of the whole way from a played scene to its cut pictures, on the made-up stage and screen: every scene of the
//! shipped table in every language, and what a picture is refused for.

use super::*;
use crate::shots::paint::PIXEL;
use crate::shots::play::tests::scene;
use crate::shots::pointer::Sprite;
use crate::shots::table::tests::shipped;

mod hands;
mod once;
mod rules;
mod screen;

use screen::FRAME;
pub use screen::{Set, Shows};

/// Black pointers of 4 by 4 pixels with their tip at their corner.
pub fn pointers() -> Sprites {
    let one = Sprite::between(&[0; 64], &[0; 64], (4, 4), Point::default());
    Sprites {
        arrow: one.clone(),
        beam: one,
    }
}

/// The mark `name` of `m`.
fn mark(m: &Made, name: &str) -> Rect {
    m.marks.iter().find(|(n, _)| n == name).expect(name).1
}

/// The shipped scene `name` in `lang` on a screen that shows all in time.
fn set(name: &str, lang: &str) -> Set {
    Set::of(scene(name), lang, &Shows::default()).expect("a film that counts")
}

#[test]
fn the_ring_closes_around_the_pointer_in_the_middle_with_the_badge_clear_of_the_edge() {
    let set = set("ring", "en");
    let m = set.make("mouse-ring").expect("a picture");
    assert_eq!((m.picture.w, m.picture.h), (552, 294));
    let tip = (276, 143);
    assert_eq!(mark(&m, "ring"), area::rect(tip.0 - 142, 1, 285, 285));
    let badge = mark(&m, "badge");
    assert_eq!(badge, area::rect(tip.0 + 60, tip.1 + 68, 101, 71));
    assert_eq!(badge.y + badge.h, 294 - 12, "7 page units and a pixel");
    assert_eq!(
        mark(&m, "file"),
        area::rect(tip.0 - 72, tip.1 - 79, 128, 158)
    );
    let pressed = set.take.clocks.pressed_us.expect("a press");
    assert_eq!(
        m.pick.wanted_us - pressed,
        622_500,
        "35 % of 1.35 s after 0.15"
    );
    assert!((0..FRAME).contains(&(m.pick.wanted_us - m.pick.shown_us)));
}

#[test]
fn an_open_menu_lies_whole_in_the_picture_on_its_own_side_with_its_words_free() {
    for (lang, tip) in [("en", 77), ("fr", 77), ("ar", 240)] {
        let set = set("menu", lang);
        let m = set.make("mouse-menu-open").expect("a picture");
        assert_eq!((m.picture.w, m.picture.h), (352, 286), "{lang}");
        let menu = mark(&m, "menu");
        let corner = if lang == "ar" {
            menu.x + menu.w
        } else {
            menu.x
        };
        assert_eq!((corner, menu.y, menu.h), (tip, 77, 3 * 59), "{lang}");
        let open = mark(&m, "open");
        assert_eq!(
            open,
            area::rect(menu.x, 77, menu.w, 59),
            "{lang}: its first row"
        );
        let all = area::rect(14, 14, 352 - 28, 286 - 28);
        assert!(
            area::holds(all, mark(&m, "file")),
            "{lang}: 7 page units are left"
        );
        let burst = mark(&m, "burst");
        assert!((70..110).contains(&burst.w), "{lang}: {burst:?}");
        assert!(set.stage.dry.desk().words().iter().all(|w| w.h > 0));
    }
}

#[test]
fn a_line_of_settings_is_marked_as_far_as_the_picture_shows_it() {
    // In Arabic the picture ends 7 units right of the list, so its icons, which stay at the left, lie outside.
    for (lang, wide) in [("en", 264), ("ar", 255)] {
        let set = set("settings", lang);
        for shot in [
            "mouse-settings-mouse",
            "mouse-settings-system",
            "mouse-settings-sounds",
        ] {
            let m = set.make(shot).expect("a picture");
            let line = mark(&m, "line");
            assert_eq!((m.picture.w, m.picture.h), (264, 117), "{lang} {shot}");
            assert_eq!(line.x, 0, "{lang} {shot}: from the edge");
            assert!((line.w - wide).abs() <= 1, "{lang} {shot}: {line:?}");
            let under = 117 - line.y - line.h;
            assert!((9..=11).contains(&under), "{lang} {shot}: {line:?}");
        }
    }
}

#[test]
fn the_pointer_lies_in_the_picture_where_it_was() {
    let m = set("ring", "en").make("mouse-ring").expect("a picture");
    let at = |x: usize, y: usize| m.picture.bgra[(y * 552 + x) * PIXEL];
    assert_eq!((at(276, 143), at(279, 146)), (0, 0), "the tip and its body");
    assert_ne!(at(281, 143), 0);
}

/// Why `set` gives no picture of the shot `name` marked as `marks` too, and whether another try may help.
fn refused(set: &Set, name: &str, marks: &[(&str, Spot)]) -> (String, bool) {
    let mut shot = set.shot(name).clone();
    let more = marks.iter().map(|(n, s)| ((*n).into(), s.clone()));
    shot.marks.extend(more);
    let miss = set.with(|p| p.make(&shot)).expect_err(name);
    (miss.why, miss.again)
}

#[test]
fn a_mark_that_is_not_there_or_not_whole_in_the_picture_is_refused_by_name() {
    let set = set("ring", "en");
    let (why, again) = refused(&set, "mouse-ring", &[("menu", Spot::Menu)]);
    assert!(
        again && why.contains("mouse-ring: the mark menu is not there"),
        "{why}"
    );
    let folder = Spot::Thing("folder".into());
    let (why, again) = refused(&set, "mouse-ring", &[("folder", folder)]);
    assert!(
        !again && why.contains("the mark folder does not lie whole"),
        "{why}"
    );
}

#[test]
fn a_mark_that_came_but_is_not_on_the_screen_yet_asks_for_another_try() {
    for (scene, shot, name, spot) in [
        ("ring", "mouse-ring", "ring", Spot::Ring),
        ("ring", "mouse-ring", "badge", Spot::Badge),
        ("menu", "mouse-menu-open", "burst", Spot::Burst),
        ("carry", "mouse-carry", "file", Spot::Thing("file".into())),
        ("text", "mouse-text", "from", Spot::Chosen),
    ] {
        let never = Shows {
            never: Some(spot),
            ..Shows::default()
        };
        let set = Set::of(super::tests::scene(scene), "en", &never).expect("a film that counts");
        let (why, again) = refused(&set, shot, &[]);
        let want = format!("{shot}: the mark {name} is not on the screen yet");
        assert!(again && why.contains(&want), "{why}");
    }
}

#[test]
fn what_lay_there_before_the_film_began_needs_no_change() {
    let never = Shows {
        never: Some(Spot::Thing("file".into())),
        ..Shows::default()
    };
    let set = Set::shown("en", &never).expect("a film that counts");
    assert!(set.make("mouse-menu-open").is_ok());
}

#[test]
fn a_part_of_settings_is_on_the_screen_once_its_window_is() {
    let never = Shows {
        never: Some(Spot::Part("settings.rail.mouse".into())),
        ..Shows::default()
    };
    let set = Set::of(scene("settings"), "en", &never).expect("a film that counts");
    assert!(
        set.make("mouse-settings-mouse").is_ok(),
        "the page before may show the same there"
    );
}

#[test]
fn the_menus_time_is_when_it_was_on_the_screen() {
    let late = |late_ms: i64| Shows {
        late_us: late_ms * 1000,
        ..Shows::default()
    };
    let set = Set::shown("en", &late(50)).expect("a film that counts");
    let clocks = &set.take.clocks;
    let after = clocks.fired_us.expect("a menu") - clocks.clicked_us.expect("a click");
    assert!((50_000..50_000 + FRAME).contains(&after), "{after}");
    let made = set.make("mouse-menu-open").expect("a picture");
    assert_eq!(
        Some(made.pick.wanted_us),
        clocks.fired_us.map(|t| t + 139_986)
    );
}

#[test]
fn a_menu_that_comes_when_the_burst_is_over_or_never_asks_for_another_try() {
    let late = Shows {
        late_us: 290_000,
        ..Shows::default()
    };
    let set = Set::shown("en", &late).expect("a film that counts");
    let (why, again) = refused(&set, "mouse-menu-open", &[]);
    assert!(again && why.contains("burst"), "{why}");
    let never = Shows {
        never: Some(Spot::Menu),
        ..Shows::default()
    };
    let miss = Set::shown("en", &never).err().expect("no menu");
    assert!(
        miss.again && miss.why.contains("the menu opened but never came"),
        "{miss:?}"
    );
}

#[test]
fn every_scene_of_the_table_gives_all_its_pictures_in_each_language_on_the_real_board() {
    let table = shipped();
    for scene in &table.scene {
        for lang in &table.lang {
            let what = format!("{} {}", scene.name, lang.name);
            let set = Set::of(scene.clone(), &lang.name, &Shows::default());
            let set = set.unwrap_or_else(|miss| panic!("{what}: {miss:?}"));
            for shot in &scene.shot {
                let made = set
                    .make(&shot.name)
                    .unwrap_or_else(|miss| panic!("{what}: {miss:?}"));
                assert_eq!(made.marks.len(), shot.marks.len(), "{what}");
                let all = area::rect(0, 0, made.picture.w, made.picture.h);
                assert!(
                    made.marks.iter().all(|(_, r)| area::holds(all, *r)),
                    "{what}"
                );
            }
        }
    }
}

#[test]
fn the_kept_film_starts_before_the_press_and_has_a_time_for_each_picture() {
    let set = set("menu", "en");
    let (count, first) = set.with(|p| {
        let (times, pictures) = p.kept();
        assert_eq!(times.len(), pictures.count());
        (times.len(), times[0])
    });
    let from = set.take.from_us.expect("a start");
    assert!(first <= from && from - first < FRAME);
    assert!(count > 100, "every picture since then: {count}");
}
