//! Tests of `p13cfg`.

use kx_mod_keyboard::Role;

use super::*;
use crate::board;
use crate::cfgfile::{OWN, P13_FILE};
use crate::config::load;
use crate::uilook;

/// The shipped file, whose every key the tests remove in turn.
const SHIPPED: &str = include_str!("../../kx-gates-p13.toml");
/// kx-ui's names of the Settings window's parts, whose ids the gates use.
pub(super) const NAMES_QML: &str = include_str!("../../../../crates/kx-ui/qml/SetNames.qml");
/// kx-ui's `[ui]` rows, which name the theme row's section.
const UI_PAGE: &str = include_str!("../../../../crates/kx-ui/settings-page.toml");
/// The sections this file holds.
const SECTIONS: [&str; 3] = ["g7", "g8_lang", "settings_look"];

/// A setting spoiled, and the key its error must name.
pub(super) type Spoil = (fn(&mut GatesConfig), &'static str);

/// Runs each spoil on a fresh copy of the shipped settings and checks its error names its key.
pub(super) fn refused(spoils: &[Spoil]) {
    let good = load().expect("loads");
    for (i, (spoil, key)) in spoils.iter().enumerate() {
        let mut c = good.clone();
        spoil(&mut c);
        let e = check(&c).expect_err(&format!("case {i} passed"));
        assert!(e.contains(key), "case {i}: {e}");
    }
}

/// Whether section `table` reads as `T`, or the error that names why not.
fn reads<T: serde::de::DeserializeOwned>(table: &toml::Table) -> Result<(), String> {
    toml::Value::Table(table.clone())
        .try_into::<T>()
        .map(drop)
        .map_err(|e| e.to_string())
}

/// Checks that section `name` of the shipped file reads as `T`, and that a missing or stray key is named.
pub(super) fn every_key_read<T: serde::de::DeserializeOwned>(name: &str) {
    let file: toml::Table = SHIPPED.parse().expect("parses");
    let section = file[name].as_table().expect("a section").clone();
    assert_eq!(reads::<T>(&section), Ok(()), "{name}");
    for key in section.keys() {
        let mut less = section.clone();
        less.remove(key);
        let e = reads::<T>(&less).expect_err(key);
        assert!(e.contains(key.as_str()), "{name}.{key}: {e}");
    }
    let mut more = section;
    more.insert("stray".into(), toml::Value::Integer(1));
    let e = reads::<T>(&more).expect_err("unknown");
    assert!(e.contains("stray"), "{name}: {e}");
}

#[test]
fn the_shipped_settings_load_and_pass() {
    let c = load().expect("loads");
    assert_eq!(check(&c), Ok(()));
    assert_eq!(c.g8_lang.langs, ["en", "fr", "ar"], "edge 19's languages");
    assert_eq!((c.g8_lang.switches, c.g8_lang.growth_mb), (30, 5.0));
}

#[test]
fn every_key_in_the_file_is_read_and_a_missing_one_is_an_error_naming_it() {
    let file: toml::Table = SHIPPED.parse().expect("parses");
    let mut names: Vec<&str> = file.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(names, SECTIONS);
    every_key_read::<G8Lang>("g8_lang");
    every_key_read::<SettingsLook>("settings_look");
}

#[test]
fn each_section_sits_in_this_file_only() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in OWN.into_iter().filter(|n| *n != P13_FILE) {
        let text = std::fs::read_to_string(dir.join(name)).expect("reads");
        let table: toml::Table = text.parse().expect("parses");
        for section in SECTIONS {
            assert!(!table.contains_key(section), "[{section}] in {name}");
        }
    }
    assert!(OWN.contains(&P13_FILE), "read with the others");
}

#[test]
fn a_rotation_that_could_judge_nothing_is_refused() {
    refused(&[
        (|c| c.g8_lang.langs.clear(), "g8_lang.langs"),
        (|c| c.g8_lang.langs.truncate(1), "g8_lang.langs"),
        (|c| c.g8_lang.langs[0] = "EN".into(), "g8_lang.langs"),
        (|c| c.g8_lang.langs[0] = "english".into(), "g8_lang.langs"),
        (|c| c.g8_lang.langs[1] = "en".into(), "g8_lang.langs"),
        (|c| c.g8_lang.switches = 3, "g8_lang.switches"),
        (|c| c.g8_lang.growth_mb = 0.0, "g8_lang.growth_mb"),
        (|c| c.g8_lang.growth_mb = f64::NAN, "g8_lang.growth_mb"),
        (|c| c.g8_lang.growth_mb = f64::INFINITY, "g8_lang.growth_mb"),
    ]);
}

#[test]
fn a_wait_of_nothing_or_past_the_mouse_guard_is_refused() {
    refused(&[
        (|c| c.g8_lang.settle_ms = 0, "g8_lang.settle_ms"),
        (
            |c| c.g8_lang.give_back_margin_ms = 0,
            "g8_lang.give_back_margin_ms",
        ),
        (
            |c| c.g8_lang.panel_wait_ms = u64::MAX,
            "g8_lang.panel_wait_ms",
        ),
        (|c| c.settings_look.wait_ms = 0, "settings_look.wait_ms"),
        (|c| c.settings_look.pick_ms = 0, "settings_look.pick_ms"),
    ]);
}

#[test]
fn an_empty_shared_or_unknown_settings_id_is_refused() {
    refused(&[
        (|c| c.settings_look.section.clear(), "settings_look.section"),
        (
            |c| c.settings_look.section = "look".into(),
            "settings_look.section",
        ),
        (|c| c.settings_look.card.clear(), "settings_look.card"),
        (|c| c.settings_look.close.clear(), "settings_look.close"),
        (
            |c| c.settings_look.close = c.settings_look.section.clone(),
            "settings_look.close",
        ),
    ]);
}

#[test]
fn a_cards_id_is_its_group_a_dot_and_its_themes_id() {
    let s = load().expect("loads").settings_look;
    assert_eq!(s.card_id("et66"), "settings.theme.et66");
}

/// True when kx-ui's `SetNames.qml` gives `key` the id part `part`.
fn named(key: &str, part: &str) -> bool {
    NAMES_QML.contains(&format!("{key}: \"{part}\""))
}

/// The section kx-ui's `[ui]` rows put the theme cards in.
fn theme_section() -> String {
    let page: toml::Table = UI_PAGE.parse().expect("parses");
    let rows = page["rows"].as_array().expect("rows");
    let theme = rows
        .iter()
        .find(|r| r["key"].as_str() == Some(uilook::THEME_KEY));
    let section = theme.and_then(|r| r["section"].as_str());
    section.expect("the theme row's section").to_string()
}

#[test]
fn every_settings_id_is_one_kx_uis_settings_window_carries() {
    let s = load().expect("loads").settings_look;
    let (rail, section) = s.section.rsplit_once('.').expect("group.section");
    assert!(named("rail", rail), "{rail}");
    assert_eq!(section, theme_section(), "the theme row's section");
    assert!(named("theme", &s.card), "{}", s.card);
    let (head, close) = s.close.rsplit_once('.').expect("group.part");
    assert!(named("head", head) && named("close", close), "{}", s.close);
    assert!(!named("rail", "settings.nowhere"), "the check can fail");
}

#[test]
fn the_file_names_no_opener_as_the_board_holds_the_settings_key() {
    let file: toml::Table = SHIPPED.parse().expect("parses");
    assert!(
        !file["settings_look"]
            .as_table()
            .expect("a section")
            .contains_key("open")
    );
    assert!(
        board::id_of(Role::Settings).is_ok(),
        "the route opens Settings with it"
    );
}

#[test]
fn each_switch_check_and_reading_lengthens_the_run_and_a_run_past_the_guard_is_refused() {
    let (c, ui) = (load().expect("loads"), uilook::shipped().expect("reads"));
    let mut longer = c.clone();
    longer.g8_lang.settle_ms += 1;
    let reads = c.g8_lang.switches + c.g8_lang.langs.len() + SETTLES;
    assert_eq!(lang_ms(&longer, &ui) - lang_ms(&c, &ui), times(reads, 1));
    refused(&[(|c| c.g8_lang.switches = 1_000_000, "g8 lang")]);
}

#[test]
fn each_give_back_reading_waits_its_windows_own_wait_and_the_margin() {
    let (c, ui) = (load().expect("loads"), uilook::shipped().expect("reads"));
    let l = &c.g8_lang;
    assert_eq!(
        l.look_give_ms(&ui),
        ui.settings_give_back_ms + l.give_back_margin_ms,
        "Settings closed after the look change"
    );
    assert_eq!(
        l.clip_give_ms(&ui),
        ui.clip_give_back_ms + l.give_back_margin_ms,
        "the panel closed"
    );
    let slower_settings = uilook::UiLook {
        settings_give_back_ms: ui.settings_give_back_ms + 1_000,
        ..ui.clone()
    };
    let slower_clip = uilook::UiLook {
        clip_give_back_ms: ui.clip_give_back_ms + 1_000,
        ..ui.clone()
    };
    for slower in [slower_settings, slower_clip] {
        assert_eq!(
            lang_ms(&c, &slower) - lang_ms(&c, &ui),
            1_000,
            "each wait counts once"
        );
    }
}

#[test]
fn the_file_keeps_a_margin_past_the_products_wait_not_a_guess_at_it() {
    let file: toml::Table = SHIPPED.parse().expect("parses");
    let section = file["g8_lang"].as_table().expect("a section");
    assert!(
        !section.contains_key("give_back_ms"),
        "the [ui] key holds it"
    );
    assert!(section.contains_key("give_back_margin_ms"));
}

#[test]
fn a_route_counts_each_pick_with_settings_write_delay_and_its_three_waits() {
    let s = load().expect("loads").settings_look;
    let base = route_ms(&s, 2, 400);
    assert_eq!(
        route_ms(&s, 2, 1_400) - base,
        2_000,
        "two picks wait out the write"
    );
    let longer = SettingsLook {
        wait_ms: s.wait_ms + 1,
        ..s.clone()
    };
    assert_eq!(route_ms(&longer, 2, 400) - base, times(ROUTE_WAITS, 1));
    assert_eq!(ROUTE_WAITS, 3, "open, section and close");
}
