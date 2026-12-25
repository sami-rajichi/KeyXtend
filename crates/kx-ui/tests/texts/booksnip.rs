//! Snip's windows that the book's pictures show (`qmltest/fixtures/booksnip.js`), as the hub writes them over the boxes of
//! the picture tool's own scenes, one pixel to a unit: the copy that is filmed makes the same pages by the same file
//! (`apps/keyxtend/src/posed/snip`), so that tool takes its marks from the same windows.

#[path = "../../../../apps/keyxtend/src/posed/snip/sheets.rs"]
mod sheets;

use crate::qml::{HEAD, fixture, hub, on_windows, var};
use kx_module_api::Bus;
use kx_module_api::ports::{BASE_DPI, BGRX_BYTES, Point, Rect, Shot, SnipPage, SnipView};
use kx_test_support::host::FakeCore;
use kx_test_support::paths::native;
use serde_json::{Map, Value, json};
use sheets::{FOLDER, Under};
use std::sync::Arc;
use toml::Table;

/// The fixture's file name.
pub const FILE: &str = "booksnip.js";
/// The scenes, and how the views that they wait for are called before a page's name.
const MADE: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots-snip.toml");
const VIEW: &str = "snip-";
/// What the cover takes in the middle of its part: the tool lays it by the letters that it hides, which only it knows.
const COVERED: [i32; 2] = [60, 22];

/// The box `value` in whole units.
#[allow(
    clippy::cast_possible_truncation,
    reason = "The table's boxes are whole units."
)]
fn boxed(value: &toml::Value) -> Rect {
    let each = value.as_array().expect("a box").iter();
    let all: Vec<i32> = each
        .map(|v| v.as_integer().expect("whole") as i32)
        .collect();
    let [x, y, w, h] = all[..] else {
        panic!("{all:?} is no box")
    };
    Rect { x, y, w, h }
}

/// What lies under Snip in `scene`, on ground without a thing.
fn under(scene: &Table) -> Under {
    let (snap, size) = (&scene["snap"], &scene["box"]["size"]);
    let whole = |n: usize| i32::try_from(size[n].as_integer().expect("whole")).expect("a size");
    let (w, h) = (whole(0), whole(1));
    let (wide, high) = (w.unsigned_abs(), h.unsigned_abs());
    let bytes = usize::try_from(wide * high).expect("a size") * BGRX_BYTES;
    let part = boxed(&snap["part"]);
    let [cw, ch] = COVERED;
    let from = Point {
        x: part.x + (part.w - cw) / 2,
        y: part.y + (part.h - ch) / 2,
    };
    Under {
        screen: Rect { x: 0, y: 0, w, h },
        dpi: BASE_DPI,
        part,
        editor: snap.get("editor").map(boxed),
        cover: snap.get("cover").map(|_| Rect {
            x: from.x,
            y: from.y,
            w: cw,
            h: ch,
        }),
        shot: Shot::new(wide, high, vec![0; bytes]).expect("a shot"),
    }
}

/// Each page that a scene waits for, by its name, with what lies under it.
fn pages() -> Vec<(String, Under)> {
    let all: Table = MADE.parse().expect("the tool's table");
    let scenes = all["scene"].as_array().expect("scenes").iter();
    let mut found: Vec<(String, Under)> = Vec::new();
    for scene in scenes.map(|s| s.as_table().expect("a scene")) {
        let steps = scene["steps"].as_array().expect("steps").iter();
        let views = steps.filter_map(|s| s.get("until")?.get("view")?.as_str());
        for name in views.map(|v| v.strip_prefix(VIEW).expect("a view of Snip")) {
            let own = (name.to_owned(), under(scene));
            let same = found.iter().find(|(n, _)| *n == own.0);
            assert!(same.is_none_or(|s| *s == own), "{name}: over two boxes");
            if same.is_none() {
                found.push(own);
            }
        }
    }
    found
}

/// The page `name` over `under`.
fn page(name: &str, under: &Under) -> SnipPage {
    sheets::page(name, under, native).unwrap_or_else(|| panic!("no page {name}"))
}

/// Every page as the hub writes it, by name, with where the editor opens.
fn views() -> Value {
    let (hub, _host) = hub("en");
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let _heard = hub.listen(&bus).expect("the hub listens");
    let each = (1..).zip(pages()).map(|(round, (name, under))| {
        let page = SnipPage {
            round,
            ..page(&name, &under)
        };
        bus.publish(&SnipView::new(page)).expect("the view is sent");
        hub.snip_woken();
        let json = on_windows(&hub.snip_json(), FOLDER);
        let view: Value = serde_json::from_str(&json).expect("snip JSON");
        (name, json!({ "view": view, "editor": under.editor }))
    });
    Value::Object(each.collect::<Map<_, _>>())
}

#[test]
fn the_books_pages_of_snip_match_the_hub() {
    let text = format!("{HEAD}{}", var("pages", &views(), true));
    fixture(FILE.to_owned(), &text);
}

/// The editor's picture is the part that was taken, and nothing that was not asked for shows beside a page.
#[test]
fn a_page_shows_what_was_taken_and_nothing_else() {
    use kx_module_api::ports::SnipStage;
    for (name, under) in pages() {
        let page = page(&name, &under);
        assert!(page.note.is_none() && !page.dialog, "{name}");
        assert_eq!(page.ask.is_some(), name == "ask");
        assert_eq!(page.panel.is_some(), name == "panel");
        if let SnipStage::Edit(editor) = page.stage {
            let size = (editor.picture.width(), editor.picture.height());
            assert_eq!(
                size,
                (under.part.w.unsigned_abs(), under.part.h.unsigned_abs())
            );
            assert_eq!(editor.place, under.editor, "{name}");
        }
    }
}
