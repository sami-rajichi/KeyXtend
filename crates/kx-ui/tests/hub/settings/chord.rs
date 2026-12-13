//! The history switch's shortcut example (ADR-0065): the platform's chord as the bottom row's own keys on
//! each host, a letter in capitals, worded in the window's language; with no chord, the switch is plain.

use super::SetRig;
use crate::logs::warnings_of;
use kx_module_api::ports::{KeyName, Shortcuts};
use kx_module_api::{HostOs, SYSTEM_KEY};
use kx_platform_fake::FakeShortcuts;
use kx_theme::Themes;
use kx_ui::I18n;
use kx_ui::i18n::keys::{COMBO_JOIN, SET_CHORD_LEAD};
use serde_json::{Value as Json, json};

/// The history switch's row key, which the page file draws as a chord.
const ROW: &str = "history_key";
/// The system key's short name on each host (decision 3), as its bottom-row key prints it in English.
const SYSTEM_LABELS: [(HostOs, &str); 3] = [
    (HostOs::Windows, "Win"),
    (HostOs::MacOs, "cmd"),
    (HostOs::Linux, "Super"),
];

/// The keys named `ids`.
fn keys(ids: &[&str]) -> Vec<KeyName> {
    ids.iter().map(|k| KeyName::new(k).unwrap()).collect()
}

/// Hands the window the chord the fake shortcut port gives, the system key then V.
fn chorded(rig: &SetRig) {
    let port = FakeShortcuts::new();
    port.set_history_keys(Some(keys(&[SYSTEM_KEY, "v"])));
    rig.rig.hub.set_history_chord(port.history_keys());
}

/// The system key's icon on `os`, as the keyboard's bottom row draws it; `None` where the key shows its word.
fn system_icon(os: HostOs) -> Option<String> {
    let icons = Themes::shipped().unwrap().icons;
    icons
        .system_key
        .get(os.name())
        .filter(|i| !i.is_empty())
        .cloned()
}

#[test]
fn the_history_switch_shows_the_chord_as_each_hosts_own_keys() {
    let en = kx_ui::find("en").unwrap();
    for (os, label) in SYSTEM_LABELS {
        let rig = SetRig::on(os);
        chorded(&rig);
        let chord = rig.find(ROW)["chord"].clone();
        let t = I18n::new(en, os);
        assert_eq!(chord["lead"], t.text(SET_CHORD_LEAD), "{os:?}");
        assert_eq!(chord["plus"], t.text(COMBO_JOIN), "{os:?}");
        let mut system = json!({ "label": label });
        if let Some(icon) = system_icon(os) {
            system["icon"] = json!(icon);
        }
        assert_eq!(chord["caps"], json!([system, { "label": "V" }]), "{os:?}");
        assert_eq!(chord["said"], format!("For example: {label} + V"), "{os:?}");
    }
    assert!(
        system_icon(HostOs::MacOs).is_none(),
        "cmd shows its word (ADR-0078)"
    );
}

#[test]
fn the_example_speaks_the_settings_language() {
    let mut rig = SetRig::new();
    chorded(&rig);
    for (tag, lead, said) in [
        ("en", "For example", "For example: Win + V"),
        ("fr", "Par exemple", "Par exemple\u{a0}: Win + V"),
        ("ar", "مثال", "مثال: Win + V"),
    ] {
        rig.lang(tag);
        let chord = rig.find(ROW)["chord"].clone();
        let t = I18n::new(kx_ui::find(tag).unwrap(), HostOs::Windows);
        assert_eq!(chord["lead"], t.text(SET_CHORD_LEAD), "{tag}");
        assert_eq!(
            (&chord["lead"], &chord["said"]),
            (&json!(lead), &json!(said)),
            "{tag}"
        );
    }
}

#[test]
fn only_the_chord_row_carries_the_example() {
    let rig = SetRig::new();
    chorded(&rig);
    let page = rig.find(ROW);
    assert!(page["chord"].is_object());
    let rows = rig.view()["rows"].as_array().unwrap().clone();
    let others = rows.iter().filter(|r| r["key"] != ROW);
    assert!(others.clone().count() > 0, "the page has other rows");
    for row in others {
        assert_eq!(row.get("chord"), None, "{}", row["key"]);
    }
}

#[test]
fn with_no_chord_or_no_keys_the_history_switch_is_plain() {
    for given in [None, Some(Vec::new())] {
        let rig = SetRig::new();
        rig.rig.hub.set_history_chord(given.clone());
        let row = rig.find(ROW);
        assert_eq!(row.get("chord"), None::<&Json>, "{given:?}");
        assert_eq!(row["kind"], "switch", "{given:?}");
    }
}

#[test]
fn a_second_chord_warns_once_and_the_first_stays() {
    let rig = SetRig::new();
    chorded(&rig);
    let again = || rig.rig.hub.set_history_chord(Some(keys(&["ctrl", "c"])));
    assert_eq!(warnings_of(again).len(), 1);
    assert_eq!(rig.find(ROW)["chord"]["said"], "For example: Win + V");
}
