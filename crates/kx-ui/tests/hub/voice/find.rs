//! The find row through the hub (P13.5 design §5): All and This PC in the user's words and each service by its name,
//! the chosen chip's place, a chip's and the line's clicks, the typed search with its caret and direction, the
//! no-match line naming the list's language, and the typed text in no debug print or log line.

use super::{arabic, button, buttons, heard, json, page, panel, panel_json};
use crate::Rig;
use crate::logs::lines_of;
use kx_module_api::Redacted;
use kx_module_api::ports::{
    CloudLine, CompareMic, CompareSheet, DeviceLabel, DeviceName, FindRow, ModelChip, ModelRow,
    ModelState, ModelsSheet, ServiceName, VoiceAct, VoiceBar, VoiceClick, VoicePanel, VoiceSheet,
};
use kx_ui::voice_acts::{CHIP, PICK};
use serde_json::Value;

/// The round of the view the tests click on.
const ROUND: u32 = 4;
/// A typed search no output but the line and the no-match line may show.
const TYPED: &str = "zebra-quartz";

/// A find row on chips All, This PC, Groq and Custom, `chip` chosen, with `text` typed and the caret at its end.
fn row(chip: u8, text: &str, none: bool) -> FindRow {
    let groq = ServiceName::Named("Groq".to_owned());
    let caret = u32::try_from(text.encode_utf16().count()).unwrap();
    FindRow {
        chips: vec![
            ModelChip::All,
            ModelChip::Local,
            ModelChip::Service(groq),
            ModelChip::Service(ServiceName::Custom),
        ],
        chip,
        text: Redacted::new(text.to_owned()),
        caret: Redacted::new(caret),
        aimed: !text.is_empty(),
        none,
    }
}

/// The Models page with no row on its shown page, under `find`.
fn models(find: FindRow) -> VoiceSheet {
    VoiceSheet::Models(ModelsSheet {
        rows: Vec::new(),
        best: None,
        untested: false,
        slow: false,
        folder: None,
        offer: None,
        band: None,
        find,
    })
}

/// The find row QML reads for `shown`.
fn find_of(shown: VoicePanel) -> Value {
    let rig = Rig::new();
    let heard = heard(&rig);
    panel_json(&rig, &heard, shown)["sheet"]["find"].clone()
}

#[test]
fn the_chips_name_all_this_pc_and_each_service_and_mark_the_chosen_one() {
    let f = find_of(panel(models(row(2, "", false))));
    let chips = [
        button(CHIP, "", "All", true, "plain"),
        button(CHIP, "", "This PC", true, "plain"),
        button(CHIP, "", "Groq", true, "plain"),
        button(CHIP, "", "Custom address", true, "plain"),
    ];
    assert_eq!(buttons(&f["chips"]), chips);
    let places: Vec<i64> = (f["chips"].as_array().unwrap().iter())
        .map(|c| c["arg"].as_i64().unwrap())
        .collect();
    assert_eq!(places, [0, 1, 2, 3], "each chip sends its place");
    assert_eq!(f["chip"], 2);
    assert_eq!(f["name"], "Where the model runs", "the chips' group");
    assert_eq!(
        (&f["id"], &f["hint"]),
        (&"find".into(), &"Search models".into())
    );
}

#[test]
fn a_chip_click_sends_its_place_and_a_click_on_the_line_aims_the_find_line() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let shown = panel(models(row(0, "", false)));
    heard.shown(&rig, page(ROUND, VoiceBar::Hidden, Some(shown)));
    let find = VoiceClick::Caret {
        line: CloudLine::Find,
        at: Redacted::new(0),
    };
    for (kind, id, arg, click) in [
        (CHIP, "", 2, VoiceClick::Chip(2)),
        (CHIP, "", 0, VoiceClick::Chip(0)),
        (PICK, "find", 0, find),
    ] {
        rig.hub.voice_act(kind, id, arg, i64::from(ROUND));
        let want = VoiceAct {
            round: ROUND,
            click,
        };
        assert_eq!(heard.sent.acts(), [want], "{kind} {id} {arg}");
    }
    for arg in [-1, 256] {
        rig.hub.voice_act(CHIP, "", arg, i64::from(ROUND));
        assert!(heard.sent.acts().is_empty(), "no chip at {arg}");
    }
}

#[test]
fn the_line_shows_the_typed_search_with_its_caret_and_direction() {
    let f = find_of(panel(models(row(0, "coh", false))));
    let said = serde_json::json!({"text": "coh", "rtl": false, "arabic": false});
    assert_eq!(f["said"], said);
    assert_eq!((&f["caret"], &f["aimed"]), (&3.into(), &true.into()));
    let empty = find_of(panel(models(row(0, "", false))));
    assert_eq!(
        (&empty["said"]["text"], &empty["aimed"]),
        (&"".into(), &false.into())
    );
    let ar = find_of(panel(models(row(0, "نموذج", false))));
    let said = (&ar["said"]["rtl"], &ar["said"]["arabic"]);
    assert_eq!(said, (&true.into(), &true.into()), "drawn right to left");
}

#[test]
fn no_match_names_the_lists_language_and_the_text_and_an_empty_list_says_none_here() {
    let line = |shown: VoicePanel| find_of(shown)["none"].clone();
    let none = line(panel(models(row(0, "granite", true))));
    assert_eq!(none, "No model for English matches “granite”.");
    assert_eq!(
        line(panel(models(row(1, "", false)))),
        "No model for English here."
    );
    let mut held = panel(models(row(0, "granite", true)));
    held.lang = arabic();
    let words = "No model for Arabic matches “granite”.";
    assert_eq!(
        line(held),
        words,
        "the list's language, in the panel's words"
    );
    let mut listed = panel(models(row(0, "", false)));
    if let VoiceSheet::Models(m) = &mut listed.sheet {
        m.rows = vec![local("Parakeet")];
    }
    assert_eq!(line(listed), Value::Null, "rows show");
    let compare = |picks| {
        let sheet = VoiceSheet::Compare(CompareSheet::Ready {
            models: 0,
            device: DeviceLabel::Auto(DeviceName::Cpu),
            mic: CompareMic::Closed,
            picks,
            find: Some(row(0, "", false)),
            send: Vec::new(),
            text: Some(0),
            missing: false,
        });
        line(panel(sheet))
    };
    assert_eq!(compare(Vec::new()), "No model for English here.", "no pick");
}

#[test]
fn the_typed_text_shows_only_on_the_line_and_the_no_match_line() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let shown = page(
        ROUND,
        VoiceBar::Hidden,
        Some(panel(models(row(0, TYPED, true)))),
    );
    assert!(
        !format!("{shown:?}").contains(TYPED),
        "the view's debug print"
    );
    let lines = lines_of(|| {
        heard.view(shown);
        let _ = rig.hub.voice_json();
        rig.hub.voice_act(PICK, "find", 0, i64::from(ROUND));
        rig.hub.voice_act(CHIP, "", 9, i64::from(ROUND));
    });
    assert!(lines.iter().all(|l| !l.contains(TYPED)), "{lines:?}");
    let all = json(&rig);
    let f = &all["panel"]["sheet"]["find"];
    assert_eq!(f["said"]["text"], TYPED);
    assert!(f["none"].as_str().unwrap().contains(TYPED));
    let whole = all.to_string();
    assert_eq!(
        whole.matches(TYPED).count(),
        2,
        "the line and the no-match line alone"
    );
}

/// A ready model on this PC named `name`.
fn local(name: &str) -> ModelRow {
    ModelRow {
        name: Redacted::new(name.to_owned()),
        bytes: 1,
        default: false,
        state: ModelState::Ready,
        used: false,
        tick: false,
        fetch: None,
        cloud: None,
    }
}
