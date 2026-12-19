//! The host and the history chord over the whole app (ADR-0065): a macOS load names macOS's system key, which shows its
//! word "cmd" (ADR-0078), and the platform's chord reaches the clipboard's history switch as keycaps.

use crate::rig::Rig;
use keyxtend::hidden::Run;
use kx_module_api::page::Section;
use kx_module_api::ports::KeyName;
use kx_module_api::{HostOs, SYSTEM_KEY};
use kx_ui::i18n::spelled;
use kx_ui::settings_acts::SECTION;
use serde_json::Value;

/// The clipboard's switch the page file draws as a chord.
const ROW: &str = "history_key";

/// The JSON `text` holds.
fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn a_macos_load_draws_its_system_key_and_the_platforms_chord() {
    let (rig, run) = (Rig::new(), Run::Normal);
    let chord = [SYSTEM_KEY, "v"].map(|k| KeyName::new(k).unwrap());
    rig.shortcuts.set_history_keys(Some(chord.to_vec()));
    let mut boot = rig.load_with(&run, rig.services(&run), HostOs::MacOs);
    boot.start().unwrap();
    let board = json(&boot.hub.board_json());
    let keys = board["keys"].as_array().unwrap();
    let system = keys.iter().find(|k| k["id"] == SYSTEM_KEY).unwrap();
    assert_eq!(system["icon"], "system_key.macos");
    boot.hub.settings_open();
    let clipboard = spelled(Section::Clipboard);
    assert!(boot.hub.settings_act(SECTION, "", &clipboard, 0));
    let view = json(&boot.hub.settings_view());
    let rows = view["rows"].as_array().unwrap();
    let row = rows.iter().find(|r| r["key"] == ROW).unwrap();
    let caps = row["chord"]["caps"].as_array().unwrap();
    let labels: Vec<&str> = caps.iter().filter_map(|c| c["label"].as_str()).collect();
    assert_eq!(labels, ["cmd", "V"]);
    assert!(
        caps[0].get("icon").is_none(),
        "the word, no icon (ADR-0078)"
    );
}
