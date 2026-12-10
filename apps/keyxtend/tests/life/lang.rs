//! The language key, the space bar, the legends and the words on keys always show one layout: the one of the app in
//! front (ADR-0020); a short name or a key text reaches QML without its bidi marks (ADR-0022).

use crate::rig::{Rig, char_key};
use kx_mod_layouts::{LayoutsSettings, label};
use kx_module_api::ports::{FaceAction, LayoutSource, Scan};
use kx_module_api::{HIDDEN_MARKS, HostOs};
use kx_platform_fake::LayoutFile;
use kx_ui::{I18n, find};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The top letter row's first key: `q` in English, `a` in French, `ض` in Arabic.
const TOP_LEFT: u16 = 0x10;
/// The Esc key's word: Esc in English and Arabic, Échap in French.
const ESC: &str = "label.esc";

#[test]
fn the_language_shown_and_the_legends_come_from_the_layout_in_front() {
    let rig = Rig::new();
    let mut boot = rig.load();
    boot.start().unwrap();
    let short = LayoutsSettings::from_defaults().unwrap().short;
    let key = char_key(TOP_LEFT);
    let ids = rig.layouts.installed();
    let mut words = BTreeSet::new();
    for &id in ids.iter().chain(ids.iter().rev()) {
        rig.layouts.set_foreground(Some(id));
        let _ = boot.hub.act(FaceAction::Relabel);
        let state: Value = serde_json::from_str(&boot.hub.state_json()).unwrap();
        let want = label(id, &rig.layouts.facts(id), &short);
        let typed = &rig.layouts.keys(id, &[Scan::new(TOP_LEFT)])[0].base;
        assert_eq!(state["lang"]["cur"]["short"], want.short.as_str(), "{id}");
        assert_eq!(state["lang"]["space"], json!(want.name), "{id}");
        assert_eq!(state["keys"][&key]["name"], typed.as_str(), "{id}");
        assert_eq!(
            state["keys"][&key]["main"],
            typed.as_str(),
            "{id}: the drawn legend"
        );
        let word = boot.hub.i18n().text(ESC);
        let own = I18n::new(find(&want.iso).unwrap(), HostOs::Windows).text(ESC);
        assert_eq!(word, own, "{id}: the word on the key");
        words.insert(word);
    }
    assert!(words.len() > 1, "the words switch: {words:?}");
}

/// The Arabic golden table, whose top-left key's text is wrapped in bidi marks as an odd layout could give it.
const MARKED_TABLE: &str = "ar-tn";
/// A `[layouts]` section naming Arabic عر (not the default ع) wrapped in bidi marks, as a hand edit could leave it.
const MARKED_SHORT: &str = "[layouts]\nshort = { ar = \"\\u200Fعر\\u200E\" }\n";

#[test]
fn a_short_name_and_a_key_text_reach_qml_without_their_bidi_marks() {
    let rig = Rig::new();
    let mut table = LayoutFile::golden(MARKED_TABLE).unwrap();
    let chars = table.keys.get_mut(&Scan::new(TOP_LEFT)).unwrap();
    let letter = chars.base.clone();
    chars.base = format!("\u{200f}{letter}\u{200e}");
    let id = table.id;
    rig.layouts.remove(id);
    rig.layouts.add(table);
    rig.layouts.set_foreground(Some(id));
    std::fs::write(rig.files().settings, MARKED_SHORT).unwrap();
    let mut boot = rig.load();
    boot.start().unwrap();
    let _ = boot.hub.act(FaceAction::Relabel);
    let state: Value = serde_json::from_str(&boot.hub.state_json()).unwrap();
    let key = &state["keys"][&char_key(TOP_LEFT)];
    assert_eq!(state["lang"]["cur"]["short"], "عر");
    assert_eq!(
        (&key["main"], &key["name"]),
        (&json!(letter), &json!(letter))
    );
    for (what, text) in [
        ("state", boot.hub.state_json()),
        ("board", boot.hub.board_json()),
    ] {
        let found = text.chars().find(|c| HIDDEN_MARKS.contains(c));
        assert_eq!(found, None, "{what}");
    }
}
