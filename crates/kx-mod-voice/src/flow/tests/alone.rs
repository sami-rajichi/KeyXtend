//! A text the bar alone holds never fades: neither while the keyboard still types it nor once it did not go in whole
//! and nothing else keeps it, nor after Undo insert, nor when Try again fails. Only Close or a new dictation ends it; a
//! kept text and a password's dots still fade.

mod again;

use super::close::done_ms;
use super::*;
use kx_module_api::ports::FieldError;

/// How many times the fade's time a text is left alone here.
const FAR: u64 = 100;

/// A rig whose texts nothing keeps, as History is off.
fn unkept() -> Rig {
    let mut rig = Rig::new();
    rig.book.4 = false;
    rig
}

/// The keyboard answers `ask`: `count` characters went in, and it stopped there unless `ok`.
fn answer(rig: &mut Rig, ask: &TextAsk, count: u32, ok: bool) {
    let round = ask.round;
    rig.on(In::Typed(TextDone {
        round,
        count,
        ok,
        lacks: false,
    }));
}

/// The line under the text shown, if any.
fn line(rig: &Rig) -> Option<BarHint> {
    match rig.shown() {
        VoiceBar::Text(text) => text.hint,
        other => panic!("no Text bar: {other:?}"),
    }
}

/// `text` is still on `rig`'s bar far past the fade's time, and Copy still gives it.
fn stays(rig: &mut Rig, want: &str) {
    rig.tick_after(done_ms() * FAR);
    assert_eq!(text(&rig.shown()).as_deref(), Some(want));
    let out = rig.bar(BarButton::Copy);
    assert!(out.contains(&Out::Copy(secret(want))), "still copyable");
}

#[test]
fn an_unkept_text_stopped_part_way_stays_far_beyond_the_fade_and_can_still_be_copied() {
    let mut rig = unkept();
    let out = rig.dictate("bonjour Maya");
    answer(&mut rig, &ask(&out).unwrap(), 3, false);
    assert_eq!(line(&rig), Some(BarHint::StoppedHere));
    assert_eq!(rig.flow.deadline(), None, "nothing wakes to end it");
    stays(&mut rig, "bonjour Maya");
    let out = rig.bar(BarButton::Close);
    assert_eq!(calls(&out), [RunCall::Close], "the recording goes too");
    assert_eq!(rig.shown(), VoiceBar::Hidden);
}

#[test]
fn an_unkept_text_that_met_no_box_stays_until_a_new_dictation() {
    let mut silent = Rig::new();
    silent.on(In::Field(FieldChange::UNSEEN));
    silent.on(In::Unseen(FieldError::TimedOut));
    let hidden = Rig::with(VoiceSettings::from_defaults().unwrap(), true);
    for (mut rig, why) in [(unkept(), "off"), (hidden, "hidden"), (silent, "no answer")] {
        let out = rig.dictate("bonjour");
        if let Some(ask) = ask(&out) {
            answer(&mut rig, &ask, 0, false);
        }
        assert_eq!(line(&rig), Some(BarHint::NoFieldHere), "{why}");
        stays(&mut rig, "bonjour");
        rig.dictate("bonsoir");
        assert_eq!(text(&rig.shown()).as_deref(), Some("bonsoir"), "{why}");
    }
}

#[test]
fn an_unkept_text_a_broken_run_left_stays_too() {
    let mut rig = unkept();
    rig.key();
    rig.speak();
    rig.key();
    rig.tell(SpeechNote::Piece {
        index: 0,
        text: secret("bonjour"),
    });
    rig.tell(SpeechNote::Fault(SpeechError::Gone));
    assert_eq!(line(&rig), Some(BarHint::Pieces));
    stays(&mut rig, "bonjour");
}

#[test]
fn try_agains_unkept_text_that_replaced_nothing_stays_though_no_line_says_so() {
    let mut rig = unkept();
    let out = rig.dictate("bonjour");
    answer(&mut rig, &ask(&out).unwrap(), 8, true);
    rig.on(In::Elsewhere);
    rig.again();
    assert!(ask(&rig.write(&["bonsoir"])).is_none());
    assert_eq!(line(&rig), None);
    stays(&mut rig, "bonsoir");
}

#[test]
fn an_unkept_text_that_undo_insert_took_out_of_the_box_stays() {
    for ok in [true, false] {
        let mut rig = unkept();
        rig.dictate_in("bonjour");
        let undo = ask(&rig.bar(BarButton::Undo)).unwrap();
        answer(&mut rig, &undo, 0, ok);
        stays(&mut rig, "bonjour");
    }
}

#[test]
fn an_answer_about_the_text_before_never_lets_the_new_one_fade() {
    let mut rig = unkept();
    let first = ask(&rig.dictate("bonjour")).unwrap();
    rig.again();
    assert!(ask(&rig.write(&["bonsoir"])).is_none(), "on the bar alone");
    answer(&mut rig, &first, 8, true);
    stays(&mut rig, "bonsoir");
}

#[test]
fn no_text_fades_while_the_keyboard_still_types_it_and_its_time_starts_at_the_end() {
    for kind in [FieldKind::Text, FieldKind::Password] {
        let mut rig = Rig::new();
        rig.field(kind, BOX);
        let out = rig.dictate("bonjour");
        rig.tick_after(done_ms() * FAR);
        assert!(matches!(rig.shown(), VoiceBar::Text(_)), "{kind:?}: typing");
        answer(&mut rig, &ask(&out).unwrap(), 8, true);
        rig.tick_after(done_ms() - 1);
        assert!(matches!(rig.shown(), VoiceBar::Text(_)), "{kind:?}: typed");
        rig.tick_after(1);
        assert_eq!(rig.shown(), VoiceBar::Hidden, "{kind:?}");
    }
}

#[test]
fn a_kept_text_that_stopped_gives_its_line_the_full_time_then_fades() {
    let mut rig = Rig::new();
    let out = rig.dictate("bonjour");
    rig.wait(done_ms() - 1);
    answer(&mut rig, &ask(&out).unwrap(), 3, false);
    rig.tick_after(done_ms() - 1);
    assert_eq!(line(&rig), Some(BarHint::Stopped));
    rig.tick_after(1);
    assert_eq!(rig.shown(), VoiceBar::Hidden, "History holds it");
}

#[test]
fn an_unkept_text_that_went_in_whole_and_a_passwords_dots_still_fade() {
    let mut whole = unkept();
    let out = whole.dictate("bonjour");
    answer(&mut whole, &ask(&out).unwrap(), 8, true);
    let mut dots = Rig::new();
    dots.field(FieldKind::Password, BOX);
    let out = dots.dictate("hunter2");
    answer(&mut dots, &ask(&out).unwrap(), 3, false);
    for mut rig in [whole, dots] {
        rig.tick_after(done_ms());
        assert_eq!(rig.shown(), VoiceBar::Hidden);
    }
}
