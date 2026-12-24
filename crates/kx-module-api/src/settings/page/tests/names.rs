//! The closed names read by their snake-case ids, in their declared order, and a spec's page.

use super::*;
use serde::de::DeserializeOwned;

/// Each of `ids` read as a `T`; panics on one it refuses.
fn read<T: DeserializeOwned>(ids: &[&str]) -> Vec<T> {
    let one = |id: &&str| serde_json::from_value(serde_json::Value::from(*id)).unwrap();
    ids.iter().map(one).collect()
}

#[test]
fn each_unit_reads_by_its_snake_case_name() {
    let ids = [
        "count",
        "seconds",
        "ms_as_seconds",
        "seconds_or_minutes",
        "minutes",
        "ms",
        "mb",
        "texts",
        "words",
        "percent",
        "factor_as_percent",
        "days",
        "hours",
        "pixels",
    ];
    assert_eq!(read::<Unit>(&ids), Unit::ALL);
    let furlongs = serde_json::from_value::<Unit>(serde_json::Value::from("furlongs"));
    assert!(furlongs.is_err());
}

#[test]
fn each_section_reads_by_its_id_in_rail_order() {
    let ids = [
        "look",
        "sounds",
        "keyboard",
        "languages",
        "mouse",
        "scroll",
        "predict",
        "clipboard",
        "quickfill",
        "selection",
        "voice",
        "snip",
        "system",
    ];
    assert_eq!(read::<Section>(&ids), Section::ALL);
}

#[test]
fn each_act_and_sub_page_reads_by_its_snake_case_name() {
    let acts = [
        "reset_size",
        "backup",
        "voice_panel",
        "snip_panel",
        "settings_folder",
        "quit",
        "look_now",
        "maker_page",
        "website",
        "problem_page",
        "licences",
    ];
    assert_eq!(read::<Action>(&acts), Action::ALL);
    let subs = [
        "arrange",
        "parts",
        "apps",
        "endings",
        "translate",
        "features",
        "about",
    ];
    assert_eq!(read::<SubPage>(&subs), SubPage::ALL);
    let edits: Vec<bool> = SubPage::ALL.iter().map(|s| s.edits_key()).collect();
    assert_eq!(
        edits,
        [true, true, true, true, true, false, false],
        "{subs:?}"
    );
    let holds = SubPage::ALL.iter().filter(|s| s.holds_rows());
    assert_eq!(holds.collect::<Vec<_>>(), [&SubPage::About]);
}

#[test]
fn each_style_and_source_reads_by_its_snake_case_name() {
    let styles = ["chevrons", "segments", "keys", "cards", "chord"];
    assert_eq!(read::<Style>(&styles), Style::ALL);
    assert_eq!(
        read::<ChoiceSource>(&["themes", "sites", "langs"]),
        ChoiceSource::ALL
    );
}

#[test]
fn a_spec_without_a_page_has_none_and_its_page_text_parses() {
    let mut spec = crate::SettingsSpec {
        version: 1,
        defaults: "on = true",
        migrations: &[],
        validate: |_| Ok(()),
        page: "",
        live: false,
        offers: None,
    };
    assert_eq!(spec.page(), Ok(None));
    spec.page = "[[rows]]\nkey = \"on\"\nkind = \"switch\"\nsection = \"predict\"\norder = 1\n";
    assert_eq!(spec.page().map(|p| p.map(|p| p.rows.len())), Ok(Some(1)));
    spec.page = "[[rows]]\nkey = \"on\"\n";
    assert!(matches!(spec.page(), Err(SettingsError::Parse(_))));
}
