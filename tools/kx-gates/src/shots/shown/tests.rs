//! Tests of the measured views.

use super::*;
use crate::ftl;
use crate::shots::table::{Side, tests::shipped};

/// A row of two chips.
fn row() -> View {
    let part = |n: usize| (format!("{CHIP}{n}"), [40.0 * area_of(n), 1.0, 36.0, 20.0]);
    let says = |n: usize| (format!("{CHIP}{n}"), format!("word {n}"));
    View {
        on: Host::Keyboard,
        size: None,
        room: None,
        at: None,
        still: false,
        parts: [part(0), part(1)].into(),
        says: [says(0), says(1)].into(),
        words: Vec::new(),
    }
}

fn area_of(n: usize) -> f64 {
    f64::from(area::coord(n))
}

#[test]
fn a_row_is_there_once_each_chip_says_its_word_and_no_other_shows() {
    let at = area::rect(1, 2, 3, 4);
    let screen = |said: &'static [&'static str]| {
        move |spot: &Spot| {
            let n: usize = spot.parts().first()?.strip_prefix(CHIP)?.parse().ok()?;
            said.get(n).map(|name| (at, (*name).to_string()))
        }
    };
    let misses = |said| row().misses(screen(said));
    assert_eq!(misses(&["word 0", "word 1"]), None);
    let why = |said| misses(said).unwrap_or_default();
    assert_eq!(why(&["word 0"]), "words.chip-1 does not show");
    let other = why(&["word 0", "a name"]);
    assert_eq!(other, "words.chip-1 says \"a name\" and not \"word 1\"");
    let more = why(&["word 0", "word 1", "a name"]);
    assert_eq!(more, "one more chip shows: \"a name\"");
}

#[test]
fn a_thing_to_tick_goes_by_its_number_and_a_button_of_the_foot_by_its_side() {
    let mut page = row();
    page.parts = [("tile-0".into(), [0.0; 4]), ("tile-1".into(), [1.0; 4])].into();
    page.says = [("tile-1".into(), "Undo 1".into())].into();
    assert_eq!(page.named(&Spot::Tile(1)), Some(vec![[1.0; 4]]));
    assert_eq!(page.named(&Spot::Tiles(2)), Some(vec![[0.0; 4], [1.0; 4]]));
    assert_eq!(page.named(&Spot::Tiles(3)), None);
    assert_eq!(page.named(&Spot::Choice(0)), None);
    let at = area::rect(0, 0, 1, 1);
    let tile = |spot: &Spot| match spot {
        Spot::Tile(n) => Some((at, ["", "Undo 1"][*n].to_string())),
        Spot::Foot(Side::Right) => Some((at, "Save order (2)".to_string())),
        _ => None,
    };
    assert_eq!(page.misses(tile), None);
    let right = Spot::Foot(Side::Right);
    assert_eq!(page.named(&right), None);
    page.parts.insert("foot-right".into(), [2.0; 4]);
    page.says
        .insert("foot-right".into(), "Save order (3)".into());
    assert_eq!(page.named(&right), Some(vec![[2.0; 4]]));
    let why = "foot-right says \"Save order (2)\" and not \"Save order (3)\"";
    assert_eq!(page.misses(tile).as_deref(), Some(why));
}

#[test]
fn a_numbers_row_has_its_less_at_the_left_of_its_buttons_and_its_more_at_the_right() {
    let mut page = row();
    page.parts = [("buttons-days".into(), [10.0, 5.0, 100.0, 40.0])].into();
    page.says.clear();
    let nth = |n: usize| -> Spot {
        let button = serde_json::json!({ "button": { "of": "days", "n": n } });
        serde_json::from_value(button).expect("a button")
    };
    assert_eq!(page.named(&nth(0)), Some(vec![[10.0, 5.0, 40.0, 40.0]]));
    assert_eq!(page.named(&nth(1)), Some(vec![[70.0, 5.0, 40.0, 40.0]]));
    let all = Spot::Buttons("days".into());
    assert_eq!(page.named(&all), Some(vec![[10.0, 5.0, 100.0, 40.0]]));
    assert_eq!(page.named(&Spot::Buttons("other".into())), None);
    let at = area::rect(0, 0, 1, 1);
    let screen = |spot: &Spot| (*spot == all).then(|| (at, String::new()));
    assert_eq!(page.misses(screen), None);
    assert!(page.misses(|_| None).is_some());
}

#[test]
fn a_window_that_comes_up_by_itself_must_show_also_when_no_reader_finds_its_words() {
    let mut label = row();
    label.on = Host::Tip;
    label.parts = [("drawn-tip".into(), [9.0, 6.0, 114.0, 32.0])].into();
    label.says.clear();
    let window = Spot::Window("window.tip".into());
    let screen = |spot: &Spot| (*spot == window).then(|| (area::rect(0, 0, 1, 1), String::new()));
    assert_eq!(label.misses(screen), None);
    let why = label.misses(|_| None);
    assert_eq!(why.as_deref(), Some("window.tip does not show"));
}

/// The room that a row with a button at its right end leaves free, in a list of two, beside so many of its `words`.
fn free(words: [Units; 2], line: Option<usize>, wide: Option<u32>) -> Option<Rect> {
    let aside = Aside {
        free: 16.0,
        lead: 40.0,
        ..Aside::default()
    };
    let mut view = row();
    view.parts = [
        ("clip.row-1".into(), [8.0, 100.0, 400.0, 46.0]),
        ("clip.row-1-open".into(), [340.0, 104.0, 60.0, 32.0]),
    ]
    .into();
    view.words = words.to_vec();
    // A word of another row, a tick's number, and the word on a button.
    let others = [[60.0, 20.0, 300.0, 12.0], [20.0, 112.0, 6.0, 22.0]];
    view.words.extend(others);
    view.words.push([350.0, 110.0, 40.0, 16.0]);
    let of = Free {
        of: "clip.row-1".into(),
        line,
        wide,
    };
    view.free(&of, &aside, area::rect(1000, 500, 800, 92), 2.0)
}

#[test]
fn a_rows_words_leave_the_room_up_to_its_buttons_free_on_their_wider_side() {
    let latin = [[60.0, 124.0, 80.0, 12.0], [60.0, 106.0, 140.0, 15.0]];
    let all = free(latin, None, None);
    assert_eq!(all, Some(area::rect(1416, 500, 248, 92)));
    let line = free(latin, Some(1), Some(30));
    assert_eq!(line, Some(area::rect(1296, 548, 60, 24)));
    let arabic = [[230.0, 106.0, 100.0, 15.0], [250.0, 124.0, 80.0, 12.0]];
    let all = free(arabic, None, None);
    assert_eq!(all, Some(area::rect(1080, 500, 332, 92)));
    assert_eq!(free(arabic, Some(2), None), None);
    let near = [[170.0, 106.0, 100.0, 15.0], [190.0, 124.0, 80.0, 12.0]];
    let all = free(near, None, Some(30));
    assert_eq!(all, Some(area::rect(1232, 500, 60, 92)));
}

#[test]
fn each_window_has_a_title_in_every_language_and_the_parts_of_a_panel_are_its_own() {
    for host in [Host::Settings].into_iter().chain(Host::POPS) {
        let title = host.title().expect("a title");
        assert!(ftl::every(title).is_ok(), "{title}");
    }
    assert_eq!(Host::Settings.title(), Some(&*shipped().window.title));
    assert_eq!(popped("clip.insert"), Ok(true));
    assert_eq!(popped("settings.rail.look"), Ok(false));
}

#[test]
fn every_view_was_measured_in_each_look_and_language_of_the_table() {
    let table = shipped();
    let names = views()
        .expect("reads")
        .keys()
        .filter_map(|k| k.split(' ').next());
    for name in names {
        for look in &table.look {
            for lang in &table.lang {
                let of = view(name, (&look.theme, &look.mode), &lang.name);
                assert!(of.is_ok_and(|v| !v.parts.is_empty()), "{name}");
            }
        }
    }
    assert!(view("none", ("native", "light"), "en").is_err());
    assert_eq!(known("none"), Ok(false));
}

#[test]
fn a_sign_without_a_word_in_any_language_is_told_from_a_key_with_its_name() {
    for sign in ["snip.bar.close", "snip.tool.cover"] {
        assert_eq!(bare(sign), Ok(true), "{sign}");
    }
    for other in ["snip.strip.copy", "snip.bar.none"] {
        assert_eq!(bare(other), Ok(false), "{other}");
    }
}
