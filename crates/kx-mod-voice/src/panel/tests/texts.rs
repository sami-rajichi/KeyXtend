//! Compare's set texts (Compare texts design, decisions 1, 2 and 4): it opens on the first text the list's language
//! has not read, a tap picks one while no run is open, the run keeps its place, a language the ui has no texts for
//! speaks freely, and the note shows while a model on this PC that knows the language is not downloaded.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    BarButton, CompareSheet, LayoutChanged, LayoutId, SpeechNote, VoiceClick, VoiceSheet, VoiceTab,
};

use super::super::rig::{READS, Rig, cpu, row};
use super::Do;
use super::aim::arabic;
use crate::compare::Act;
use crate::compare::tests::{SET, done};
use crate::counts::{Board, Score};
use crate::models::table;

/// The models in the folder, both knowing English.
const HELD: [&str; 2] = ["parakeet-v3-q8", "whisper-small-q5km"];

/// Compare's picked text and note, as drawn.
fn drawn(rig: &mut Rig) -> (Option<u8>, bool) {
    match rig.view().unwrap().sheet {
        VoiceSheet::Compare(CompareSheet::Ready { text, missing, .. }) => (text, missing),
        other => panic!("not ready: {other:?}"),
    }
}

/// A run of text `text` in `lang`, kept.
fn board(lang: &str, text: u8) -> Board {
    let score = Score {
        model: row(HELD[0]).print,
        wrong: Some(1),
        words: 20,
        wait_ms: 900,
        mb: 800,
    };
    Board {
        lang: lang.into(),
        text,
        day: kx_module_api::ports::Date::new(2026, 12, 1).unwrap(),
        auto: true,
        card: None,
        scores: vec![score],
    }
}

/// English in front, `HELD` in the folder and English's texts `read` kept, on Compare.
fn on_compare(read: &[u8]) -> Rig {
    let mut rig = Rig::foldered();
    rig.holds(&HELD.map(row));
    for &text in read {
        rig.scores.put(board("en", text));
    }
    rig.click(&VoiceClick::Open(VoiceTab::Compare));
    rig
}

/// Start on the text at `at`.
fn start(rig: &mut Rig, at: u8) -> Vec<Do> {
    let set = Redacted::new(SET.to_owned());
    rig.click(&VoiceClick::Compare { set, at })
}

/// A German layout, a language the ui has no texts for.
pub(super) fn german() -> LayoutChanged {
    LayoutChanged {
        id: LayoutId::new(3),
        iso: "de".into(),
        name: "Deutsch".into(),
        rtl: false,
    }
}

#[test]
fn compare_opens_on_the_first_text_this_language_has_not_read() {
    assert_eq!(drawn(&mut on_compare(&[])).0, Some(0));
    assert_eq!(drawn(&mut on_compare(&[0, 1, 3])).0, Some(2));
    let all: Vec<u8> = (0..READS).collect();
    assert_eq!(
        drawn(&mut on_compare(&all)).0,
        Some(0),
        "all read: the first"
    );
}

#[test]
fn another_languages_texts_do_not_count_and_its_list_picks_again() {
    let mut rig = on_compare(&[0]);
    rig.scores.put(board("ar", 1));
    assert_eq!(drawn(&mut rig).0, Some(1));
    rig.front = arabic();
    assert_eq!(drawn(&mut rig).0, Some(0), "Arabic read only its second");
}

#[test]
fn a_tap_picks_a_text_and_the_run_keeps_its_place() {
    let mut rig = on_compare(&[]);
    assert!(rig.click(&VoiceClick::Text(3)).is_empty());
    assert_eq!(drawn(&mut rig).0, Some(3));
    let out = start(&mut rig, 3);
    assert!(
        matches!(out[..], [Do::Compare(Act::Open { .. })]),
        "{out:?}"
    );
    assert_eq!(rig.panel.compare().plan().map(|p| p.text), Some(3));
}

#[test]
fn a_tap_while_a_run_is_open_changes_nothing() {
    let mut rig = on_compare(&[]);
    let take = match start(&mut rig, 1)[..] {
        [Do::Compare(Act::Open { take, .. })] => take,
        ref out => panic!("no start: {out:?}"),
    };
    assert!(rig.click(&VoiceClick::Text(4)).is_empty());
    assert_eq!(drawn(&mut rig).0, Some(1), "the run's text");
    rig.panel.compare_note(take, SpeechNote::Heard);
    rig.click(&VoiceClick::Bar(BarButton::Stop));
    for _ in 0..=HELD.len() {
        rig.panel.compare_note(take, done(0, 0));
    }
    assert!(
        !rig.panel.compare().results().is_empty(),
        "its results show"
    );
    assert!(rig.click(&VoiceClick::Text(4)).is_empty());
    rig.click(&VoiceClick::Button(
        kx_module_api::ports::PanelButton::Rerun,
    ));
    assert_eq!(drawn(&mut rig).0, Some(1), "Compare again keeps its text");
}

#[test]
fn a_place_past_the_list_picks_nothing_and_starts_nothing() {
    let mut rig = on_compare(&[]);
    rig.click(&VoiceClick::Text(READS));
    assert_eq!(drawn(&mut rig).0, Some(0));
    assert!(start(&mut rig, READS).is_empty());
}

#[test]
fn a_start_with_no_words_at_a_texts_place_starts_nothing() {
    let mut rig = on_compare(&[]);
    for words in ["", " \n"] {
        let set = Redacted::new(words.to_owned());
        assert!(
            rig.click(&VoiceClick::Compare { set, at: 1 }).is_empty(),
            "{words:?}"
        );
    }
    assert!(
        rig.panel.compare().plan().is_none(),
        "no run marks the text read"
    );
}

#[test]
fn a_language_with_no_texts_has_no_list_and_speaks_freely() {
    let mut rig = on_compare(&[]);
    rig.front = german();
    assert_eq!(drawn(&mut rig).0, None);
    assert!(rig.click(&VoiceClick::Text(1)).is_empty());
    let set = Redacted::new(String::new());
    let out = rig.click(&VoiceClick::Compare { set, at: 0 });
    assert!(
        matches!(out[..], [Do::Compare(Act::Open { .. })]),
        "{out:?}"
    );
    assert_eq!(rig.panel.compare().plan().map(|p| p.text), Some(0));
}

#[test]
fn the_note_shows_while_a_model_that_knows_the_language_is_not_downloaded() {
    let mut rig = on_compare(&[]);
    assert!(drawn(&mut rig).1);
    start(&mut rig, 0);
    assert!(!drawn(&mut rig).1, "never during a run");
    let mut rig = on_compare(&[]);
    rig.holds(&table().unwrap().order("en").rows);
    assert!(!drawn(&mut rig).1, "every model that knows English is here");
}

#[test]
fn a_model_too_large_for_this_pc_asks_for_no_download() {
    let mut rig = on_compare(&[]);
    rig.devices = vec![cpu(1)];
    assert!(!drawn(&mut rig).1);
}
