//! Try again over a text that only the bar holds: whatever ends it with no new text, the bar that was there comes back.
//! A kept text shows the note as before, as History has it.

use super::*;

/// How a Try again ends with no text of its own.
type End = fn(&mut Rig) -> Vec<Out>;

/// The first piece of the second try, then the job's end.
fn dies_after_a_piece(rig: &mut Rig) -> Vec<Out> {
    let text = secret("bon");
    rig.tell(SpeechNote::Piece { index: 0, text });
    rig.tell(SpeechNote::Fault(SpeechError::Gone))
}

/// Each end, and whether the recording is still held after it.
const ENDS: [(&str, End, bool); 6] = [
    ("Cancel", |rig| rig.bar(BarButton::Cancel), true),
    ("the gear", |rig| rig.on(In::Opening), true),
    ("nothing written", |rig| rig.write(&[]), true),
    ("a dead job", |rig| fault(rig, SpeechError::Gone), false),
    ("a dead job after a piece", dies_after_a_piece, false),
    ("no memory", |rig| fault(rig, SpeechError::Memory), false),
];

fn fault(rig: &mut Rig, error: SpeechError) -> Vec<Out> {
    rig.tell(SpeechNote::Fault(error))
}

/// A rig whose text went into no box, as none was in front, and whose History is off unless `kept`.
fn on_the_bar(kept: bool) -> Rig {
    let mut rig = if kept { Rig::new() } else { unkept() };
    rig.field(FieldKind::None, 0);
    rig.dictate("bonjour Maya");
    rig
}

#[test]
fn the_only_text_comes_back_with_its_line_and_can_be_copied() {
    for (why, end, held) in ENDS {
        let mut rig = on_the_bar(false);
        rig.again();
        assert_eq!(rig.shown(), VoiceBar::Transcribing, "{why}");
        let out = end(&mut rig);
        assert!(ask(&out).is_none() && kept(&out).is_empty(), "{why}");
        assert_eq!(line(&rig), Some(BarHint::NoFieldHere), "{why}");
        assert_eq!(rig.flow.can_again(), held, "{why}");
        stays(&mut rig, "bonjour Maya");
    }
}

#[test]
fn a_try_again_that_was_cancelled_can_be_clicked_again() {
    let mut rig = on_the_bar(false);
    rig.again();
    rig.bar(BarButton::Cancel);
    assert!(matches!(calls(&rig.again())[..], [RunCall::Again(_)]));
    rig.write(&["bonsoir Maya"]);
    stays(&mut rig, "bonsoir Maya");
}

#[test]
fn with_no_model_left_the_only_text_stays_as_it_is() {
    let mut rig = on_the_bar(false);
    let none = Err(Lack::Missing { bytes: BYTES });
    rig.book.0.insert("fr".into(), none);
    assert_eq!(calls(&rig.again()), []);
    assert_eq!(line(&rig), Some(BarHint::NoFieldHere));
    stays(&mut rig, "bonjour Maya");
}

#[test]
fn over_a_text_that_history_keeps_the_note_shows_as_before() {
    let mut rig = on_the_bar(true);
    rig.again();
    rig.bar(BarButton::Cancel);
    let cancelled = (BarHint::Cancelled, Some(BarButton::Anyway));
    assert_eq!(note(&rig.shown()), Some(cancelled));
    let mut rig = on_the_bar(true);
    rig.again();
    fault(&mut rig, SpeechError::Gone);
    assert_eq!(note(&rig.shown()), Some((BarHint::Fault, None)));
}

/// Dots tell nothing and cannot be copied, so the reason is worth more.
#[test]
fn a_passwords_dots_give_way_to_the_reason() {
    let mut rig = Rig::new();
    rig.field(FieldKind::Password, BOX);
    let out = rig.dictate("hunter2");
    answer(&mut rig, &ask(&out).unwrap(), 0, false);
    rig.again();
    fault(&mut rig, SpeechError::Gone);
    assert_eq!(note(&rig.shown()), Some((BarHint::Fault, None)));
}
