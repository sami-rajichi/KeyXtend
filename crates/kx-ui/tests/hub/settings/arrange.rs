//! Arrange shortcuts (edge 10): tiles in the saved order, the theme's grid a page, unknown and unlisted
//! ids left off; a click ticks and numbers, a second unticks and renumbers, ticks keep their order across pages; Clear
//! and Save order dim with no ticks, and Save writes the ticked first, each page keeping its count.

use super::{SetRig, id, one, quiet};
use kx_ui::Request;
use kx_ui::settings_acts as acts;
use serde_json::{Value as Json, json};
use toml::Value;

/// The keyboard owner and its shortcut pages' key.
const OWNER: &str = "keyboard";
const KEY: &str = "shortcut_pages";

/// `pages` as the TOML value `shortcut_pages` holds.
fn pages(pages: &[&[&str]]) -> Value {
    Value::try_from(pages.iter().map(|p| p.to_vec()).collect::<Vec<_>>()).unwrap()
}

/// The window on Arrange shortcuts, the face knowing `known` and the keyboard saving `saved`.
fn arrange(known: &[&str], saved: &[&[&str]]) -> SetRig {
    let rig = SetRig::new();
    rig.face.set_known(known);
    rig.desk.set(id(OWNER), KEY, pages(saved));
    rig.go(OWNER);
    assert!(rig.act(acts::OPEN, OWNER, KEY, 0));
    rig
}

/// The Arrange view now.
fn view(rig: &SetRig) -> Json {
    rig.view()["arrange"].clone()
}

/// The ids of the tiles shown, in order.
fn tiles(rig: &SetRig) -> Vec<String> {
    let v = view(rig);
    let tiles = v["tiles"].as_array().unwrap().iter();
    tiles
        .map(|t| t["id"].as_str().unwrap().to_owned())
        .collect()
}

/// The number on tile `at` of the page shown.
fn number(rig: &SetRig, at: usize) -> Json {
    view(rig)["tiles"][at]["number"].clone()
}

/// Ids `a`, `b`, … as many as `n`, which the fake face knows.
fn many(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("f{}", i + 1)).collect()
}

#[test]
fn the_tiles_follow_the_saved_order_skip_unknown_ids_and_carry_names_and_icons() {
    let rig = arrange(
        &["copy", "paste", "cut", "undo"],
        &[&["copy", "paste", "nope"], &["cut"]],
    );
    assert_eq!(
        tiles(&rig),
        ["copy", "paste", "cut"],
        "undo, on no page, stays off"
    );
    let v = view(&rig);
    let copy = &v["tiles"][0];
    assert_eq!(
        (&copy["name"], &copy["icon"]),
        (&json!("Copy"), &json!("shortcuts.copy"))
    );
    assert_eq!(
        (&copy["number"], &copy["label"]),
        (&Json::Null, &json!("Copy"))
    );
    assert_eq!(rig.view()["pages"], 1);
    assert!(
        v["line"]
            .as_str()
            .unwrap()
            .starts_with("Click your favourite shortcuts")
    );
    assert_eq!(v["saved"], false);
}

#[test]
fn a_click_ticks_and_numbers_and_a_second_unticks_and_renumbers() {
    let rig = arrange(&["copy", "paste", "cut"], &[&["copy", "paste", "cut"]]);
    for tile in ["cut", "copy", "paste"] {
        assert!(rig.act(acts::TILE, OWNER, tile, 0));
    }
    assert_eq!(
        [number(&rig, 0), number(&rig, 1), number(&rig, 2)],
        [json!(2), json!(3), json!(1)]
    );
    assert_eq!(view(&rig)["tiles"][2]["label"], "Cut 1");
    assert!(rig.act(acts::TILE, OWNER, "cut", 0));
    assert_eq!(
        [number(&rig, 0), number(&rig, 1), number(&rig, 2)],
        [json!(1), json!(2), Json::Null]
    );
    assert!(!rig.act(acts::TILE, OWNER, "nope", 0), "no such tile");
}

#[test]
fn save_and_clear_dim_with_no_ticks_and_save_counts_them() {
    let rig = arrange(&["copy", "paste"], &[&["copy", "paste"]]);
    let foot = |rig: &SetRig| (view(rig)["clear"].clone(), view(rig)["save"].clone());
    assert_eq!(
        foot(&rig),
        (
            json!({ "name": "Clear", "on": false }),
            json!({ "name": "Save order (0)", "on": false })
        )
    );
    assert!(!rig.act(acts::SAVE, OWNER, KEY, 0), "nothing to save");
    assert!(!rig.act(acts::CLEAR, OWNER, KEY, 0), "nothing to clear");
    rig.act(acts::TILE, OWNER, "paste", 0);
    assert_eq!(
        foot(&rig),
        (
            json!({ "name": "Clear", "on": true }),
            json!({ "name": "Save order (1)", "on": true })
        )
    );
    assert!(rig.act(acts::CLEAR, OWNER, KEY, 0));
    assert_eq!(number(&rig, 1), Json::Null);
    assert!(rig.sent().is_empty(), "Clear writes nothing");
}

#[test]
fn ticks_made_on_two_pages_keep_their_order() {
    let per = kx_theme::Themes::shipped()
        .unwrap()
        .shape
        .settings
        .tiles
        .per_page();
    let known = many(per + 2);
    let known: Vec<&str> = known.iter().map(String::as_str).collect();
    let rig = arrange(&known, &[&known[..per], &known[per..]]);
    assert_eq!(rig.view()["pages"], 2);
    rig.act(acts::TILE, OWNER, "f3", 0);
    assert!(rig.act(acts::PAGE, "", "", 1));
    assert_eq!(tiles(&rig), known[per..], "a full page, then the rest");
    let last = known[per + 1];
    rig.act(acts::TILE, OWNER, last, 0);
    assert_eq!(number(&rig, 1), 2);
    assert!(rig.act(acts::PAGE, "", "", -1));
    assert_eq!(number(&rig, 2), 1, "page 1's tick keeps its number");
}

#[test]
fn save_writes_the_ticked_first_keeping_each_page_s_room_and_shows_it_at_once() {
    let rig = arrange(
        &["a1", "b1", "c1", "d1", "e1"],
        &[&["a1", "b1", "c1"], &["d1", "e1"]],
    );
    rig.act(acts::TILE, OWNER, "e1", 0);
    rig.act(acts::TILE, OWNER, "b1", 0);
    assert!(rig.act(acts::SAVE, OWNER, KEY, 0));
    let v = view(&rig);
    assert_eq!(v["saved"], true);
    assert_eq!(v["line"], "Saved; the keyboard shows the new order.");
    assert_eq!(v["save"]["on"], false, "the ticks go");
    assert_eq!(
        tiles(&rig),
        ["e1", "b1", "a1", "c1", "d1"],
        "the new order shows at once"
    );
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let want = one(KEY, pages(&[&["e1", "b1", "a1"], &["c1", "d1"]]));
    assert_eq!(
        rig.sent(),
        [Request::SetValues {
            owner: id(OWNER),
            values: want
        }]
    );
    rig.act(acts::TILE, OWNER, "a1", 0);
    assert_eq!(view(&rig)["saved"], false, "a new tick hides the status");
}

#[test]
fn a_known_shortcut_no_page_lists_gets_no_tile_and_save_leaves_it_off() {
    let rig = arrange(&["a1", "z9", "b1", "y8", "c1"], &[&["a1", "b1"], &["c1"]]);
    assert_eq!(tiles(&rig), ["a1", "b1", "c1"], "hidden stays hidden");
    rig.act(acts::TILE, OWNER, "c1", 0);
    assert!(rig.act(acts::SAVE, OWNER, KEY, 0));
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let want = pages(&[&["c1", "a1"], &["b1"]]);
    assert_eq!(
        rig.sent(),
        [Request::SetValues {
            owner: id(OWNER),
            values: one(KEY, want)
        }],
        "each page keeps its count"
    );
}

#[test]
fn a_section_from_a_newer_version_shows_its_tiles_read_only() {
    let rig = arrange(&["copy", "paste"], &[&["copy", "paste"]]);
    rig.act(acts::TILE, OWNER, "paste", 0);
    rig.desk.newer(id(OWNER));
    assert_eq!(rig.view()["readOnly"], true);
    let v = view(&rig);
    assert_eq!(
        (&v["clear"]["on"], &v["save"]["on"]),
        (&json!(false), &json!(false))
    );
    assert!(!rig.act(acts::TILE, OWNER, "copy", 0), "plan edge 4");
    assert!(!rig.act(acts::CLEAR, OWNER, KEY, 0));
    assert!(!rig.act(acts::SAVE, OWNER, KEY, 0));
    rig.pass(quiet());
    rig.rig.hub.settings_close();
    assert!(rig.sent().is_empty());
}

#[test]
fn leaving_the_page_drops_the_ticks() {
    let rig = arrange(&["copy", "paste"], &[&["copy", "paste"]]);
    rig.act(acts::TILE, OWNER, "paste", 0);
    assert!(rig.act(acts::BACK, "", "", 0));
    assert!(rig.act(acts::OPEN, OWNER, KEY, 0));
    assert_eq!(view(&rig)["save"]["on"], false);
    assert_eq!(number(&rig, 1), Json::Null);
}

#[test]
fn no_other_page_draws_arrange() {
    let rig = SetRig::new();
    rig.go(OWNER);
    assert_eq!(rig.view()["arrange"], Json::Null);
    assert!(
        !rig.act(acts::TILE, OWNER, "copy", 0),
        "no tile off the page"
    );
}
