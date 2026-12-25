//! Tests of the drawn desk, read pixel by pixel.

use kx_module_api::ports::Point;

use super::*;
use crate::shots::desk::tests::desk;
use crate::shots::letters::Blocks;
use crate::shots::table::Spot;

const SIZE: (i32, i32) = (1000, 600);

fn grey(v: u8) -> Rgba {
    Rgba {
        r: v,
        g: v,
        b: v,
        a: u8::MAX,
    }
}

/// Colours one can tell apart in a pixel.
fn colours() -> Colours {
    Colours {
        ground: grey(200),
        ink: grey(0),
        sheet: grey(250),
        folder: grey(150),
    }
}

/// `d` drawn with letters of 8 pixels.
fn drawn(d: &Desk) -> Canvas {
    paint(d, &colours(), &Blocks(8), SIZE).expect("drawn")
}

/// The red of pixel `(x, y)`.
fn red(c: &Canvas, x: i32, y: i32) -> u8 {
    part(c, area::rect(x, y, 1, 1))[2]
}

#[test]
fn an_empty_desk_is_the_papers_one_colour() {
    let c = drawn(&desk("en", &[]));
    let paper = [200, 200, 200, 255];
    assert!(c.bgra.as_chunks::<PIXEL>().0.iter().all(|p| *p == paper));
}

#[test]
fn a_sheet_is_filled_outlined_and_folded_at_its_outer_corner() {
    let en = drawn(&desk("en", &[(Kind::File, "file", [0.5, 0.5])]));
    let (left, top, right) = (466, 258, 466 + 67);
    assert_eq!(red(&en, left + 34, top + 42), 250, "the sheet's middle");
    assert!(red(&en, left, top + 40) < 200, "its line is darker");
    assert_eq!(red(&en, right, top), 200, "the fold's corner is cut away");
    assert!(red(&en, left, top) < 200, "the other corner is not");
    let ar = drawn(&desk("ar", &[(Kind::File, "file", [0.5, 0.5])]));
    assert_eq!(red(&ar, left, top), 200, "Arabic folds the other corner");
    assert!(red(&ar, right, top) < 200);
}

#[test]
fn a_word_lies_where_the_desk_says() {
    let d = desk("en", &[(Kind::File, "file", [0.5, 0.5])]);
    let c = drawn(&d);
    let label = d.things[0].label.expect("a name");
    let ink = part(&c, label);
    assert!(
        ink.as_chunks::<PIXEL>().0.iter().all(|p| p[0] == 0),
        "full blocks of ink"
    );
    assert_eq!(red(&c, label.x - 1, label.y), 200);
}

#[test]
fn a_box_one_types_in_holds_its_text_and_a_thin_caret_after_it() {
    let d = desk("en", &[(Kind::Field, "hello", [0.5, 0.5])]);
    let (c, sheet) = (drawn(&d), d.things[0].sheet);
    let caret = d.whole_of(&Spot::Caret).expect("a caret");
    let middle = sheet.y + sheet.h / 2;
    assert!(red(&c, sheet.x, middle) < 250, "its edge");
    assert_eq!(
        red(&c, sheet.x + 4, middle),
        250,
        "the room before its text"
    );
    assert_eq!(red(&c, caret.x, middle), 0, "the caret in the ink");
    assert_eq!(
        red(&c, caret.x + caret.w, middle),
        250,
        "and nothing after it"
    );
}

#[test]
fn what_is_marked_in_a_box_lies_on_its_own_ground_and_no_caret_stands_there() {
    let mut d = desk("en", &[(Kind::Field, "hello", [0.5, 0.5])]);
    let (sheet, caret) = (d.things[0].sheet, d.whole_of(&Spot::Caret));
    let caret = caret.expect("a caret");
    d.line.as_mut().expect("a line").mark((1, 3));
    let marked = d.whole_of(&Spot::Chosen).expect("the marked part");
    let c = paint(&d, &colours(), &Bare(Blocks(8)), SIZE).expect("drawn");
    let y = sheet.y + sheet.h / 2;
    let inside = [marked.x, marked.x + marked.w - 1];
    assert!(inside.iter().all(|x| red(&c, *x, y) < 250), "its ground");
    let beside = [marked.x - 1, marked.x + marked.w, caret.x];
    assert_eq!(beside.map(|x| red(&c, x, y)), [250; 3], "nothing beside it");
}

#[test]
fn a_page_shows_its_lines_paler_than_its_heading() {
    let d = desk("en", &[(Kind::Page, "heading", [0.5, 0.5])]);
    let (c, page) = (drawn(&d), &d.things[0]);
    let darkest = |r: Rect| {
        let part = part(&c, r);
        let pixels = part.as_chunks::<PIXEL>().0.iter();
        pixels.map(|p| p[2]).min().expect("a pixel")
    };
    let heading = darkest(page.label.expect("a heading"));
    let lines: Vec<_> = page.lines.iter().map(|(at, _)| darkest(*at)).collect();
    assert_eq!(heading, 0);
    assert!(lines.iter().all(|v| (1..200).contains(v)), "{lines:?}");
}

#[test]
fn a_menu_lies_over_its_shadow_with_its_lit_row_darker() {
    let mut d = desk("en", &[]);
    d.menu_at(Point { x: 100, y: 100 });
    let still = drawn(&d);
    assert_eq!(red(&still, 245, 120), 250, "no row is lit");
    assert!(red(&still, 180, 100 + 156 + 3) < 200, "a shadow below");
    assert_eq!(red(&still, 180, 100 + 156 + 40), 200, "which ends");
    d.moved(Point { x: 110, y: 110 });
    let lit = drawn(&d);
    let row = d.whole_of(&Spot::Row(0)).expect("a row");
    assert!(red(&lit, 245, 120) < 250 && row.y == 100);
    assert_eq!(red(&lit, 245, 180), 250, "the second row is not");
}

#[test]
fn a_chosen_file_has_its_shade() {
    let mut d = desk("en", &[(Kind::File, "file", [0.5, 0.5])]);
    d.things[0].chosen = true;
    assert!(
        red(&drawn(&d), 466 - 4, 300) < 200,
        "the shade reaches past the sheet"
    );
}

#[test]
fn a_carried_file_leaves_a_pale_one_behind_and_a_dropped_one_looks_out_of_its_folder() {
    let place = [
        (Kind::Folder, "folder", [0.7, 0.5]),
        (Kind::File, "file", [0.2, 0.5]),
    ];
    let mut d = desk("en", &place);
    let at = |x, y| Point { x, y };
    d.press(at(200, 300), crate::shots::desk::Mods::default());
    d.moved(at(450, 300));
    let way = drawn(&d);
    let (old, now) = (red(&way, 200, 300), red(&way, 450, 300));
    assert_eq!(now, 250, "the sheet at the pointer");
    assert!(old > 200 && old < 235, "a pale sheet over the paper: {old}");
    d.moved(at(700, 300));
    d.let_go(at(700, 300));
    let done = drawn(&d);
    assert_eq!(red(&done, 200, 300), 200, "its old place is empty");
    let folder = d.sheet_of(&Spot::Thing("folder".into())).expect("a folder");
    let out = |y: i32| red(&done, folder.x + folder.w / 2, folder.y + y);
    assert_eq!(
        (out(-6), out(-14)),
        (250, 200),
        "a sheet above it, then paper"
    );
    assert_eq!(out(40), 150, "the folder's own colour lies over the rest");
}

/// Letters that leave no ink, so what lies under them shows.
struct Bare(Blocks);

impl Letters for Bare {
    fn size(&self, text: &str) -> Result<(i32, i32), String> {
        self.0.size(text)
    }

    fn edges(&self, text: &str) -> Result<Vec<i32>, String> {
        self.0.edges(text)
    }

    fn mask(&self, text: &str) -> Result<Mask, String> {
        let mut mask = self.0.mask(text)?;
        mask.ink.fill(0);
        Ok(mask)
    }
}

#[test]
fn what_is_marked_in_the_line_is_shaded_from_end_to_end() {
    let mut d = desk("en", &[(Kind::Line, "line", [0.5, 0.5])]);
    let span = d.whole_of(&Spot::Span).expect("a span");
    let y = span.y + 1;
    d.press(Point { x: span.x, y }, crate::shots::desk::Mods::default());
    d.moved(Point {
        x: span.x + span.w,
        y,
    });
    let c = paint(&d, &colours(), &Bare(Blocks(8)), SIZE).expect("drawn");
    let (from, to) = (span.x, span.x + span.w);
    assert_eq!([from - 1, to].map(|x| red(&c, x, y)), [200, 200]);
    assert!([from, to - 1].iter().all(|x| red(&c, *x, y) < 200));
}
