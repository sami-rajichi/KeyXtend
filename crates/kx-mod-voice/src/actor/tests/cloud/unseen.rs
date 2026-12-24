//! A cloud dictation while nobody names the box in front: the box is looked at before the speech is sent, at Stop and
//! again at Try again and Transcribe anyway, not only before the text is written. With no answer nothing is sent.

use std::path::Path;

use kx_module_api::ports::{FieldError, FieldKind, PanelButton};

use super::super::fakes::{dir, english};
use super::super::missed::kept;
use super::*;

/// As `groq`, with English's model gone from this PC.
fn bare(fake: &Fakes, host: &mut FakeHost) {
    groq(fake, host);
    fake.files.vanish(&Path::new(&dir()).join(&english().file));
}

/// From now on the system names no box, and each look at the one in front gets no answer.
fn unseen(rig: &mut Rig) {
    rig.fake.field.miss();
    rig.fake.field.fail_reads(FieldError::TimedOut);
    rig.pump();
}

/// How many uploads began, and how often the box was looked at.
fn sent(rig: &Rig) -> (usize, usize) {
    (rig.fake.cloud.calls().runs.len(), rig.fake.field.looks())
}

/// Dictates on `setup`'s rig up to the hand-over, into a box nobody names.
fn dictated(setup: impl FnOnce(&Fakes, &mut FakeHost)) -> Rig {
    let mut rig = Rig::build(setup);
    unseen(&mut rig);
    rig.dictate();
    rig
}

#[test]
fn the_look_comes_before_the_upload_and_with_no_answer_the_local_model_writes() {
    let mut rig = dictated(groq);
    assert_eq!(sent(&rig), (0, 1));
    rig.writes("local");
    assert_eq!((rig.typed_texts(), kept(&rig)), (vec!["local".into()], 0));
}

#[test]
fn with_no_local_model_each_try_again_looks_and_sends_once_the_system_answers() {
    let mut rig = dictated(bare);
    rig.act(VoiceClick::Bar(BarButton::Again));
    assert_eq!(sent(&rig), (0, 2), "still no answer");
    let VoiceBar::Note(note) = rig.bar() else {
        panic!("a note shows");
    };
    let why = matches!(&note.hint, BarHint::Cloud { why, .. } if *why == CloudWhy::Unseen);
    assert!(why && note.act == Some(BarButton::Again), "{note:?}");
    rig.fake.field.heal_reads();
    rig.act(VoiceClick::Bar(BarButton::Again));
    assert_eq!(sent(&rig), (1, 3));
}

#[test]
fn transcribe_anyway_and_a_texts_try_again_look_before_they_send() {
    let mut rig = Rig::build(groq);
    rig.talk();
    rig.act(VoiceClick::Bar(BarButton::Cancel));
    rig.tell(SpeechNote::Done(done(0)));
    unseen(&mut rig);
    rig.act(VoiceClick::Bar(BarButton::Anyway));
    assert_eq!(sent(&rig), (0, 1), "Transcribe anyway");

    let mut rig = Rig::build(groq);
    rig.fake.cloud.script(vec![CloudAnswer::text("hello"); 2]);
    rig.dictate();
    unseen(&mut rig);
    rig.act(VoiceClick::Button(PanelButton::Again));
    assert_eq!(sent(&rig), (1, 1), "only the first");
}

#[test]
fn a_named_box_of_unknown_kind_such_as_a_terminal_goes_to_the_service_with_no_look() {
    let mut rig = Rig::build(groq);
    rig.fake.field.focus(FieldKind::Unknown);
    rig.pump();
    rig.dictate();
    assert_eq!(sent(&rig), (1, 0));
}
