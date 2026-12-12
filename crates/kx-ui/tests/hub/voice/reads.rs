//! Compare's set texts (Compare texts design, decisions 1, 2 and 4): the list's language's texts as chips by their kind
//! titles with the picked one shown in full, chips that hold still while a run records, no list for a language with
//! no texts, Start and a tap that hand the module the picked text's place, and the download note.

use super::{arabic, coded, heard, page, panel, panel_json};
use crate::texts::rig;
use kx_module_api::HostOs;
use kx_module_api::Redacted;
use kx_module_api::ports::{
    CompareMic, CompareSheet, DeviceLabel, DeviceName, FindRow, VoiceAct, VoiceBar, VoiceClick,
    VoiceLang, VoicePanel, VoiceSheet,
};
use kx_ui::i18n::keys::{
    VOICE_FETCH_FIRST, VOICE_INTRO_FREE, VOICE_READ_KIND, VOICE_READ_LIST, VOICE_READ_TEXT,
};
use kx_ui::voice_acts::{COMPARE, TEXT};
use kx_ui::{I18n, find};
use serde_json::{Value, json};

/// The round of the view the tests click on.
const ROUND: u32 = 4;
/// The set texts each language's file holds.
const READS: usize = 5;

/// Compare's set text at `text`, its microphone at `mic`, with the download note when `missing`.
fn ready(text: Option<u8>, mic: CompareMic, missing: bool) -> VoiceSheet {
    VoiceSheet::Compare(CompareSheet::Ready {
        models: 2,
        device: DeviceLabel::Auto(DeviceName::Cpu),
        mic,
        picks: Vec::new(),
        find: (mic == CompareMic::Closed).then(FindRow::default),
        send: Vec::new(),
        text,
        missing,
    })
}

/// `sheet` on a panel whose list is in `lang`.
fn listed(sheet: VoiceSheet, lang: VoiceLang) -> VoicePanel {
    let mut panel = panel(sheet);
    panel.lang = lang;
    panel
}

/// Key `base` of the set text at place `at`: the first has no number, the next `-2` and on.
fn key(base: &str, at: usize) -> String {
    if at == 0 {
        base.to_owned()
    } else {
        format!("{base}-{}", at + 1)
    }
}

/// The text of `key` in the language of `tag`.
fn text_in(tag: &str, key: &str) -> String {
    I18n::new(find(tag).unwrap(), HostOs::Windows).text(key)
}

/// Compare's sheet for a list in `lang`, its text at `text`, with English words.
fn sheet_for(lang: VoiceLang, text: Option<u8>) -> Value {
    let (rig, _face, _host) = rig("en", "en", "en");
    let heard = heard(&rig);
    let panel = listed(ready(text, CompareMic::Closed, false), lang);
    panel_json(&rig, &heard, panel)["sheet"].clone()
}

#[test]
fn the_list_shows_each_texts_kind_and_the_picked_one_in_full_in_the_lists_language() {
    for (tag, lang) in [("en", coded("en")), ("fr", coded("fr")), ("ar", arabic())] {
        let sheet = sheet_for(lang, Some(2));
        let chips: Vec<Value> = (0..READS)
            .map(|at| {
                let label = text_in(tag, &key(VOICE_READ_KIND, at));
                json!({"kind": TEXT, "id": "", "arg": at, "label": label, "on": true, "tone": "plain"})
            })
            .collect();
        assert_eq!(sheet["texts"], Value::Array(chips), "{tag}");
        assert_eq!(sheet["pick"], 2, "{tag}");
        assert_eq!(
            sheet["text"],
            text_in(tag, &key(VOICE_READ_TEXT, 2)),
            "{tag}"
        );
        assert_eq!(
            sheet["list"],
            text_in("en", VOICE_READ_LIST),
            "the panel's words"
        );
    }
}

#[test]
fn while_a_run_records_the_texts_hold_still() {
    let (rig, _face, _host) = rig("en", "en", "en");
    let heard = heard(&rig);
    let reading = listed(ready(Some(4), CompareMic::Reading, false), coded("en"));
    let sheet = panel_json(&rig, &heard, reading)["sheet"].clone();
    let on: Vec<&Value> = sheet["texts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| &c["on"])
        .collect();
    assert_eq!(on, [&json!(false); READS]);
    assert_eq!(sheet["text"], text_in("en", &key(VOICE_READ_TEXT, 4)));
}

#[test]
fn a_language_with_no_texts_has_no_list_and_speaks_freely() {
    for text in [None, Some(0)] {
        let sheet = sheet_for(coded("de"), text);
        assert_eq!(sheet["texts"], json!([]), "{text:?}");
        assert_eq!(sheet["text"], Value::Null);
        assert_eq!(sheet["intro"], text_in("en", VOICE_INTRO_FREE));
    }
}

#[test]
fn the_note_shows_only_while_a_model_on_this_pc_is_to_download() {
    let (rig, _face, _host) = rig("en", "en", "en");
    let heard = heard(&rig);
    let note = |missing, mic| {
        let panel = listed(ready(Some(0), mic, missing), coded("en"));
        panel_json(&rig, &heard, panel)["sheet"]["fetch"].clone()
    };
    let words = "To compare a model on this PC, download it first on the Models page.";
    assert_eq!(note(true, CompareMic::Closed), words);
    assert_eq!(note(false, CompareMic::Closed), Value::Null);
    assert_eq!(text_in("en", VOICE_FETCH_FIRST), words);
}

/// The clicks sent after `kind` with `arg` on Compare's list in `lang`, its text at `text`.
fn clicked(lang: VoiceLang, text: Option<u8>, kind: &str, arg: i32) -> Vec<VoiceAct> {
    let (rig, _face, _host) = rig("en", "ar", "en");
    let heard = heard(&rig);
    let panel = listed(ready(text, CompareMic::Closed, false), lang);
    heard.shown(&rig, page(ROUND, VoiceBar::Hidden, Some(panel)));
    rig.hub.voice_act(kind, "", arg, i64::from(ROUND));
    heard.sent.acts()
}

#[test]
fn start_hands_the_picked_text_in_the_lists_language_with_its_place() {
    let set = Redacted::new(text_in("fr", &key(VOICE_READ_TEXT, 3)));
    let click = VoiceClick::Compare { set, at: 3 };
    let want = VoiceAct {
        round: ROUND,
        click,
    };
    assert_eq!(clicked(coded("fr"), Some(3), COMPARE, 0), [want]);
    let free = VoiceClick::Compare {
        set: Redacted::new(String::new()),
        at: 0,
    };
    let want = VoiceAct {
        round: ROUND,
        click: free,
    };
    assert_eq!(clicked(coded("de"), None, COMPARE, 0), [want], "no text");
}

#[test]
fn a_tap_on_a_text_sends_its_place() {
    let want = VoiceAct {
        round: ROUND,
        click: VoiceClick::Text(1),
    };
    assert_eq!(clicked(coded("en"), Some(0), TEXT, 1), [want]);
    assert!(
        clicked(coded("en"), Some(0), TEXT, -1).is_empty(),
        "no place"
    );
}
