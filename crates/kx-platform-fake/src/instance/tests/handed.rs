//! What a later copy sees of a command it handed over, and the end of a copy that never answers.

use super::*;
use kx_platform::ui::Reply;
use std::time::Duration;

/// The fake ends at once, so its wait is never used.
const WAIT: Duration = Duration::ZERO;

/// The answers a listener keeps for later.
type Kept = Arc<Mutex<Vec<Answer>>>;

/// A running copy in `session` that keeps each answer instead of giving it.
fn keeps(session: &FakeInstance) -> (Box<dyn Claim>, Kept) {
    let kept = Kept::default();
    let into = Arc::clone(&kept);
    let mut claim = session.claim().unwrap();
    claim
        .listen(Box::new(move |a| into.lock().unwrap().push(a.answer)))
        .unwrap();
    (claim, kept)
}

#[test]
fn a_command_is_taken_once_its_own_answer_is_given() {
    let session = FakeInstance::new();
    let (_claim, kept) = keeps(&session);
    let mut first = session.hand(Command::Show).unwrap();
    let mut second = session.hand(Command::Settings).unwrap();
    assert_eq!(
        (first.reply(), second.reply()),
        (Reply::Waiting, Reply::Waiting)
    );
    kept.lock().unwrap().remove(1).give();
    assert_eq!(
        (first.reply(), second.reply()),
        (Reply::Waiting, Reply::Taken)
    );
}

#[test]
fn an_answer_dropped_tells_nothing() {
    let session = FakeInstance::new();
    let (_claim, kept) = keeps(&session);
    let mut handed = session.hand(Command::Show).unwrap();
    kept.lock().unwrap().clear();
    assert_eq!(handed.reply(), Reply::Waiting);
}

#[test]
fn a_copy_that_stops_hearing_or_goes_is_gone() {
    let session = FakeInstance::new();
    let (mut claim, _kept) = keeps(&session);
    let mut handed = session.hand(Command::Quit).unwrap();
    claim.deafen();
    assert_eq!(handed.reply(), Reply::Gone, "deaf");
    drop(claim);
    let _next = keeps(&session);
    assert_eq!(handed.reply(), Reply::Gone, "another copy now runs");
    assert_eq!(handed.end(WAIT), Err(UiError::NoWindow), "never that one");
    assert_eq!(session.ends(), 0);
}

#[test]
fn an_older_copy_counts_as_having_taken_it() {
    let session = FakeInstance::new();
    session.set_older(true);
    let _running = keeps(&session);
    assert_eq!(
        session.hand(Command::Show).unwrap().reply(),
        Reply::Taken,
        "it gives no answer"
    );
}

#[test]
fn a_copy_that_never_answers_can_be_ended_and_frees_the_session() {
    let session = FakeInstance::new();
    let (_claim, _kept) = keeps(&session);
    let handed = session.hand(Command::Show).unwrap();
    session.set_end_refused(true);
    assert_eq!(handed.end(WAIT), Err(UiError::NoWindow), "refused");
    session.set_end_refused(false);
    assert_eq!(handed.end(WAIT), Ok(()));
    assert_eq!(session.ends(), 1);
    assert!(session.claim().is_ok(), "the session is free");
}
