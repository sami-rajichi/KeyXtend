//! Rows that grow (ADR-0119): the window measures every row of the list that shows and says which need more slots than one
//! for their words; the hub pages by these slots, and each such row says how many it takes and whether its control goes
//! under its words.

use super::SetRig;
use super::fit::{pages, twelve};
use kx_ui::settings_acts as acts;
use serde_json::{Value as Json, json};

/// Row `key` of the made-up owner with `slots`, its control `under` its words, as the window says it.
fn need(key: &str, slots: usize, under: bool) -> Json {
    json!({ "owner": "twelve", "key": key, "slots": slots, "under": under })
}

/// The window says that `rows` need more; whether that is new.
fn grow(rig: &SetRig, rows: &[Json]) -> bool {
    rig.rig.hub.settings_grow(&json!(rows).to_string())
}

/// The rows the window measures, by their keys.
fn listed(rig: &SetRig) -> Vec<String> {
    let rows: Vec<Json> = serde_json::from_str(&rig.rig.hub.settings_rows()).unwrap();
    let keys = rows.iter().map(|r| r["key"].as_str().unwrap().to_owned());
    keys.collect()
}

#[test]
fn a_row_that_needs_more_slots_takes_them_from_its_page_and_says_so() {
    let rig = twelve();
    rig.go("look");
    rig.woken();
    assert!(grow(&rig, &[need("r1", 2, true), need("r6", 3, false)]));
    assert_eq!(rig.woken(), 0, "the window reads the view itself");
    let all = pages(&rig, "look");
    let sizes: Vec<usize> = all.iter().map(Vec::len).collect();
    assert_eq!(sizes, [4, 3, 5], "2 and 3 of the 5 slots: {all:?}");
    rig.go("look");
    let row = |key: &str| {
        let row = rig.row(key);
        (row["slots"].as_u64(), row["under"].as_bool())
    };
    assert_eq!(row("r1"), (Some(2), Some(true)));
    assert_eq!(row("r0"), (Some(1), None), "only a row that says so");
    assert!(rig.act(acts::PAGE, "", "", 1));
    assert_eq!(row("r6"), (Some(3), None));
}

#[test]
fn the_same_needs_again_or_none_that_reads_change_nothing() {
    let rig = twelve();
    let needs = [need("r0", 2, true)];
    assert!(grow(&rig, &needs) && !grow(&rig, &needs));
    let before = rig.view();
    for bad in ["", "null", "[1]", "[{\"owner\": \"twelve\"}]"] {
        assert!(!rig.rig.hub.settings_grow(bad), "{bad:?}");
    }
    assert_eq!(rig.view(), before);
    assert!(grow(&rig, &[]), "none needs more");
    assert_eq!(rig.view()["rows"].as_array().unwrap().len(), 5);
}

#[test]
fn the_window_measures_every_row_of_the_list_whatever_page_shows() {
    let rig = twelve();
    rig.go("look");
    let all: Vec<String> = pages(&rig, "look").concat();
    assert_eq!(listed(&rig), all);
    let rig = SetRig::new();
    rig.go("keyboard");
    assert_eq!(listed(&rig), pages(&rig, "keyboard").concat());
    assert!(rig.act(acts::OPEN, "keyboard", "side", 0));
    assert_eq!(listed(&rig), [""; 0], "a sub-page that draws its own parts");
}

#[test]
fn the_about_page_measures_its_rows_too() {
    let rig = SetRig::new();
    rig.go("system");
    assert!(rig.act(acts::OPEN, "kernel", "about", 0));
    let rows = listed(&rig);
    assert!(rows.contains(&"licence".to_owned()), "{rows:?}");
}
