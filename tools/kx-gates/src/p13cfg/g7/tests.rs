//! Tests of `[g7]`.

use kx_theme::Themes;

use super::*;
use crate::config::load;
use crate::p13cfg::tests::{NAMES_QML, Spoil, every_key_read, refused};

/// Word prediction's rows, where the Email endings row opens the typed line's sub-page.
const PREDICT_PAGE: &str = include_str!("../../../../../crates/kx-mod-predict/settings-page.toml");
/// The typed line, whose field G7 types in.
const TYPED_QML: &str = include_str!("../../../../../crates/kx-ui/qml/SetTyped.qml");

#[test]
fn the_shipped_g7_loads_and_passes() {
    let c = load().expect("loads");
    assert_eq!(check(&c), Ok(()));
    assert_eq!((c.g7.base.as_str(), c.g7.lang.as_str()), ("en", "ar"));
}

#[test]
fn every_g7_key_is_read_and_a_missing_one_is_an_error_naming_it() {
    every_key_read::<G7>("g7");
}

#[test]
fn languages_that_are_no_codes_or_the_same_are_refused() {
    refused(&[
        (|c| c.g7.base.clear(), "g7.base"),
        (|c| c.g7.lang = "Arabic".into(), "g7.lang"),
        (|c| c.g7.lang = c.g7.base.clone(), "g7.base"),
    ]);
}

#[test]
fn a_word_or_keys_that_could_judge_nothing_are_refused() {
    refused(&[
        (|c| c.g7.word.clear(), "g7.word"),
        (|c| c.g7.word.insert(0, '\u{064E}'), "g7.word"),
        (|c| c.g7.word = "hello".into(), "g7.word"),
        (|c| c.g7.keys.clear(), "g7.keys"),
    ]);
}

#[test]
fn an_id_without_its_group_or_places_without_the_field_are_refused() {
    refused(&[
        (|c| c.g7.path.clear(), "g7.path"),
        (|c| c.g7.path[0] = "predict".into(), "g7.path"),
        (|c| c.g7.cancel = vec![".back".into()], "g7.cancel"),
        (|c| c.g7.places.push("settings.".into()), "g7.places"),
        (|c| c.g7.field = "field".into(), "g7.field"),
        (|c| c.g7.places.retain(|p| !p.contains("field")), "g7.field"),
        (|c| c.g7.places.push(c.g7.field.clone()), "g7.field"),
    ]);
}

#[test]
fn a_wait_of_nothing_or_past_the_mouse_guard_is_refused() {
    refused(&[
        (|c| c.g7.wait_ms = 0, "g7.wait_ms"),
        (|c| c.g7.key_ms = u64::MAX, "g7.key_ms"),
        (|c| c.g7.page_ms = 0, "g7.page_ms"),
        (|c| c.g7.wait_ms = c.mouse_guard.limit_ms, "g7 holds"),
    ]);
}

#[test]
fn an_ink_reading_that_could_see_nothing_or_everything_is_refused_naming_its_key_alone() {
    let ink = ["g7.inset_px", "g7.caret_px", "g7.ink_diff"];
    let cases: [Spoil; 4] = [
        (|c| c.g7.inset_px = 0, ink[0]),
        (|c| c.g7.caret_px = 0, ink[1]),
        (|c| c.g7.ink_diff = 0, ink[2]),
        (|c| c.g7.ink_diff = u8::MAX, ink[2]),
    ];
    refused(&cases);
    for (spoil, key) in cases {
        let mut c = load().expect("loads");
        spoil(&mut c);
        let e = check(&c).expect_err(key);
        let alone = ink.iter().filter(|&&k| k != key).all(|k| !e.contains(k));
        assert!(alone, "{key} alone: {e}");
    }
}

#[test]
fn the_field_start_is_the_edge_settings_aligns_its_field_to() {
    let set = |l: &&str| l.contains("horizontalAlignment: TextInput.");
    let align = TYPED_QML.lines().find(set);
    let align = align.and_then(|l| l.split("TextInput.Align").nth(1));
    let side = match align.map(str::trim) {
        Some("Left") => Side::Left,
        Some("Right") => Side::Right,
        other => panic!("SetTyped.qml's field aligns {other:?}, by hand to one side"),
    };
    assert_eq!(load().expect("loads").g7.field_start, side);
}

#[test]
fn the_caret_run_is_wider_than_the_themes_caret() {
    let shape = Themes::shipped().expect("themes").shape;
    let caret = shape.settings.lists.field_px[4];
    let token = TYPED_QML.contains("width: ln.l.field_px[4]");
    assert!(token, "the caret's width is that token");
    let most = load().expect("loads").g7.caret_px;
    assert!(f64::from(caret) < f64::from(most), "{caret} against {most}");
}

#[test]
fn no_page_to_look_on_or_a_next_without_its_group_is_refused() {
    refused(&[
        (|c| c.g7.pages = 0, "g7.pages"),
        (|c| c.g7.next = "next".into(), "g7.next"),
    ]);
}

/// How much longer the run is counted with `spoil` applied.
fn longer(spoil: fn(&mut GatesConfig)) -> u64 {
    let c = load().expect("loads");
    let mut l = c.clone();
    spoil(&mut l);
    g7_ms(&l) - g7_ms(&c)
}

#[test]
fn the_run_counts_each_wait_as_the_plan_takes_it() {
    let c = load().expect("loads");
    let (g, visits) = (&c.g7, TYPES.len());
    let turns = g.pages - 1;
    // Per visit: Settings opening and reading its way, the field showing and going; per part, each page turned, the
    // last page's wait and its press's; and the word held once.
    let waits = visits * (4 + g.path.len() * (turns + 2)) + 1;
    assert_eq!(longer(|c| c.g7.wait_ms += 1), times(waits, 1));
    let parts = visits * g.path.len();
    assert_eq!(longer(|c| c.g7.page_ms += 1), times(parts * turns, 1));
    assert_eq!(longer(|c| c.settings_look.wait_ms += 1), times(visits, 1));
    assert_eq!(longer(|c| c.g8.layout_wait_ms += 1), times(SWITCHES, 1));
    assert_eq!(longer(|c| c.g7.keys.push(Move::End)), g.key_ms);
    let page = total(&[g.page_ms, g.wait_ms]);
    assert_eq!(longer(|c| c.g7.pages += 1), times(parts, page));
}

/// True when some start of `id` up to a dot is a group kx-ui's `SetNames.qml` names.
fn grouped_in_kx_ui(id: &str) -> bool {
    let cuts = id.match_indices(ID_JOIN).map(|(at, _)| &id[..at]);
    cuts.into_iter()
        .any(|group| NAMES_QML.contains(&format!("\"{group}\"")))
}

/// The sub-page the predict row `key` opens, as its page file says.
fn opens(key: &str) -> Option<String> {
    let page: toml::Table = PREDICT_PAGE.parse().expect("parses");
    let rows = page["rows"].as_array().expect("rows");
    let row = rows.iter().find(|r| r["key"].as_str() == Some(key))?;
    row.get("opens")?.as_str().map(str::to_owned)
}

/// What follows `head` in each of `ids` that starts with it.
fn parts<'a>(ids: impl Iterator<Item = &'a String>, head: &str) -> Vec<&'a str> {
    ids.filter_map(|id| id.strip_prefix(head)).collect()
}

#[test]
fn every_g7_id_is_one_kx_uis_settings_window_carries() {
    let g = load().expect("loads").g7;
    let all = g.path.iter().chain(&g.cancel).chain(&g.places);
    for id in all.chain([&g.next]) {
        assert!(grouped_in_kx_ui(id), "{id}");
    }
    assert!(!grouped_in_kx_ui("nowhere.part"), "the check can fail");
    let rows = parts(g.path.iter(), "settings.row.predict.");
    let row = rows.first().expect("the path opens a row");
    let sub = g.field.strip_prefix("settings.field.");
    assert_eq!(opens(row).as_deref(), sub);
    let footer = g.path.iter().chain(&g.cancel).chain([&g.next]);
    let footer = parts(footer, "settings.foot.");
    assert!(footer.contains(&"next"), "the pager's next");
    for id in footer {
        let named = format!("{id}: \"{id}\"");
        assert!(NAMES_QML.contains(&named), "{id} is a footer part");
    }
}
