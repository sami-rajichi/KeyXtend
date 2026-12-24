//! Hands kx-ui's Qt Quick tests what the book shows and clicks in Settings, with the places this tool takes them to have
//! (`qmltest/fixtures/book.js`): there each is held against the window as Qt draws it.

use std::collections::{BTreeMap, BTreeSet};

use kx_mod_keyboard::KeyboardSettings;
use kx_test_support::golden::assert_golden;
use serde_json::{Value, json};

use super::*;
use crate::shots::shown::{self, View};
use crate::shots::table::{Scene, Step, Until};

/// The fixture, from this crate, and what it starts with.
const FILE: &str = "../../crates/kx-ui/qmltest/fixtures/book.js";
const HEAD: &str = ".pragma library\n// Written by kx-gates' tests of `shots`; do not edit.\n";

/// The zooms whose pictures show a row's cards, each with that row.
const CARDS: [(&str, &str); 3] = [
    ("row", "ui.theme"),
    ("window", "ui.theme"),
    ("cards", "keyboard.lang_key"),
];

/// What the id of a typed line starts with.
const FIELD: &str = "settings.field";
/// The languages' text of an address' ending.
const ENDING: &str = "ending";

/// Where the part `id` lies in `w` on the first page that shows it.
fn lies(w: &Window, id: &str) -> Option<Rect> {
    let mut features = on(OPENS);
    features.open(OPENS);
    let sections = Section::ALL.into_iter().map(Stand::at);
    sections.chain([features]).find_map(|mut at| {
        loop {
            let (was, part) = (at, w.part(id, &at));
            at.turn(true, w.span());
            if part.is_some() || at == was {
                return part;
            }
        }
    })
}

/// The measured views that `scene` waits for, in the table's first look and language.
fn views(table: &Shots, scene: &Scene) -> Vec<&'static View> {
    let (look, lang) = (&table.look[0], &table.lang[0].name);
    let seen = |step: &Step| match step {
        Step::Until(Until::View(name)) => shown::view(name, (&look.theme, &look.mode), lang).ok(),
        _ => None,
    };
    scene.steps.iter().filter_map(seen).collect()
}

/// The parts the table's scenes name, each with the width of its window, and whether a picture is cut around it or marks it;
/// but what `shown.js` measures is not one, as `Window` does not know where it lies: a typed line, and the rows of a page
/// whose words need more room.
fn named(table: &Shots) -> BTreeMap<(u32, String), bool> {
    let mut all = BTreeMap::new();
    for scene in &table.scene {
        let Some(wide) = table.zoom_of(scene).and_then(|z| z.settings) else {
            continue;
        };
        let crops = scene.shot.iter().map(|s| s.crop.spot());
        let marks = scene.shot.iter().flat_map(|s| s.marks.values());
        let cut: BTreeSet<&String> = crops.chain(marks).flat_map(Spot::parts).collect();
        let views = views(table, scene);
        let grown =
            |id: &str| after(id, ROW).is_some() && views.iter().any(|v| v.part(id).is_some());
        let ids = scene.spots().flat_map(Spot::parts);
        let ids = ids.filter(|id| after(id, FIELD).is_none() && !grown(id));
        for id in ids {
            *all.entry((wide, id.clone())).or_insert(false) |= cut.contains(id);
        }
    }
    all
}

/// The window `wide` units wide from the screen's corner, at a pixel to a unit.
fn plain(wide: u32) -> Window {
    let shape = Themes::shipped().expect("themes").shape.settings;
    let work = area::rect(0, 0, i32::try_from(wide).expect("a width"), WORK.h);
    Window::new(&shape, wide, work, 0.0, 1.0)
}

/// `r` as the fixture holds a box.
fn told(r: Rect) -> Value {
    json!([r.x, r.y, r.w, r.h])
}

/// Each line of `all` of the list `name` in the fixture.
fn list(name: &str, all: impl Iterator<Item = Value>) -> String {
    let lines: Vec<String> = all.map(|p| format!("  {p}")).collect();
    format!("var {name} = [\n{}\n];\n", lines.join(",\n"))
}

/// The words that the row over the keys offers in each language, by the names of their views, and how many of them it shows
/// in the zoom that shows fewer; the addresses it knows; the ending that a scene types; the shortcuts of the keyboard's
/// first page as a new user has them; and how wide each zoom opens Settings.
fn words(table: &Shots) -> String {
    let few = table
        .zoom
        .iter()
        .find_map(|z| z.own.get("predict")?.get("chips")?.as_integer());
    let langs = table.lang.iter();
    let chips = langs.clone().map(|l| (l.name.clone(), json!(l.chips)));
    let chips = Value::from_iter(chips);
    let ending = Value::from_iter(langs.map(|l| (l.name.clone(), json!(l.words[ENDING]))));
    let known = json!(table.known);
    let few = few.expect("such a zoom");
    let settings = KeyboardSettings::from_defaults().expect("settings");
    let shortcuts = json!(settings.shortcut_pages[0]);
    let wide = table.zoom.iter();
    let wide = wide.filter_map(|z| Some((z.name.clone(), json!(z.settings?))));
    let widths = Value::from_iter(wide);
    let all = [
        ("few", json!(few)),
        ("chips", chips),
        ("known", known),
        ("ending", ending),
        ("shortcuts", shortcuts),
        ("widths", widths),
    ];
    all.map(|(name, value)| format!("var {name} = {value};\n"))
        .concat()
}

#[test]
fn the_book_fixture_holds_the_parts_cards_and_rows_of_settings_with_their_places_and_the_looks() {
    let (table, all) = (shipped(), named(&shipped()));
    let wides: BTreeSet<u32> = all.keys().map(|(wide, _)| *wide).collect();
    // What only Keyboard parts shows stands among the short rows.
    let short =
        |id: &str| after(id, ROW).is_some_and(|r| pages::row(r).is_none() && PARTS.contains(&r));
    let parts = all.iter().filter(|((_, id), _)| !short(id));
    let parts = parts.map(|((wide, id), cut)| {
        let r = lies(&plain(*wide), id).expect("a part");
        json!({ "id": id, "width": wide, "pictured": cut, "box": told(r) })
    });
    let cards = CARDS.map(|(zoom, row)| {
        let zoom = table.zoom.iter().find(|z| z.name == zoom);
        let wide = zoom.and_then(|z| z.settings).expect("its Settings");
        let boxes = plain(wide).choices(&on(row), None).into_iter().map(told);
        json!({ "row": row, "width": wide, "boxes": boxes.collect::<Value>() })
    });
    let mut keyboard = on("keyboard.side");
    keyboard.open("keyboard.side");
    let short = wides.iter().flat_map(|w| PARTS.map(|part| (*w, part)));
    let short = short.map(|(wide, part)| {
        let id = format!("{ROW}.{part}");
        let r = plain(wide).part(&id, &keyboard).expect("a row");
        let cut = all.get(&(wide, id.clone())) == Some(&true);
        json!({ "id": id, "width": wide, "pictured": cut, "box": told(r) })
    });
    // The zooms whose picture is the window whole, with the note under a row.
    let shows = |spot: &Spot| matches!(spot, Spot::Window(_));
    let whole = table.scene.iter();
    let whole = whole.filter(|s| s.shot.iter().any(|shot| shows(shot.crop.spot())));
    let whole = whole.filter_map(|s| table.zoom_of(s)?.settings);
    let looks = table.look.iter().map(|l| json!([l.theme, l.mode]));
    let text = [
        HEAD.to_string(),
        list("parts", parts),
        list("cards", cards.into_iter()),
        list("short", short),
        format!("var whole = {};\n", json!(whole.collect::<Vec<_>>())),
        format!("var looks = {};\n", looks.collect::<Value>()),
        words(&table),
    ];
    let text = text.concat();
    assert_golden(Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE), &text);
}
