//! Compare through the panel: the ready models of the language in front, ticked; Start records once, the bar's Stop
//! runs each model in turn; the results tick to use one; nothing starts while a dictation runs.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    BarButton, CompareMic, ComparePick, CompareSheet, DeviceLabel, DeviceName, FindRow, ModelChip,
    PanelButton, RunStep, SpeechNote, SpeechStage, VoiceClick, VoiceSheet, VoiceTab,
};
use kx_module_api::{Secret, Zeroizing};

use super::super::rig::{Rig, row};
use super::Do;
use crate::compare::Act;
use crate::compare::tests::{SET, done};
use crate::flow::RunCall;

/// The Compare page as shown.
fn sheet(rig: &mut Rig) -> CompareSheet {
    match rig.view().unwrap().sheet {
        VoiceSheet::Compare(sheet) => sheet,
        other => panic!("not Compare: {other:?}"),
    }
}

/// The rig on the Compare page with Parakeet and Whisper Small in the folder.
fn on_compare() -> Rig {
    let mut rig = Rig::foldered();
    rig.holds(&[row("parakeet-v3-q8"), row("whisper-small-q5km")]);
    rig.click(&VoiceClick::Open(VoiceTab::Compare));
    rig
}

fn set() -> Redacted<String> {
    Redacted::new(SET.to_owned())
}

fn piece(text: &str) -> SpeechNote {
    let text: Secret = Redacted::new(Zeroizing::new(text.to_owned()));
    SpeechNote::Piece { index: 0, text }
}

/// Starts the run and stops the recording once speech was heard, giving its id.
fn recorded(rig: &mut Rig) -> u32 {
    let out = rig.click(&VoiceClick::Compare { set: set(), at: 0 });
    let [Do::Compare(Act::Open { take, ask })] = &out[..] else {
        panic!("{out:?}");
    };
    assert_eq!(ask.model, None, "the recording loads no model");
    let take = *take;
    rig.panel.compare_note(take, SpeechNote::Heard);
    let stop = rig.click(&VoiceClick::Bar(BarButton::Stop));
    assert_eq!(
        stop,
        [Do::Compare(Act::Run {
            take,
            call: RunCall::Stop
        })]
    );
    take
}

/// Row `id`'s model as Compare lists it, on this PC and ticked.
fn ticked(id: &str) -> ComparePick {
    ComparePick {
        name: Redacted::new(row(id).name.clone()),
        service: None,
        tick: true,
    }
}

#[test]
fn the_compare_page_names_the_ready_models_and_where_they_run() {
    let mut rig = on_compare();
    let ready = |mic| CompareSheet::Ready {
        models: 2,
        device: DeviceLabel::Auto(DeviceName::Cpu),
        mic,
        picks: vec![ticked("parakeet-v3-q8"), ticked("whisper-small-q5km")],
        find: (mic == CompareMic::Closed).then(|| FindRow {
            chips: vec![ModelChip::All, ModelChip::Local],
            ..FindRow::default()
        }),
        send: Vec::new(),
        text: Some(0),
        missing: mic == CompareMic::Closed,
    };
    assert_eq!(sheet(&mut rig), ready(CompareMic::Closed));
    let out = rig.click(&VoiceClick::Compare { set: set(), at: 0 });
    let [Do::Compare(Act::Open { take, .. })] = &out[..] else {
        panic!("no open: {out:?}");
    };
    let take = *take;
    let cancel = [PanelButton::Back, PanelButton::Close, PanelButton::Cancel];
    let preparing = sheet(&mut rig);
    assert_eq!(
        preparing,
        ready(CompareMic::Opening),
        "no ask to read before the microphone opens"
    );
    assert_eq!(rig.view().unwrap().acts, cancel);
    rig.panel
        .compare_note(take, SpeechNote::Stage(SpeechStage::Open));
    assert_eq!(sheet(&mut rig), ready(CompareMic::Reading), "read now");
    assert_eq!(rig.view().unwrap().acts, cancel);
}

#[test]
fn each_model_writes_in_turn_then_one_result_is_used() {
    let mut rig = on_compare();
    let take = recorded(&mut rig);
    let first = rig.panel.compare_note(take, done(0, 800));
    assert!(matches!(
        &first[..],
        [Do::Compare(Act::Run {
            call: RunCall::Again(_),
            ..
        })]
    ));
    let CompareSheet::Running { at, of, rows, .. } = sheet(&mut rig) else {
        panic!("not running");
    };
    assert_eq!(
        (at, of, rows[0].step, rows[1].step),
        (1, 2, RunStep::Writing, RunStep::Waiting)
    );
    rig.panel.compare_note(take, piece(SET));
    rig.panel.compare_note(take, done(1_000, 800));
    rig.panel.compare_note(
        take,
        piece("The evening rain leaves at quarter past seven."),
    );
    let last = rig.panel.compare_note(take, done(2_000, 800));
    assert!(last.iter().any(|d| matches!(d, Do::Compare(Act::Save(_)))));
    used_second(&mut rig);
}

#[test]
fn a_model_that_failed_shows_failed_while_the_next_writes() {
    let mut rig = on_compare();
    let take = recorded(&mut rig);
    rig.panel.compare_note(take, done(0, 800));
    let fault = SpeechNote::Fault(kx_module_api::ports::SpeechError::BadFile);
    rig.panel.compare_note(take, fault);
    let CompareSheet::Running { at, rows, .. } = sheet(&mut rig) else {
        panic!("not running");
    };
    assert_eq!(
        (at, rows[0].step, rows[1].step),
        (2, RunStep::Failed, RunStep::Writing)
    );
}

/// The results show numbers, never texts, and Use on the second writes its pick for English.
fn used_second(rig: &mut Rig) {
    let small = row("whisper-small-q5km");
    let CompareSheet::Results { rows, .. } = sheet(rig) else {
        panic!("no results");
    };
    let wrong: Vec<_> = rows.iter().map(|r| (r.wrong, r.text.is_none())).collect();
    assert_eq!(
        wrong,
        [(Some(0), true), (Some(2), true)],
        "numbers, never texts"
    );
    rig.click(&VoiceClick::Row(1));
    let out = rig.click(&VoiceClick::Button(PanelButton::Use));
    let Some(Do::Set(_, picks)) = out.first() else {
        panic!("{out:?}");
    };
    assert_eq!(
        picks.get("en").and_then(|v| v.as_str()),
        Some(small.id.as_str())
    );
}

#[test]
fn back_while_recording_cancels_the_run() {
    let mut rig = on_compare();
    rig.click(&VoiceClick::Compare { set: set(), at: 0 });
    let out = rig.click(&VoiceClick::Button(PanelButton::Back));
    assert!(out.iter().any(|d| matches!(
        d,
        Do::Compare(Act::Run {
            call: RunCall::Cancel,
            ..
        })
    )));
    assert!(!rig.panel.compare().busy());
}

#[test]
fn nothing_starts_while_a_dictation_runs() {
    let mut rig = on_compare();
    rig.dictating = true;
    assert!(
        rig.click(&VoiceClick::Compare { set: set(), at: 0 })
            .is_empty()
    );
}

#[test]
fn nothing_heard_shows_its_note() {
    let mut rig = on_compare();
    rig.click(&VoiceClick::Compare { set: set(), at: 0 });
    rig.click(&VoiceClick::Bar(BarButton::Stop));
    assert_eq!(
        rig.view().unwrap().note,
        Some(kx_module_api::ports::BarHint::Nothing)
    );
}
