//! A row that is not live says why: the switch above it that is off, by its name, in the row's language.

use super::{SetRig, en, id};
use kx_module_api::page::Section;
use kx_ui::i18n::keys::SET_UNDER;
use serde_json::Value as Json;
use toml::Value;

/// The reason a row not live gives: the note naming switch `key` of `section`.
fn names(section: Section, key: &str) -> Json {
    let t = en();
    Json::String(t.set_about(SET_UNDER, &t.set_name(section, key)))
}

#[test]
fn a_row_not_live_names_the_switch_that_turns_it_on() {
    let rig = SetRig::new();
    rig.desk.set(id("predict"), "on", Value::Boolean(false));
    let learn = rig.find("learn");
    assert_eq!(learn["live"], false);
    assert_eq!(learn["reason"], names(Section::Predict, "on"));
    assert_eq!(rig.row("on")["reason"], Json::Null, "a live row gives none");
}

#[test]
fn the_farthest_switch_off_is_named() {
    let rig = SetRig::new();
    let sel = id("selection");
    rig.desk.set(sel, "on", Value::Boolean(true));
    rig.desk.set(sel, "caret_paste", Value::Boolean(false));
    let below = names(Section::Selection, "caret_paste");
    assert_eq!(rig.find("caret_s")["reason"], below);
    rig.desk.set(sel, "on", Value::Boolean(false));
    let top = names(Section::Selection, "on");
    assert_eq!(
        rig.find("caret_s")["reason"],
        top,
        "the one to turn on first"
    );
}
