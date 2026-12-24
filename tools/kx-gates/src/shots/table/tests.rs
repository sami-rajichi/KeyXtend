//! Tests of the table: the shipped one reads and passes, holds what the book asked for, and a wrong entry is refused.

use kx_theme::Themes;

use super::*;
use crate::cfgfile::SHOTS;
use crate::cfgload::add_scenes;

mod book;
mod slips;

use slips::SLIPS;

/// The shipped table and the scenes of its chapters.
fn texts() -> [String; SHOTS.len()] {
    SHOTS.map(|(_, text)| text.to_string())
}

/// The table in the first of `texts` with the scenes of the others.
fn read(texts: &[String]) -> Result<Shots, String> {
    let mut tables = texts.iter().map(|t| t.parse().expect("TOML"));
    let mut all: toml::Table = tables.next().expect("a table");
    for scenes in tables {
        add_scenes(&mut all, "a chapter", scenes).expect("scenes");
    }
    all.remove("shots")
        .expect("[shots]")
        .try_into()
        .map_err(|e: toml::de::Error| e.to_string())
}

/// The shipped table, for the tests of the other parts too.
pub fn shipped() -> Shots {
    read(&texts()).expect("the shipped table reads")
}

/// The themes the product ships.
fn themes() -> Themes {
    Themes::shipped().expect("the themes")
}

/// The shipped table with `from` replaced by `to`, read and checked.
fn with(from: &str, to: &str) -> Result<(), String> {
    let mut texts = texts();
    let text = texts.iter_mut().find(|t| t.contains(from));
    let text = text.unwrap_or_else(|| panic!("the shipped table holds {from:?}"));
    *text = text.replacen(from, to, 1);
    read(&texts)?.check(&themes())
}

#[test]
fn the_shipped_table_passes_and_holds_the_books_languages_and_looks() {
    let s = shipped();
    assert_eq!(s.check(&themes()), Ok(()));
    let of = |list: Vec<&str>| list.join(" ");
    assert_eq!(
        of(s.lang.iter().map(|l| l.name.as_str()).collect()),
        "en fr ar"
    );
    assert_eq!(
        of(s.look.iter().map(|l| l.name.as_str()).collect()),
        "day evening"
    );
}

#[test]
fn a_scene_names_each_part_of_the_app_once_and_the_badge() {
    let s = shipped();
    let spots = s.scene[0].app_spots();
    assert_eq!(
        spots.len(),
        5,
        "the keyboard, two keys, the block and the badge: {spots:?}"
    );
    assert!(spots.contains(&Spot::Keyboard));
    let menu = s.scene.iter().find(|s| s.name == "menu").expect("a scene");
    assert_eq!(
        menu.app_spots().into_iter().collect::<Vec<_>>(),
        [Spot::Badge]
    );
    assert_eq!(menu.keys().collect::<Vec<_>>(), ["rclick"]);
}

#[test]
fn a_pointer_may_rest_where_no_scene_may_click() {
    let go = "{ go = { to = { part = \"settings.row.predict.domains\" }, at";
    let on = |id| go.replace("predict.domains", id);
    assert_eq!(with(go, &on("kernel.sign_in")), Ok(()));
    let click = on("kernel.sign_in").replace("{ go", "{ click");
    let why = with(go, &click).expect_err("a click");
    assert!(why.contains("outside the test build"), "{why}");
}

#[test]
fn a_wrong_entry_is_refused_with_its_place() {
    for (from, to, why) in SLIPS {
        let got = with(from, to).expect_err(to);
        assert!(got.contains(why), "{to}: {got}");
    }
}

#[test]
fn only_three_scenes_change_a_value_or_tick_something_in_settings() {
    let s = shipped();
    let changes = s.scene.iter().filter(|s| s.changes());
    let names: Vec<_> = changes.map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        ["settings-rows", "shortcuts-arrange", "settings-volume"]
    );
}

#[test]
fn the_volume_in_the_book_is_the_one_of_a_new_copy() {
    let text = include_str!("../../../../../crates/kx-ui/defaults.toml");
    let page = include_str!("../../../../../crates/kx-ui/settings-page.toml");
    let volume = "sound_volume";
    let new: toml::Table = text.parse().expect("TOML");
    let page: toml::Table = page.parse().expect("TOML");
    let rows = page["rows"].as_array().expect("rows");
    let row = rows.iter().find(|r| r["key"].as_str() == Some(volume));
    let step = row.expect("the row")["step"].as_integer().expect("a step");
    let s = shipped();
    assert_eq!(s.app.settings["ui"][volume].as_integer(), Some(0));
    let mut scenes = s.scene.iter();
    let scene = scenes
        .find(|s| s.name == "settings-volume")
        .expect("a scene");
    let again = scene.steps.iter().filter_map(|step| match step {
        Step::Again(times) => Some(i64::from(*times) + 1),
        _ => None,
    });
    let clicks: Vec<_> = again.collect();
    assert_eq!(
        clicks.iter().map(|n| n * step).collect::<Vec<_>>(),
        vec![new[volume].as_integer().expect("a number"); 2],
        "up and down again"
    );
}

#[test]
fn an_unknown_word_is_refused() {
    let got = with("fade = 7", "fade = 7\nfades = 3").expect_err("unknown");
    assert!(got.contains("fades"), "{got}");
}
