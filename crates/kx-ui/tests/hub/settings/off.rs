//! A row that is not live says why, in its language: the switch above it that is off, by its name, or, for a button
//! that asks its feature's module, the feature that does not run.

use super::{SetRig, en, id};
use kx_module_api::page::Section;
use kx_module_api::ports::{Feature, FeatureState};
use kx_ui::i18n::keys::{MODULE, SET_UNDER};
use kx_ui::{I18n, Mode, settings_acts as acts};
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

/// The buttons that ask a feature's module, each with the module.
const ASKING: [(&str, &str); 4] = [
    ("voice_panel", "voice"),
    ("snip_panel", "snip"),
    ("backup", "vault"),
    ("look_now", "news"),
];

/// Names a feature by its words.
type Words = fn(&I18n, &str) -> String;

#[test]
fn a_button_whose_feature_does_not_run_names_it_and_does_nothing() {
    let rig = SetRig::new();
    rig.rig.hub.keep_mode(Mode::Away);
    let t = en();
    let off: Words = I18n::set_waits_off;
    let waits: Words = I18n::set_waits;
    for (key, owner) in ASKING {
        rig.find(key);
        let module = id(owner);
        for (state, words) in [
            (FeatureState::Off, off),
            (FeatureState::Failed, waits),
            (FeatureState::KeptOff, waits),
            (FeatureState::Blocked, waits),
            (FeatureState::Waits(id("keyboard")), waits),
        ] {
            rig.desk.post(vec![Feature { id: module, state }]);
            let row = rig.row(key);
            let why = words(&t, &t.name_of(MODULE, owner));
            assert_eq!(row["live"], false, "{key}: {state:?}");
            assert_eq!(row["reason"], why, "{key}: {state:?}");
            rig.rig.wakes();
            assert!(!rig.act(acts::PRESS, owner, key, 0), "{key}: {state:?}");
            assert!(rig.rig.wakes().is_empty(), "{key}: no keyboard shown");
        }
        let state = FeatureState::On;
        rig.desk.post(vec![Feature { id: module, state }]);
        let row = rig.row(key);
        assert_eq!((&row["live"], &row["reason"]), (&true.into(), &Json::Null));
    }
    assert!(rig.sent().is_empty(), "no write");
}

/// The page may be older than the feature's stop: a press then draws it again, so the words come.
#[test]
fn a_press_after_the_feature_stopped_unseen_draws_the_row_again() {
    let rig = SetRig::new();
    rig.find("look_now");
    rig.woken();
    let (id, state) = (id("news"), FeatureState::Failed);
    rig.desk.post(vec![Feature { id, state }]);
    assert!(!rig.act(acts::PRESS, "news", "look_now", 0));
    assert_eq!(rig.woken(), 1);
    assert_eq!(rig.row("look_now")["live"], false);
}

/// Reset size writes a setting, which needs no running module, and the kernel's buttons ask no feature.
#[test]
fn a_button_that_writes_stays_live_while_its_feature_is_off() {
    let rig = SetRig::new();
    let (keyboard, state) = (id("keyboard"), FeatureState::Off);
    rig.desk.post(vec![Feature {
        id: keyboard,
        state,
    }]);
    for key in ["reset_size", "settings_folder", "quit"] {
        assert_eq!(rig.find(key)["live"], true, "{key}");
    }
}
