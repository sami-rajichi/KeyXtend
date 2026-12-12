//! Compare's Summary through the hub (Compare texts design, decision 3): its button beside Start only for a language
//! with texts, each model's words wrong, wait and memory with the texts it read under its name, its pages, one line
//! when none read, and the drawn Summary and Back buttons asking for the Summary and for Compare.

use super::{acting, arabic, button, buttons, coded, english_text, heard, json, page, panel_json};
use crate::Rig;
use crate::texts::rig;
use kx_module_api::Redacted;
use kx_module_api::ports::{
    CompareMic, CompareSheet, Date, DeviceLabel, DeviceName, FindRow, Pages, PanelButton,
    SummaryRow, VoiceAct, VoiceBar, VoiceClick, VoicePanel, VoiceSheet,
};
use kx_ui::i18n::keys::VOICE_KEPT;
use serde_json::{Value, json};

/// The round of the view the tests click on.
const ROUND: u32 = 3;

/// Compare's set text at `text`, its microphone at `mic`.
fn ready(text: Option<u8>, mic: CompareMic) -> VoiceSheet {
    VoiceSheet::Compare(CompareSheet::Ready {
        models: 2,
        device: DeviceLabel::Auto(DeviceName::Cpu),
        mic,
        picks: Vec::new(),
        find: (mic == CompareMic::Closed).then(FindRow::default),
        send: Vec::new(),
        text,
        missing: false,
    })
}

/// Model `name` with 7 words wrong of 140 over 3 of 5 texts.
fn row(name: &str) -> SummaryRow {
    SummaryRow {
        name: Redacted::new(name.to_owned()),
        wrong: 7,
        words: 140,
        wait_ms: 1_200,
        mb: 512,
        read: 3,
        of: 5,
    }
}

/// The Summary of `rows` on page `at` of `count`, with Close acting.
fn summary(rows: Vec<SummaryRow>, at: u16, count: u16) -> VoicePanel {
    let mut panel = acting(
        VoiceSheet::Compare(CompareSheet::Summary { rows }),
        &[PanelButton::Back, PanelButton::Close],
    );
    panel.pages = Pages { at, count };
    panel
}

#[test]
fn the_summary_sits_beside_start_only_for_a_language_with_texts() {
    let (rig, _face, _host) = rig("en", "en", "en");
    let heard = heard(&rig);
    let summary = |on| button("button", "summary", "Summary", on, "plain");
    let start = button("compare", "", "Start reading", false, "primary");
    let acts = [PanelButton::Summary];
    let p = panel_json(
        &rig,
        &heard,
        acting(ready(Some(0), CompareMic::Closed), &acts),
    );
    assert_eq!(buttons(&p["foot"]), [summary(true), start.clone()]);
    let mut german = acting(ready(None, CompareMic::Closed), &[]);
    german.lang = coded("de");
    assert_eq!(buttons(&panel_json(&rig, &heard, german)["foot"]), [start]);
    let reading = acting(ready(Some(0), CompareMic::Reading), &[PanelButton::Cancel]);
    let cancel = button("button", "cancel", "Cancel", true, "plain");
    let foot = buttons(&panel_json(&rig, &heard, reading)["foot"]);
    assert_eq!(foot, [summary(false), cancel], "dimmed while the run reads");
}

#[test]
fn each_model_shows_its_numbers_with_the_texts_it_read_under_its_name() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let p = panel_json(&rig, &heard, summary(vec![row("Whisper small")], 0, 1));
    assert_eq!(
        (&p["page"], &p["title"], &p["sub"]),
        (&json!("compare"), &json!("Summary"), &json!("For English"))
    );
    let sheet = &p["sheet"];
    assert_eq!(sheet["is"], "summary");
    assert_eq!(
        sheet["head"],
        json!(["Model", "Words wrong", "Wait", "Memory"])
    );
    assert_eq!(
        sheet["under"], "Texts read",
        "the head over each name's line"
    );
    let first = json!({"name": "Whisper small", "texts": "3 of 5", "wrong": "7 of 140", "wait": "1.2 s",
        "memory": "0.5 GB"});
    assert_eq!(sheet["rows"], json!([first]));
    assert_eq!(sheet["empty"], Value::Null);
    assert_eq!(
        p["line"],
        english_text(VOICE_KEPT),
        "what is kept, in the footer"
    );
    assert_eq!(p["foot"], json!([]));
    let back = &p["back"];
    assert_eq!((&back["id"], &back["on"]), (&json!("back"), &json!(true)));
}

#[test]
fn six_models_show_a_page_of_five_then_one() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let five: Vec<SummaryRow> = (1..=5).map(|n| row(&format!("Model {n}"))).collect();
    let first = panel_json(&rig, &heard, summary(five, 0, 2));
    assert_eq!(first["pages"], json!({"at": 0, "count": 2}));
    assert_eq!(first["sheet"]["rows"].as_array().map(Vec::len), Some(5));
    let last = panel_json(&rig, &heard, summary(vec![row("Model 6")], 1, 2));
    assert_eq!(last["pages"], json!({"at": 1, "count": 2}));
    assert_eq!(last["sheet"]["rows"][0]["name"], "Model 6");
}

#[test]
fn with_no_text_read_the_summary_says_so_in_one_line() {
    let (rig, _face, _host) = rig("ar", "ar", "ar");
    let heard = heard(&rig);
    let mut none = summary(Vec::new(), 0, 1);
    none.lang = arabic();
    let sheet = panel_json(&rig, &heard, none)["sheet"].clone();
    assert_eq!(sheet["empty"], "لم يُقرأ أي نص بهذه اللغة بعد.");
    assert_eq!(sheet["rows"], json!([]));
}

#[test]
fn a_model_with_no_memory_figure_reads_as_the_results_do() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let none = SummaryRow {
        mb: 0,
        ..row("Whisper small")
    };
    let p = panel_json(&rig, &heard, summary(vec![none], 0, 1));
    assert_eq!(p["sheet"]["rows"][0]["memory"], "0 GB");
}

#[test]
fn the_drawn_summary_button_asks_for_the_summary_and_its_back_for_compare() {
    let rig = Rig::new();
    let heard = heard(&rig);
    // A press on button `b` as the module drew it, the clicks the module then hears.
    let press = |b: &Value| {
        let (kind, id) = (b["kind"].as_str().unwrap(), b["id"].as_str().unwrap());
        let arg = i32::try_from(b["arg"].as_i64().unwrap()).unwrap();
        rig.hub.voice_act(kind, id, arg, i64::from(ROUND));
        let acts = heard.sent.acts().into_iter();
        acts.map(|a: VoiceAct| a.click).collect::<Vec<_>>()
    };
    let on = acting(ready(Some(0), CompareMic::Closed), &[PanelButton::Summary]);
    heard.shown(&rig, page(ROUND, VoiceBar::Hidden, Some(on)));
    let drawn = json(&rig)["panel"]["foot"][0].clone();
    assert_eq!(press(&drawn), [VoiceClick::Button(PanelButton::Summary)]);
    let shown = summary(Vec::new(), 0, 1);
    heard.shown(&rig, page(ROUND, VoiceBar::Hidden, Some(shown)));
    let p = json(&rig)["panel"].clone();
    assert_eq!(
        (&p["title"], &p["sheet"]["is"]),
        (&json!("Summary"), &json!("summary"))
    );
    assert_eq!(press(&p["back"]), [VoiceClick::Button(PanelButton::Back)]);
}

#[test]
fn on_the_results_the_summary_sits_beside_compare_again_when_offered() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let results = VoiceSheet::Compare(CompareSheet::Results {
        day: Date::new(2026, 12, 11).unwrap(),
        device: DeviceLabel::Cpu,
        rows: Vec::new(),
    });
    let acts = [PanelButton::Rerun, PanelButton::Summary, PanelButton::Use];
    let foot = buttons(&panel_json(&rig, &heard, acting(results, &acts))["foot"]);
    let want = [
        button("button", "rerun", "Compare again", true, "plain"),
        button("button", "summary", "Summary", true, "plain"),
        button("button", "use", "Use for this language", true, "primary"),
    ];
    assert_eq!(foot, want);
}
