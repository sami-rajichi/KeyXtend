//! Tests of the desk: where things lie, and that clicks, drags and right-clicks do what they do in any program.

use super::*;
use crate::shots::letters::Blocks;
use crate::shots::table::Spot;
use crate::shots::table::tests::shipped;

/// The room above the keyboard, in pixels.
const ROOM: Rect = Rect {
    x: 0,
    y: 0,
    w: 1000,
    h: 600,
};
/// A letter's side in pixels.
const LETTER: i32 = 8;

/// One thing for a scene's desk.
fn placed(kind: Kind, name: &str, at: [f64; 2]) -> Placed {
    Placed {
        kind,
        name: name.into(),
        at,
        by: [0.0; 2],
        bare: false,
        marked: None,
        wide: None,
    }
}

/// A desk with `things` in language `lang`, at two pixels to a unit.
pub fn desk(lang: &str, things: &[(Kind, &str, [f64; 2])]) -> Desk {
    let all = things
        .iter()
        .map(|&(kind, name, at)| placed(kind, name, at));
    laid(lang, &all.collect::<Vec<_>>())
}

/// A desk with `things` as a scene has them.
fn laid(lang: &str, things: &[Placed]) -> Desk {
    let s = shipped();
    let of = |l: &&Lang| l.name == lang;
    let lang = s.lang.iter().find(of).expect("a language");
    let sizes = Sizes {
        units: s.desk.clone(),
        scale: 2.0,
    };
    Desk::new(sizes, ROOM, things, (lang, lang.rtl()), &Blocks(LETTER)).expect("a desk")
}

/// The file's spot.
fn file() -> Spot {
    Spot::Thing("file".into())
}

fn at(x: i32, y: i32) -> Point {
    Point { x, y }
}

const NONE: Mods = Mods {
    ctrl: false,
    shift: false,
};

#[test]
fn a_file_lies_around_its_place_with_its_name_under_its_middle() {
    let d = desk("en", &[(Kind::File, "file", [0.5, 0.5])]);
    let sheet = d.sheet_of(&file()).expect("a sheet");
    assert_eq!(sheet, area::rect(466, 258, 68, 84), "34 x 42 units");
    let whole = d.whole_of(&file()).expect("a box");
    assert_eq!(
        whole,
        area::rect(466, 258, 68, 84 + 8 + LETTER),
        "Letter is narrower"
    );
}

#[test]
fn a_thing_may_lie_beside_its_place_and_show_no_name() {
    let mut beside = placed(Kind::File, "file", [0.5, 0.5]);
    (beside.by, beside.bare) = ([60.0, -10.0], true);
    let at = |lang| {
        let d = laid(lang, std::slice::from_ref(&beside));
        assert_eq!(d.things[0].label, None, "{lang}");
        assert_eq!(d.words(), [], "{lang}: nothing to read");
        d.whole_of(&file()).expect("a sheet")
    };
    assert_eq!(at("en"), area::rect(466 + 120, 258 - 20, 68, 84));
    assert_eq!(at("ar"), area::rect(466 - 120, 258 - 20, 68, 84));
}

#[test]
fn arabic_mirrors_the_place_and_the_menu() {
    let en = desk("en", &[(Kind::File, "file", [0.2, 0.5])]);
    let ar = desk("ar", &[(Kind::File, "file", [0.2, 0.5])]);
    let x = |d: &Desk| d.sheet_of(&file()).expect("a sheet").x + 34;
    assert_eq!((x(&en), x(&ar)), (200, 800));
    let open = |mut d: Desk| {
        d.menu_at(at(500, 300));
        let menu = d.whole_of(&Spot::Menu).expect("a menu");
        let words: Vec<_> = d.menu_words().into_iter().map(|(r, _)| r).collect();
        (menu, words)
    };
    // The empty column of 45 units, "Rename" of 6 letters and 7 units after it.
    let (menu, words) = open(en);
    assert_eq!(menu, area::rect(500, 300, 90 + 48 + 14, 156));
    assert_eq!(words[2], area::rect(590, 300 + 104 + 22, 48, 8));
    let (menu, words) = open(ar);
    assert_eq!(menu.x + menu.w, 500, "it opens to the left");
    assert_eq!(words[0].x + words[0].w, 500 - 56, "after 28 units");
    assert!(words.iter().all(|w| area::holds(menu, *w)));
}

#[test]
fn a_menu_opens_with_no_row_lit_until_the_pointer_moves() {
    let mut d = desk("en", &[]);
    d.menu_at(at(100, 100));
    d.moved(at(101, 101));
    let lit = d.menu.as_ref().expect("open").lit;
    assert_eq!(lit, None, "a tremble lights nothing");
    d.moved(at(110, 160));
    assert_eq!(
        d.menu.as_ref().expect("open").lit,
        Some(1),
        "the second row"
    );
    assert_eq!(
        d.whole_of(&Spot::Row(1)),
        Some(area::rect(100, 152, 152, 52))
    );
    d.press(at(900, 500), NONE);
    assert!(d.menu.is_none(), "a click closes it");
}

#[test]
fn a_drag_moves_a_file_and_a_drop_on_the_folder_puts_it_in() {
    let folder = Spot::Thing("folder".into());
    let place = [
        (Kind::File, "file", [0.2, 0.5]),
        (Kind::Folder, "folder", [0.6, 0.5]),
    ];
    let mut d = desk("en", &place);
    d.press(at(200, 300), NONE);
    assert!(!d.holding(), "a press alone moves nothing");
    assert_eq!(d.carried(), None);
    d.moved(at(400, 310));
    assert!(d.holding());
    assert_eq!(d.sheet_of(&file()).expect("a sheet").x, 166 + 200);
    let old = d.whole_of(&Spot::Old).expect("its old place");
    assert_eq!((old.x, old.y), (166, 258), "it stays where it was taken");
    assert_eq!(
        d.whole_of(&Spot::Shade("file".into())),
        None,
        "no shade on the way"
    );
    d.moved(at(600, 300));
    d.let_go(at(600, 300));
    assert!(!d.holding());
    assert_eq!(d.whole_of(&Spot::Old), None);
    let (looks, whole) = (d.sheet_of(&file()), d.sheet_of(&folder).expect("a folder"));
    let looks = looks.expect("its upper end");
    assert_eq!(
        looks,
        area::rect(566 + 10, 258 - 12, 48, 22),
        "6 units out of it"
    );
    assert!(looks.y < whole.y && looks.y + looks.h < whole.y + whole.h / 4);
    assert!(
        !d.things.iter().any(|t| t.chosen),
        "nothing is chosen any more"
    );
}

#[test]
fn a_chosen_file_has_a_shade_around_it() {
    let mut d = desk("en", &[(Kind::File, "file", [0.5, 0.5])]);
    let shade = Spot::Shade("file".into());
    assert_eq!(d.whole_of(&shade), None);
    d.press(at(500, 300), NONE);
    d.let_go(at(500, 300));
    let whole = d.whole_of(&file()).expect("a box");
    assert_eq!(d.whole_of(&shade), Some(area::grown(whole, 8)), "4 units");
}

#[test]
fn ctrl_adds_to_what_is_chosen_and_a_click_beside_clears_it() {
    let names = ["file", "list", "plan"];
    let place = [0.2, 0.5, 0.8].map(|x| x);
    let things: Vec<_> = names
        .iter()
        .zip(place)
        .map(|(n, x)| (Kind::File, *n, [x, 0.5]))
        .collect();
    let mut d = desk("en", &things);
    let chosen = |d: &Desk| d.things.iter().map(|t| t.chosen).collect::<Vec<_>>();
    let ctrl = Mods {
        ctrl: true,
        shift: false,
    };
    d.press(at(200, 300), NONE);
    d.let_go(at(200, 300));
    d.press(at(800, 300), ctrl);
    d.let_go(at(800, 300));
    assert_eq!(chosen(&d), [true, false, true]);
    d.press(at(10, 10), NONE);
    assert_eq!(chosen(&d), [false; 3]);
}

#[test]
fn a_drag_over_the_line_marks_up_its_letters_from_either_side() {
    for lang in ["en", "fr", "ar"] {
        let mut d = desk(lang, &[(Kind::Line, "line", [0.5, 0.5])]);
        let rtl = lang == "ar";
        let (line, span) = (d.whole_of(&Spot::Line), d.whole_of(&Spot::Span));
        let (line, span) = (line.expect("a line"), span.expect("a span"));
        let (right, end) = (span.x + span.w, line.x + line.w);
        let left = [line.x, end][usize::from(rtl)];
        let first = [span.x, right][usize::from(rtl)];
        let last = [right, span.x][usize::from(rtl)];
        assert!(
            (first - left).abs() >= 3 * LETTER,
            "{lang}: not its first word"
        );
        let stop = [end - right, span.x - line.x][usize::from(rtl)];
        assert_eq!(stop, LETTER, "{lang}: not the full stop");
        d.press(at(first, span.y + 2), NONE);
        assert_eq!(d.whole_of(&Spot::Chosen), None);
        d.moved(at(last, span.y + 2));
        assert!(
            d.holding() && d.carried().is_none(),
            "{lang}: no sheet goes along"
        );
        let ends = |d: &Desk| [Spot::First, Spot::Last].map(|s| d.whole_of(&s).expect("an end"));
        let [a, b] = ends(&d);
        assert_eq!((a.w, b.w), (4, 4), "2 units");
        assert_eq!(rtl, a.x > b.x, "{lang}: it runs its own way");
        let past = [end + LETTER, line.x - LETTER][usize::from(rtl)];
        d.moved(at(past, span.y + 2));
        d.let_go(at(past, span.y + 2));
        let got = d.whole_of(&Spot::Chosen);
        assert_eq!(got, Some(span), "{lang}: the full stop stays out");
        let shift = Mods {
            ctrl: false,
            shift: true,
        };
        d.press(at(first, span.y + 2), shift);
        let none = d.whole_of(&Spot::Chosen);
        assert_eq!(none, None, "{lang}: shift goes on from the start");
    }
}

#[test]
fn the_thin_pointer_shows_over_the_line_and_as_long_as_it_is_marked_up() {
    let mut d = desk("en", &[(Kind::Line, "line", [0.5, 0.5])]);
    let on = area::point(d.whole_of(&Spot::Line).expect("a line"), [0.5, 0.5]);
    assert!(d.beam(on) && !d.beam(at(500, 100)));
    let end = d.whole_of(&Spot::Line).map(|r| r.x + r.w).expect("a line");
    assert!(d.beam(at(end + 2, on.y)) && !d.beam(at(end + 20, on.y)));
    d.press(on, NONE);
    assert!(d.beam(at(500, 100)), "the button is still down");
    d.let_go(at(500, 100));
    assert!(!d.beam(at(500, 100)));
}
