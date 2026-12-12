//! Compare models: the set text in the list's language with its ticked models and Start, its picks each in its place,
//! Cancel while the user reads, each model's turn, and the results' table with what Compare keeps; a language with no
//! set text asks for free speech.

use super::cloud::groq;
use super::{acting, button, buttons, coded, english_text, heard, panel, panel_json};
use crate::Rig;
use crate::texts::rig;
use kx_module_api::ports::{
    CompareMic, ComparePick, CompareRow, CompareRun, CompareSheet, Date, DeviceLabel, DeviceName,
    FindRow, PanelButton, RunStep, VoiceSheet,
};
use kx_module_api::{Redacted, Secret, Zeroizing};
use kx_ui::i18n::keys::{
    VOICE_INTRO, VOICE_INTRO_FREE, VOICE_KEPT, VOICE_READ_LIST, VOICE_READ_TEXT,
};
use serde_json::{Value, json};

/// Compare's set text, ready on `models` models, its microphone at `mic`.
fn ready(models: u16, mic: CompareMic) -> VoiceSheet {
    VoiceSheet::Compare(CompareSheet::Ready {
        models,
        device: DeviceLabel::Auto(DeviceName::Cpu),
        mic,
        picks: Vec::new(),
        find: (mic == CompareMic::Closed).then(FindRow::default),
        send: Vec::new(),
        text: Some(0),
        missing: false,
    })
}

/// The Summary button, dimmed as its view does not list it.
fn summary_button() -> [String; 5] {
    button("button", "summary", "Summary", false, "plain")
}

/// `name`, redacted.
fn name(name: &str) -> Redacted<String> {
    Redacted::new(name.to_owned())
}

/// A spoken `text`, redacted and wiped on drop.
fn spoken(text: &str) -> Secret {
    Redacted::new(Zeroizing::new(text.to_owned()))
}

#[test]
fn the_set_text_shows_the_ticked_of_every_pick_and_start_dims_with_no_tick() {
    let (rig, _face, _host) = rig("en", "en", "auto");
    let heard = heard(&rig);
    let mut two = panel(ready(6, CompareMic::Closed));
    two.ticked = 2;
    let p = panel_json(&rig, &heard, two);
    assert_eq!(
        (&p["page"], &p["title"]),
        (&json!("compare"), &json!("Compare models"))
    );
    assert_eq!(p["sub"], "For English");
    let mut sheet = p["sheet"].clone();
    let fields = sheet.as_object_mut().unwrap();
    assert!(fields.remove("find").is_some(), "the find row");
    assert!(fields.remove("texts").is_some(), "the texts, as in `reads`");
    let line = "Ticked models: 2 of 6 · Automatic (processor)";
    let want = json!({"is": "ready", "intro": english_text(VOICE_INTRO),
        "text": english_text(VOICE_READ_TEXT), "picks": [], "send": null, "list": english_text(VOICE_READ_LIST),
        "pick": 0, "fetch": null});
    assert_eq!(p["line"], line, "the count, beside Start");
    assert_eq!(sheet, want);
    let start = |on| button("compare", "", "Start reading", on, "primary");
    let summary = summary_button();
    assert_eq!(buttons(&p["foot"]), [summary.clone(), start(true)]);
    let none = panel_json(&rig, &heard, panel(ready(6, CompareMic::Closed)));
    assert_eq!(
        buttons(&none["foot"]),
        [summary, start(false)],
        "dimmed, never hidden"
    );
    let zero = "Ticked models: 0 of 6 · Automatic (processor)";
    assert_eq!(none["line"], zero);
}

#[test]
fn while_the_user_reads_start_goes_and_cancel_stays() {
    let (rig, _face, _host) = rig("en", "en", "auto");
    let heard = heard(&rig);
    let p = panel_json(
        &rig,
        &heard,
        acting(ready(1, CompareMic::Reading), &[PanelButton::Cancel]),
    );
    assert_eq!(p["line"], "Read the text now, then press Stop on the bar.");
    assert_eq!(
        buttons(&p["foot"]),
        [
            summary_button(),
            button("button", "cancel", "Cancel", true, "plain")
        ]
    );
}

#[test]
fn while_its_microphone_opens_start_goes_and_nothing_asks_to_read() {
    let (rig, _face, _host) = rig("en", "en", "auto");
    let heard = heard(&rig);
    let preparing = ready(1, CompareMic::Opening);
    let p = panel_json(&rig, &heard, acting(preparing, &[PanelButton::Cancel]));
    let line = "Ticked models: 0 of 1 · Automatic (processor)";
    assert_eq!(p["line"], line, "no bar yet, so no ask to read");
    assert_eq!(
        buttons(&p["foot"]),
        [
            summary_button(),
            button("button", "cancel", "Cancel", true, "plain")
        ]
    );
}

/// The set text's sheet on a panel for code `iso`, with `[ui] language` `setting` and a German layout on the face.
fn read_for(iso: &str, setting: &str) -> Value {
    let (rig, _face, _host) = rig("en", "de", setting);
    let heard = heard(&rig);
    let mut panel = panel(ready(6, CompareMic::Closed));
    panel.lang = coded(iso);
    panel_json(&rig, &heard, panel)["sheet"].clone()
}

#[test]
fn the_set_text_follows_the_panels_language_and_a_language_with_none_speaks_freely() {
    let sheet = read_for("fr", "en");
    let text = sheet["text"].as_str().unwrap().to_owned();
    assert!(
        text.starts_with("Le train"),
        "French to read, English words: {text}"
    );
    assert_eq!(sheet["intro"], english_text(VOICE_INTRO));
    let sheet = read_for("de", "auto");
    assert_eq!(sheet["text"], Value::Null);
    assert_eq!(sheet["intro"], english_text(VOICE_INTRO_FREE));
}

#[test]
fn each_model_shows_its_turn_and_the_step_names_the_one_writing() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let run = |n: &str, step| CompareRun {
        name: name(n),
        step,
        why: None,
    };
    let rows = vec![
        run("Whisper small", RunStep::Done { wait_ms: 2100 }),
        run("Parakeet", RunStep::Failed),
        run("Whisper medium", RunStep::Writing),
        run("Cohere 2.0", RunStep::Waiting),
    ];
    let sheet = VoiceSheet::Compare(CompareSheet::Running {
        at: 3,
        of: 4,
        name: name("Whisper medium"),
        rows,
    });
    let p = panel_json(&rig, &heard, acting(sheet, &[PanelButton::Cancel]));
    let top = json!({"id": "step", "text": "Model 3 of 4", "name": "Whisper medium"});
    assert_eq!(p["top"], top);
    let rows = &p["sheet"]["rows"];
    assert_eq!(
        rows[0],
        json!({"name": "Whisper small", "mark": {"id": "done", "text": "Done · 2.1 s"}, "why": null})
    );
    let marks: Vec<_> = (1..4).map(|at| rows[at]["mark"].clone()).collect();
    let want = [
        json!({"id": "run-failed", "text": "Failed"}),
        json!({"id": "writing", "text": "Writing…"}),
    ];
    assert_eq!(marks[..2], want);
    assert_eq!(marks[2]["id"], "waiting");
    assert_eq!(
        buttons(&p["foot"]),
        [button("button", "cancel", "Cancel", true, "plain")],
        "a plain Cancel, as the mock-up draws it"
    );
}

/// The results: one scored model, ticked, and one with free speech, on the processor.
fn results() -> VoiceSheet {
    let scored = CompareRow {
        name: name("Whisper small"),
        wrong: Some(3),
        words: 41,
        wait_ms: 2100,
        mb: 512,
        text: None,
        tick: true,
        cloud: None,
    };
    let free = CompareRow {
        wrong: None,
        text: Some(spoken("hello there")),
        tick: false,
        ..scored.clone()
    };
    VoiceSheet::Compare(CompareSheet::Results {
        day: Date::new(2026, 11, 12).unwrap(),
        device: DeviceLabel::Cpu,
        rows: vec![scored, free],
    })
}

#[test]
fn the_results_show_each_models_numbers_and_what_is_kept() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let p = panel_json(&rig, &heard, panel(results()));
    assert_eq!(p["sub"], "12/11/2026 · Processor");
    assert_eq!(
        p["top"],
        json!({"id": "kept", "text": english_text(VOICE_KEPT), "name": null})
    );
    let sheet = &p["sheet"];
    assert_eq!(
        sheet["head"],
        json!(["Model", "Words wrong", "Wait", "Memory"])
    );
    let first = json!({"name": "Whisper small", "wrong": "3 of 41", "wait": "2.1 s", "memory": "0.5 GB",
        "text": null, "tick": true});
    assert_eq!(sheet["rows"][0], first);
    assert_eq!(
        (&sheet["rows"][1]["wrong"], &sheet["rows"][1]["text"]),
        (&Value::Null, &json!("hello there"))
    );
    let foot = [
        button("button", "rerun", "Compare again", false, "plain"),
        button("button", "use", "Use for this language", false, "primary"),
    ];
    assert_eq!(buttons(&p["foot"]), foot);
}

#[test]
fn a_local_pick_shows_in_its_place_with_no_service_so_a_click_by_place_ticks_it() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let pick = |n: &str, service, tick| ComparePick {
        name: name(n),
        service,
        tick,
    };
    let sheet = VoiceSheet::Compare(CompareSheet::Ready {
        models: 2,
        device: DeviceLabel::Auto(DeviceName::Cpu),
        mic: CompareMic::Closed,
        picks: vec![
            pick("Parakeet", None, true),
            pick("Whisper", Some(groq()), false),
        ],
        find: Some(FindRow::default()),
        send: Vec::new(),
        text: Some(0),
        missing: false,
    });
    let p = panel_json(&rig, &heard, panel(sheet));
    let picks = json!([
        {"name": "Parakeet", "service": "", "said": "Parakeet", "tick": true},
        {"name": "Whisper", "service": "Groq", "said": "Whisper, Groq", "tick": false},
    ]);
    assert_eq!(p["sheet"]["picks"], picks);
}
