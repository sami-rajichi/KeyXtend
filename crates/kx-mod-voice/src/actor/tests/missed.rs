//! A text written while the system named no box: the box is looked at again first, so a password box found gets dots and
//! no place in History, and with no answer the text is typed but not kept. A watch that does not run keeps no text out.

use std::sync::Arc;

use kx_module_api::ports::{
    FieldError, FieldKind, MAX_BLOB_BYTES, SpeechError, SpeechNote, VoiceBar, VoiceText,
};
use kx_module_api::{Redacted, Zeroizing};

use super::rig::Rig;
use crate::store::Store;

/// A rig whose box in front, of `kind`, the system does not name.
fn missed(kind: FieldKind) -> Rig {
    let mut rig = Rig::new();
    rig.fake.field.miss();
    rig.fake.field.move_unheard(kind);
    rig.pump();
    rig
}

/// How many texts History holds.
pub(super) fn kept(rig: &Rig) -> usize {
    let store = Store::open(Arc::new(rig.fake.shelf.clone()), MAX_BLOB_BYTES);
    store.unwrap().history.entries().len()
}

/// What the Text bar shows.
fn shown(rig: &Rig) -> VoiceText {
    match rig.bar() {
        VoiceBar::Text(text) => text.text,
        other => panic!("no Text bar: {other:?}"),
    }
}

#[test]
fn a_password_box_found_after_a_miss_gets_dots_and_no_place_in_history() {
    let mut rig = missed(FieldKind::Password);
    rig.speak("hunter2");
    assert_eq!(rig.fake.field.looks(), 1, "once, for the text");
    assert_eq!(rig.asks().len(), 1, "typed into it");
    assert_eq!((shown(&rig), kept(&rig)), (VoiceText::Masked, 0));
}

#[test]
fn a_text_box_found_after_a_miss_keeps_its_text() {
    let mut rig = missed(FieldKind::Text);
    rig.speak("hello");
    assert_eq!((rig.asks().len(), kept(&rig)), (1, 1));
}

#[test]
fn a_text_for_a_box_nobody_names_is_typed_and_not_kept_until_one_is_named() {
    let mut rig = missed(FieldKind::Text);
    rig.fake.field.fail_reads(FieldError::TimedOut);
    rig.speak("hello");
    assert_eq!((rig.asks().len(), kept(&rig)), (1, 0));
    rig.fake.field.focus(FieldKind::Text);
    rig.pump();
    rig.speak("again");
    assert_eq!(kept(&rig), 1);
}

#[test]
fn a_watch_that_never_started_leaves_the_text_typed_and_kept() {
    let mut rig = missed(FieldKind::Text);
    rig.fake.field.fail_reads(FieldError::Unavailable);
    rig.speak("hello");
    assert_eq!((rig.asks().len(), kept(&rig)), (1, 1));
}

#[test]
fn a_watch_that_ended_after_a_miss_keeps_the_later_texts() {
    let mut rig = missed(FieldKind::Text);
    rig.fake.field.fail_reads(FieldError::TimedOut);
    rig.speak("hello");
    assert_eq!(kept(&rig), 0);
    rig.fake.field.fail_reads(FieldError::Unavailable);
    rig.speak("again");
    assert_eq!(kept(&rig), 1);
}

#[test]
fn the_pieces_of_a_broken_run_look_at_the_box_too() {
    let mut rig = missed(FieldKind::Password);
    rig.listen();
    rig.key();
    let text = Redacted::new(Zeroizing::new("hunter2".to_owned()));
    rig.tell(SpeechNote::Piece { index: 0, text });
    rig.tell(SpeechNote::Fault(SpeechError::Gone));
    assert_eq!((shown(&rig), kept(&rig)), (VoiceText::Masked, 0));
}
