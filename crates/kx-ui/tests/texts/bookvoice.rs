//! The dictation bar and the Voice panel that the book's pictures show (`qmltest/fixtures/bookvoice.js`), as the hub writes
//! them in each language: the copy that is filmed makes the same pages by the same file (`apps/keyxtend/src/posed/voice`)
//! with the picture tool's own made-up words, so that tool takes its marks from the same rows.

#[path = "../../../../apps/keyxtend/src/posed/voice/sheets.rs"]
mod sheets;

use crate::now::NOW_MS;
use crate::qml::{HEAD, LANGS, fixture, hub, on_windows, var};
use kx_module_api::Bus;
use kx_module_api::ports::{LocalTime, VoicePage, VoiceView};
use kx_test_support::host::FakeCore;
use kx_test_support::paths::native;
use kx_ui::UiSettings;
use serde_json::{Map, Value};
use sheets::Words;
use std::collections::BTreeMap;
use std::sync::Arc;
use toml::Table;

/// The fixture's file name.
pub const FILE: &str = "bookvoice.js";
/// The made-up words with the zooms and the first scenes, and the other scenes.
const MADE: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots-voice.toml");
const MORE: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots-voice-pages.toml");

/// The tables that the tool's file `text` holds under `key`.
fn tables(text: &str, key: &str) -> Vec<Table> {
    let mut all: Table = text.parse().expect("the tool's table");
    let own = all.remove(key).expect(key);
    own.try_into().expect("tables")
}

/// Each page of the panel that a scene tells of, with the rows that a page of a list has in its zoom.
fn pages() -> BTreeMap<String, u8> {
    let usual = UiSettings::from_defaults().expect("the defaults").page_rows;
    let zooms = tables(MADE, "zoom");
    let rows = |zoom: &toml::Value| {
        let zoom = zooms.iter().find(|z| z["name"] == *zoom).expect("a zoom");
        let own = zoom["own"].get("ui").and_then(|ui| ui.get("page_rows"));
        let own = own.map(|n| n.as_integer().expect("a number"));
        own.map_or_else(|| u8::try_from(usual), u8::try_from)
            .expect("rows")
    };
    let mut all = BTreeMap::new();
    for scene in [MADE, MORE].iter().flat_map(|text| tables(text, "scene")) {
        let steps = scene["steps"].as_array().expect("steps").iter();
        for name in steps.filter_map(|s| s.get("tell")?.get("voice")?.as_str()) {
            let held = rows(&scene["zoom"]);
            let before = all.insert(name.to_owned(), held);
            assert!(before.is_none_or(|b| b == held), "{name}: in two zooms");
        }
    }
    all
}

/// What the pictures in language `tag` say.
fn words(tag: &str) -> Words {
    let all: Table = MADE.parse().expect("the tool's table");
    let own = all["said"][tag].as_table().expect("a language");
    let text = |key: &str| own[key].as_str().expect("a text").to_owned();
    Words {
        iso: tag.to_owned(),
        name: text("name"),
        said: text("said"),
        later: text("later"),
        card: text("card"),
        folder: text("folder"),
    }
}

/// The page `shows` of `pages` in language `tag`.
fn page(tag: &str, shows: &str, pages: &BTreeMap<String, u8>) -> VoicePage {
    let now = LocalTime::at(NOW_MS, 0).expect("a time");
    let page = sheets::page(shows, &words(tag), pages[shows], now, native);
    page.unwrap_or_else(|| panic!("no page {shows} in {tag}"))
}

/// Every page in language `tag` as the panel reads it, by name.
fn views(tag: &str) -> Value {
    let (hub, _host) = hub(tag);
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let _heard = hub.listen(&bus).expect("the hub listens");
    let (pages, folder, mut all) = (pages(), words(tag).folder, Map::new());
    for name in pages.keys() {
        let view = VoiceView::new(page(tag, name, &pages));
        bus.publish(&view).expect("the view is sent");
        let json = on_windows(&hub.voice_json(), &folder);
        let read = serde_json::from_str(&json).expect("panel JSON");
        all.insert(name.clone(), read);
    }
    Value::Object(all)
}

#[test]
fn the_books_dictation_pages_match_the_hub() {
    let all: Map<String, Value> = LANGS.iter().map(|t| ((*t).to_owned(), views(t))).collect();
    let text = format!("{HEAD}{}", var("views", &Value::Object(all), true));
    fixture(FILE.to_owned(), &text);
}

/// What a picture says of its page: the second row of the models is ticked, and so is the kept text that the bar typed.
#[test]
fn the_pages_show_what_the_books_lists_ask_for() {
    use kx_module_api::ports::VoiceSheet;
    let pages = pages();
    for tag in LANGS {
        let sheet = |shows| page(tag, shows, &pages).panel.expect("a panel").sheet;
        for shows in ["models", "file"] {
            let VoiceSheet::Models(models) = sheet(shows) else {
                panic!("{tag}: no models");
            };
            let ticked: Vec<_> = models.rows.iter().map(|r| r.tick).collect();
            assert_eq!(ticked, [false, true, false, false], "{tag} {shows}");
        }
        let VoiceSheet::History(kept) = sheet("history") else {
            panic!("{tag}: no texts");
        };
        assert_eq!(kept.rows.len(), 2, "{tag}");
        let last = kept.rows.last().expect("a text");
        assert_eq!(last.text.expose().as_str(), words(tag).said, "{tag}");
        assert!(last.tick.is_some(), "{tag}: the last one is ticked");
    }
}
