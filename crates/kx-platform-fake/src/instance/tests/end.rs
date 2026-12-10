//! Ending a copy stuck after Quit: only one that stopped listening is ended, and that frees the session.

use super::*;
use std::time::Duration;

/// The fake ends at once, so its wait is never used.
const WAIT: Duration = Duration::ZERO;

#[test]
fn a_copy_that_took_quit_is_ended_and_frees_the_session() {
    let running = FakeInstance::new();
    let later = running.clone();
    let mut claim = running.claim().unwrap();
    claim.listen(Box::new(|_| {})).unwrap();
    claim.deafen();
    assert_eq!(later.end_stuck(WAIT), Ok(()));
    assert_eq!(later.ends(), 1);
    assert!(later.claim().is_ok(), "the session is free");
    drop(claim);
    assert!(later.claim().is_ok(), "its drop frees nothing more");
}

#[test]
fn a_copy_that_listens_or_does_not_yet_is_never_ended() {
    let running = FakeInstance::new();
    assert_eq!(running.end_stuck(WAIT), Err(UiError::NoWindow), "none runs");
    let mut claim = running.claim().unwrap();
    assert_eq!(running.end_stuck(WAIT), Err(UiError::NoWindow), "quiet");
    claim.listen(Box::new(|_| {})).unwrap();
    assert_eq!(running.end_stuck(WAIT), Err(UiError::NoWindow), "listening");
    assert_eq!(running.ends(), 0);
    assert!(matches!(running.claim(), Err(Running)), "still held");
}
