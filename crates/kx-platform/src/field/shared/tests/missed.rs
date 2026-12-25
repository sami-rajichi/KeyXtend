//! A look the system did not answer: the box is told as unknown at once, a password box stays one, and the watch looks
//! again a few times by itself, then once for each letter or click. A watch that failed to start missed nothing.

use super::*;

/// The front window's text box.
const FRONT: u64 = 1;

/// A desk with the text box in front, and a watch that was told it.
fn typing() -> (Desk, Rig) {
    let desk = Desk::on(Ok(other(FieldKind::Text, FRONT)));
    let rig = Rig::told(&desk);
    (desk, rig)
}

/// The next look gets no answer, and an event brings it.
fn miss(desk: &Desk, rig: &Rig) {
    desk.put(Err(FieldError::TimedOut));
    rig.shared.heard(desk, &other(FieldKind::None, 2));
}

#[test]
fn a_miss_is_made_good_by_the_watch_itself_with_no_new_event() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    assert_eq!(rig.shared.kind(), FieldKind::Unknown, "closed at once");
    assert!(rig.inbox.try_recv().is_ok(), "the thread is woken for it");
    desk.put(Ok(other(FieldKind::Text, FRONT)));
    rig.shared.again(&desk);
    assert_eq!(desk.looks(), 2, "not before its time");
    assert!(rig.waited(&desk));
    let front = change(FieldKind::Text, FRONT);
    assert_eq!(rig.heard(), [front, FieldChange::UNSEEN, front]);
    assert_eq!(rig.shared.wait(), None, "a named box is looked at no more");
}

#[test]
fn a_program_that_never_answers_costs_a_few_looks_and_one_for_each_letter() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    let mut waits = 0;
    while waits < 100 && rig.waited(&desk) {
        waits += 1;
    }
    assert_eq!(waits, GAPS.len(), "the looks by itself");
    for letters in 1..=3 {
        rig.shared.nudge();
        rig.shared.nudge();
        assert!(rig.waited(&desk) && !rig.waited(&desk));
        assert_eq!(desk.looks(), 2 + GAPS.len() + letters);
    }
    let told = [change(FieldKind::Text, FRONT), FieldChange::UNSEEN];
    assert_eq!(rig.heard(), told, "told once");
    assert_eq!(rig.shared.counts().unseen, 1 + 2 + 3);
}

#[test]
fn a_letter_after_the_last_look_by_itself_brings_the_box_back() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    while rig.waited(&desk) {}
    while rig.inbox.try_recv().is_ok() {}
    desk.put(Ok(other(FieldKind::Text, FRONT)));
    rig.shared.nudge();
    assert!(rig.inbox.try_recv().is_ok(), "the thread is woken for it");
    assert!(rig.waited(&desk));
    assert_eq!(rig.shared.kind(), FieldKind::Text);
}

#[test]
fn the_look_after_a_letter_waits_until_the_letter_is_in_the_box() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    while rig.waited(&desk) {}
    let looks = desk.looks();
    rig.shared.nudge();
    rig.shared.again(&desk);
    assert_eq!((desk.looks(), rig.shared.wait()), (looks, Some(GAPS[0])));
}

#[test]
fn a_program_that_keeps_talking_never_pushes_the_next_look_back() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    let step = Duration::from_millis(6);
    rig.clock.advance(step);
    miss(&desk, &rig);
    assert_eq!(rig.shared.wait(), Some(GAPS[0].saturating_sub(step)));
    rig.clock.advance(step);
    miss(&desk, &rig);
    assert_eq!(rig.shared.wait(), Some(Duration::ZERO), "due stays due");
    rig.shared.again(&desk);
    miss(&desk, &rig);
    assert_eq!(rig.shared.wait(), Some(GAPS[1]), "then the longer wait");
}

#[test]
fn a_box_that_takes_the_focus_during_anothers_looks_still_gets_its_own() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    assert!(rig.waited(&desk), "the first box's first look by itself");
    miss(&desk, &rig);
    assert!(rig.waited(&desk), "the look that was coming");
    desk.put(Ok(other(FieldKind::Text, 5)));
    assert!(rig.waited(&desk), "one more follows for the new box");
    assert_eq!(rig.shared.kind(), FieldKind::Text);
}

#[test]
fn a_watch_that_failed_to_start_missed_nothing_and_looks_at_nothing() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    let (looks, counts) = (desk.looks(), rig.shared.counts());
    rig.shared.fail("the OS client did not start");
    rig.shared.nudge();
    rig.shared.look(&desk);
    assert_eq!(rig.shared.wait(), None, "nothing is due");
    assert_eq!((desk.looks(), rig.shared.counts()), (looks, counts));
}

#[test]
fn a_letter_in_a_named_box_asks_and_wakes_nobody() {
    let (desk, rig) = typing();
    rig.shared.nudge();
    assert_eq!((desk.looks(), rig.shared.wait()), (1, None));
    assert!(rig.inbox.try_recv().is_err());
}

#[test]
fn a_miss_over_a_password_box_stays_locked_until_the_system_names_another() {
    let desk = Desk::on(Ok(other(FieldKind::Password, FRONT)));
    let rig = Rig::told(&desk);
    miss(&desk, &rig);
    assert_eq!(rig.shared.kind(), FieldKind::Password);
    let secret = change(FieldKind::Password, FRONT);
    assert_eq!(rig.heard(), [secret], "nothing opens it");
    desk.put(Ok(other(FieldKind::Text, 5)));
    assert!(rig.waited(&desk));
    assert_eq!(rig.heard(), [secret, change(FieldKind::Text, 5)]);
}

#[test]
fn an_element_that_does_not_say_what_it_is_counts_as_a_miss() {
    let (desk, rig) = typing();
    desk.put(Ok(silent()));
    rig.shared.heard(&desk, &other(FieldKind::Text, FRONT));
    assert_eq!(rig.shared.kind(), FieldKind::Unknown);
    assert_eq!(rig.shared.counts().unseen, 1);
    desk.put(Ok(other(FieldKind::Text, FRONT)));
    assert!(rig.waited(&desk));
    assert_eq!(rig.shared.kind(), FieldKind::Text);
}

#[test]
fn a_sender_that_does_not_say_what_it_is_is_asked_again_where_only_it_can_tell() {
    let (desk, rig) = typing();
    rig.shared.moved(&Script, &silent());
    assert_eq!(rig.shared.kind(), FieldKind::Unknown);
    assert!(rig.waited(&desk));
    assert_eq!(rig.shared.kind(), FieldKind::Text);
}

#[test]
fn our_own_focus_after_a_miss_ends_the_looks() {
    let (desk, rig) = typing();
    miss(&desk, &rig);
    desk.put(Ok(own(FieldKind::Text, 9)));
    assert!(rig.waited(&desk));
    assert_eq!(rig.shared.wait(), None);
    assert_eq!(rig.shared.kind(), FieldKind::Unknown);
}
