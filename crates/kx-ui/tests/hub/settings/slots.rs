//! Pages fill by slots: the theme cards take the cards' span of `[ui] page_rows` with no head,
//! the language key's designs their head's slot and the span, any other row one; a row taller than a page gets a page
//! alone, never cut or dropped. Each row says its slots and whether it has a head, so the window only reads them.

use super::{SetRig, id, one, real, sane};
use kx_module_api::page::Page;
use kx_module_api::ports::{OwnerSection, SectionState};
use kx_ui::settings_acts as acts;
use serde_json::Value as Json;
use std::sync::Arc;
use toml::Value;

/// A made-up owner with a switch before the language key's designs and one after.
const AROUND: &str = "[[rows]]\nkey = \"before\"\nkind = \"switch\"\nsection = \"languages\"\norder = 5\n\n\
                      [[rows]]\nkey = \"after\"\nkind = \"switch\"\nsection = \"languages\"\norder = 20\n";

/// The slots the cards take, from the token the window draws them with.
fn span() -> usize {
    let span = kx_theme::Themes::shipped()
        .unwrap()
        .shape
        .settings
        .cards
        .span;
    usize::from(span)
}

/// The row keys of the page shown.
fn keys(view: &Json) -> Vec<String> {
    let rows = view["rows"].as_array().unwrap();
    rows.iter()
        .map(|r| r["key"].as_str().unwrap().to_owned())
        .collect()
}

/// Each page of section `name` by its row keys, turning from the first to the last, with the first page's view.
fn pages(rig: &SetRig, name: &str) -> (Vec<Vec<String>>, Json) {
    rig.go(name);
    let first = rig.view();
    let mut out = vec![keys(&first)];
    while rig.act(acts::PAGE, "", "", 1) {
        out.push(keys(&rig.view()));
    }
    (out, first)
}

/// The window over every real owner and `AROUND`, at `rows` slots a page.
fn around(rows: usize) -> SetRig {
    let mut owners = real();
    let mut values = one("before", Value::Boolean(true));
    values.insert("after".into(), Value::Boolean(true));
    owners.push(OwnerSection {
        owner: id("around"),
        page: Some(Arc::new(Page::parse(AROUND).unwrap())),
        values: values.clone(),
        defaults: values,
        state: SectionState::Editable,
        offers: Arc::default(),
    });
    let rule = sane(&owners);
    let mut rig = SetRig::over(owners, rule);
    rig.per(rows);
    rig
}

#[test]
fn the_look_page_fills_its_cards_span_and_the_mode_row() {
    let mut rig = SetRig::new();
    rig.per(span() + 1);
    let (pages, first) = pages(&rig, "look");
    assert_eq!(pages, [["theme", "mode"]]);
    assert_eq!(
        (first["pages"].as_u64(), first["page"].as_u64()),
        (Some(1), Some(0))
    );
}

/// Row `key`'s slots and whether it has a head, as the view says them.
fn shape(rig: &SetRig, key: &str) -> (Option<u64>, Option<bool>) {
    let row = rig.row(key);
    (row["slots"].as_u64(), row["head"].as_bool())
}

#[test]
fn each_row_says_its_slots_and_whether_it_has_a_head() {
    let rig = SetRig::new();
    let span = u64::try_from(span()).unwrap();
    rig.go("look");
    assert_eq!(shape(&rig, "theme"), (Some(span), Some(false)), "theme");
    assert_eq!(shape(&rig, "mode"), (Some(1), Some(true)), "mode");
    rig.go("languages");
    let keys = shape(&rig, "lang_key");
    assert_eq!(keys, (Some(1 + span), Some(true)), "lang_key");
}

#[test]
fn the_cards_get_a_page_alone_when_they_fill_more_than_one() {
    for rows in [span(), 1] {
        let mut rig = SetRig::new();
        rig.per(rows);
        let (pages, first) = pages(&rig, "look");
        assert_eq!(pages, [vec!["theme"], vec!["mode"]], "{rows} slots a page");
        assert_eq!(first["pages"], 2, "{rows}");
        assert_eq!(first["pageText"], "1 of 2", "{rows}");
        assert!(
            !rig.act(acts::PAGE, "", "", 1),
            "{rows}: no page after the last"
        );
        assert_eq!(rig.view()["pageText"], "2 of 2", "{rows}");
    }
}

#[test]
fn rows_round_the_language_keys_fill_pages_by_slots() {
    let fits = 1 + (1 + span());
    let cases: [(usize, &[&[&str]]); 3] = [
        (fits, &[&["before", "lang_key"], &["after"]]),
        (span(), &[&["before"], &["lang_key"], &["after"]]),
        (1, &[&["before"], &["lang_key"], &["after"]]),
    ];
    for (rows, want) in cases {
        let (pages, first) = pages(&around(rows), "languages");
        assert_eq!(pages, want, "{rows} slots a page");
        let count = want.len();
        assert_eq!(first["pageText"], format!("1 of {count}"), "{rows}");
    }
}

#[test]
fn a_page_shown_past_the_new_last_page_moves_back_within_them() {
    let mut rig = SetRig::new();
    rig.per(1);
    rig.go("look");
    assert!(rig.act(acts::PAGE, "", "", 1));
    rig.per(span() + 1);
    let view = rig.view();
    assert_eq!(
        (view["page"].as_u64(), view["pages"].as_u64()),
        (Some(0), Some(1))
    );
    assert_eq!(keys(&view), ["theme", "mode"]);
}
