//! The lines a typed text may gain on the bar: typing stopped part way, and a Copy the clipboard refused (P11 task 24).

use super::*;
use kx_module_api::ports::{BarText, FieldError};

/// The Text bar shown.
fn shown_text(rig: &Rig) -> BarText {
    match rig.shown() {
        VoiceBar::Text(text) => text,
        other => panic!("no Text bar: {other:?}"),
    }
}

/// The keyboard's answer to `ask`: `count` characters typed, then it stopped.
fn stopped_at(rig: &mut Rig, ask: &TextAsk, count: u32) {
    let round = ask.round;
    rig.on(In::Typed(TextDone {
        round,
        count,
        ok: false,
        lacks: false,
    }));
}

#[test]
fn typing_stopped_part_way_says_so_and_keeps_copy() {
    let mut rig = Rig::new();
    let out = rig.dictate("bonjour");
    stopped_at(&mut rig, &ask(&out).unwrap(), 3);
    let shown = shown_text(&rig);
    assert_eq!(shown.hint, Some(BarHint::Stopped));
    assert!(!shown.undo, "Undo cannot erase a text typed in part");
    let out = rig.bar(BarButton::Copy);
    assert!(out.contains(&Out::Copy(secret("bonjour"))));
}

#[test]
fn a_text_nothing_of_which_was_typed_keeps_the_no_field_line() {
    let mut rig = Rig::new();
    let out = rig.dictate("bonjour");
    stopped_at(&mut rig, &ask(&out).unwrap(), 0);
    assert_eq!(shown_text(&rig).hint, Some(BarHint::NoField));
}

/// The lines the bar shows in `rig` once typing `bonjour` stopped part way, and once nothing of it was typed; History
/// keeps texts, or not, from each text on as `after` says.
fn lines(rig: &mut Rig, after: bool) -> [Option<BarHint>; 2] {
    let at_text = rig.book.4;
    [3, 0].map(|count| {
        rig.book.4 = at_text;
        let out = rig.dictate("bonjour");
        rig.book.4 = after;
        stopped_at(rig, &ask(&out).unwrap(), count);
        shown_text(rig).hint
    })
}

/// The lines of a text that is on the bar alone.
const HERE: [Option<BarHint>; 2] = [Some(BarHint::StoppedHere), Some(BarHint::NoFieldHere)];

#[test]
fn a_text_that_was_not_kept_never_points_to_history() {
    let mut hidden = Rig::with(VoiceSettings::from_defaults().unwrap(), true);
    assert_eq!(lines(&mut hidden, true), HERE, "a hidden run");
    let mut off = Rig::new();
    off.book.4 = false;
    assert_eq!(lines(&mut off, true), HERE, "History kept none then");
    let mut unnamed = Rig::new();
    unnamed.on(In::Field(FieldChange::UNSEEN));
    unnamed.on(In::Unseen(FieldError::TimedOut));
    assert_eq!(lines(&mut unnamed, true), HERE, "a box nobody named");
}

#[test]
fn a_text_that_was_kept_points_to_history_whatever_history_does_after() {
    let kept = [Some(BarHint::Stopped), Some(BarHint::NoField)];
    assert_eq!(lines(&mut Rig::new(), false), kept);
}

#[test]
fn with_no_box_and_no_history_the_first_line_shown_points_to_the_bar_alone() {
    let mut rig = Rig::new();
    rig.book.4 = false;
    rig.field(FieldKind::None, 0);
    let out = rig.dictate("bonjour");
    assert_eq!(kept(&out), []);
    let shown = out.iter().filter_map(|o| match o {
        Out::View(view) => Some(view.0.bar.clone()),
        _ => None,
    });
    let lines = shown.filter_map(|bar| match bar {
        VoiceBar::Text(text) => Some(text.hint),
        _ => None,
    });
    let lines: Vec<_> = lines.collect();
    assert_eq!(lines, HERE[1..], "no other line before it");
}

#[test]
fn a_refused_copy_shows_its_line_until_a_copy_goes_through() {
    let mut rig = Rig::new();
    rig.field(FieldKind::None, BOX);
    rig.dictate("bonjour");
    rig.bar(BarButton::Copy);
    rig.on(In::Copied(false));
    assert_eq!(shown_text(&rig).hint, Some(BarHint::CopyFailed));
    rig.bar(BarButton::Copy);
    rig.on(In::Copied(true));
    assert_eq!(
        shown_text(&rig).hint,
        Some(BarHint::NoField),
        "the line before"
    );
}

#[test]
fn a_refused_copy_gives_the_line_its_full_time_on_the_bar() {
    let mut rig = Rig::new();
    let settings = VoiceSettings::from_defaults().unwrap();
    rig.dictate_in("bonjour");
    let wait = u64::try_from(settings.done().as_millis()).unwrap();
    rig.wait(wait - 1);
    rig.on(In::Copied(false));
    rig.tick_after(1);
    assert_eq!(
        shown_text(&rig).hint,
        Some(BarHint::CopyFailed),
        "still shown"
    );
    rig.tick_after(wait);
    assert_eq!(rig.shown(), VoiceBar::Hidden);
}

#[test]
fn a_copy_answer_with_no_text_on_the_bar_changes_nothing() {
    let mut rig = Rig::new();
    let out = rig.on(In::Copied(false));
    assert_eq!(out, []);
    rig.key();
    rig.tell(SpeechNote::Stage(SpeechStage::Open));
    rig.on(In::Copied(false));
    assert!(matches!(rig.shown(), VoiceBar::Listening(_)));
}
