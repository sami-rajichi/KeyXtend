//! The panels' views that the book's pictures show (`qmltest/fixtures/bookviews.js`), as the hub writes them in each language
//! with the picture tool's own made-up lists (`tools/kx-gates/kx-gates-shots-made.toml`), so the places it takes its
//! marks from are those of the same rows.

mod fills;

use crate::now::NOW_MS;
use crate::qml::{HEAD, LANGS, fixture, hub, var};
use kx_module_api::ports::{
    ClipKind, ClipPage, ClipPanel, ClipRow, ClipView, FillPanel, FillView, Filter, LocalTime,
    Pages, Pixels, When,
};
use kx_module_api::{Bus, Redacted, is_arabic, is_rtl};
use kx_test_support::host::FakeCore;
use serde_json::{Map, Value};
use std::sync::Arc;
use toml::Table;

/// The fixture's file name.
pub const FILE: &str = "bookviews.js";
/// The made-up lists, the languages' words, and the scenes of the page About.
const MADE: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots-made.toml");
const WORDS: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots.toml");
const WRONG: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots-wrong.toml");
/// Rows on a page.
const ROWS: usize = 5;
/// The made-up picture's side, as large as any here.
const SIDE: u32 = 4;
/// How many bytes the test build's own picture has (`apps/keyxtend/src/posed/seeds.rs`), as its row says; the app's `life`
/// test holds these views to what that build shows.
const PICTURE: usize = 96 * 64 * 4;

/// The list `name` in language `tag`.
fn made(name: &str, tag: &str) -> Table {
    let all: Table = MADE.parse().expect("the made-up lists");
    let list = all["made"][name][tag].as_table();
    list.expect("a list").clone()
}

/// The text of `name` that the tool types in language `tag`.
fn word(name: &str, tag: &str) -> String {
    let all: Table = WORDS.parse().expect("the tool's table");
    let langs = all["shots"]["lang"].as_array().expect("languages");
    let lang = langs.iter().find(|l| l["name"].as_str() == Some(tag));
    let text = lang.expect("a language")["words"][name].as_str();
    text.expect("a text").to_owned()
}

/// The texts of `key` in `list`; none without it.
fn texts(list: &Table, key: &str) -> Vec<String> {
    let all = list.get(key).and_then(toml::Value::as_array);
    let all = all.into_iter().flatten().filter_map(toml::Value::as_str);
    all.map(str::to_owned).collect()
}

/// The caret after `text`.
fn caret(text: &str) -> Redacted<u32> {
    Redacted::new(u32::try_from(text.chars().count()).expect("a length"))
}

/// The only time that the filmed copy knows, as the copies tell it.
fn now() -> When {
    let now = LocalTime::at(NOW_MS, 0).expect("a time");
    When {
        days_ago: 0,
        date: now.date,
        hour: now.hour,
        minute: now.minute,
    }
}

/// The filmed copy looks for a new version when its last look is long ago, so that look is at its one time.
#[test]
fn the_page_about_looked_for_a_version_at_the_one_time_of_the_filmed_copy() {
    let all: Table = WRONG.parse().expect("the scenes");
    let zooms = all["zoom"].as_array().expect("zooms").iter();
    let looks = zooms.filter_map(|z| z["own"].get("news")?.get("looked_at")?.as_integer());
    assert_eq!(looks.collect::<Vec<_>>(), [NOW_MS / 1000]);
}

/// The copy `text` with the number `id`; the picture when it is empty.
fn copied(id: usize, text: &str, pinned: bool) -> ClipRow {
    let side = usize::try_from(SIDE).expect("a side");
    let dots = || Pixels::new(SIDE, SIDE, vec![u8::MAX; side * side * 4], SIDE).expect("pixels");
    let (kind, bytes) = if text.is_empty() {
        (ClipKind::Image, PICTURE)
    } else {
        (ClipKind::Text, text.len())
    };
    ClipRow {
        id: u64::try_from(id).expect("a number"),
        kind,
        title: Redacted::new(text.to_owned()),
        rtl: is_rtl(text),
        arabic: is_arabic(text),
        app: None,
        when: now(),
        bytes: Some(u64::try_from(bytes).expect("a length")),
        tick: None,
        pinned,
        expires: false,
        thumb: text.is_empty().then(dots),
    }
}

/// The row with the ring: the last one clicked of `ticked`, else the first.
fn ring(ticked: &[usize]) -> Option<u8> {
    let row = ticked.last().copied().unwrap_or(0);
    u8::try_from(row).ok()
}

/// The first page of the list `name` in language `tag` with the rows `ticked`, in their order, that hold `find`.
fn clips(name: &str, tag: &str, ticked: &[usize], find: &str) -> ClipPage {
    let list = made(name, tag);
    let pinned = list.get("pinned").and_then(toml::Value::as_integer);
    let pinned = usize::try_from(pinned.unwrap_or(0)).expect("a count");
    let all = texts(&list, "copies");
    let count = all.len();
    let rows = all
        .iter()
        .enumerate()
        .map(|(n, t)| copied(n, t, n < pinned));
    let holds = |r: &ClipRow| r.title.expose().to_lowercase().contains(find);
    let mut rows: Vec<ClipRow> = rows.filter(holds).collect();
    let pages = rows.len().div_ceil(ROWS);
    rows.truncate(ROWS);
    for (n, row) in (1..).zip(ticked) {
        rows[*row].tick = Some(n);
    }
    ClipPage {
        round: 1,
        ticked: u16::try_from(ticked.len()).expect("a count"),
        rows,
        highlight: ring(ticked),
        filter: Filter::All,
        search: Redacted::new(find.to_owned()),
        caret: caret(find),
        pages: Pages {
            at: 0,
            count: u16::try_from(pages).expect("a count"),
        },
        unpin: false,
        preview: None,
        confirm: None,
        unpinned: u16::try_from(count - pinned).expect("a count"),
        room: None,
        cap: 1,
        note: None,
        kept_days: 7,
        empty: false,
    }
}

/// The clipboard history's pages in language `tag`, by the names of their views.
fn copies(tag: &str) -> Vec<(&'static str, ClipPage)> {
    let mut ask = clips("many", tag, &[], "");
    ask.confirm = Some(ask.unpinned);
    vec![
        ("copies-many", clips("many", tag, &[], "")),
        ("copies-panel", clips("many", tag, &[1], "")),
        ("copies-four", clips("four", tag, &[], "")),
        ("copies-tick", clips("four", tag, &[3], "")),
        ("copies-five", clips("five", tag, &[], "")),
        ("copies-rows", clips("five", tag, &[2, 3, 4], "")),
        ("copies-find", clips("many", tag, &[], &word("find", tag))),
        ("copies-ask", ask),
    ]
}

/// Every view in language `tag`, by name.
fn views(tag: &str) -> Value {
    let (hub, _host) = hub(tag);
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let _heard = hub.listen(&bus).expect("the hub listens");
    let read = |json: String| -> Value { serde_json::from_str(&json).expect("panel JSON") };
    let mut all = Map::new();
    bus.publish(&ClipPanel { open: true })
        .expect("the panel opens");
    for (name, page) in copies(tag) {
        bus.publish(&ClipView::new(page)).expect("the view is sent");
        all.insert(name.to_owned(), read(hub.clip_json()));
    }
    bus.publish(&FillPanel { open: true })
        .expect("the panel opens");
    for (name, page) in fills::pages(tag) {
        bus.publish(&FillView::new(page)).expect("the view is sent");
        all.insert(name.to_owned(), read(hub.fill_json()));
    }
    Value::Object(all)
}

#[test]
fn the_books_panels_match_the_hub() {
    let all: Map<String, Value> = LANGS.iter().map(|t| ((*t).to_owned(), views(t))).collect();
    let text = format!("{HEAD}{}", var("views", &Value::Object(all), true));
    fixture(FILE.to_owned(), &text);
}

/// The search finds the two copies about Friday alone, so a picture of it shows two rows.
#[test]
fn only_two_copies_hold_the_letters_that_the_book_types() {
    for tag in LANGS {
        let page = clips("many", tag, &[], &word("find", tag));
        assert_eq!((page.rows.len(), page.pages.count), (2, 1), "{tag}");
        assert_eq!(clips("many", tag, &[], "").pages.count, 3, "{tag}");
    }
}
