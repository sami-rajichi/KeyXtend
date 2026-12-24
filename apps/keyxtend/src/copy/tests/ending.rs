//! A later copy and a running copy that took Quit: it waits for the end, then ends a copy still stuck past the wait,
//! only once, and runs.

use super::*;

/// One try, then up to 21 ms for a copy that is ending, and 5 ms for a stuck copy it ends to go.
const ENDING: Reach = Reach {
    tries: 1,
    wait: Duration::from_millis(7),
    ending: Duration::from_millis(21),
    kill_wait: Duration::from_millis(5),
};

/// A copy in `session` that took Quit: it holds the session but no longer listens.
fn ending(session: &FakeInstance) -> Box<dyn Claim> {
    let mut claim = session.claim().unwrap();
    claim.listen(Box::new(|_| {})).unwrap();
    claim.deafen();
    claim
}

#[test]
fn a_copy_that_ends_within_the_wait_is_not_ended() {
    let session = FakeInstance::new();
    let mut held = Some(ending(&session));
    let mut pauses = Vec::new();
    let later = start(&session.clone(), Command::Show, ENDING, |d| {
        pauses.push(d);
        if pauses.len() == 2 {
            drop(held.take());
        }
    });
    assert!(matches!(later, Start::Run { ended: false, .. }));
    assert_eq!(pauses, [ENDING.wait; 2], "past its one try");
    assert!(session.sent().is_empty(), "nothing went to the ending copy");
    assert_eq!(session.ends(), 0);
}

#[test]
fn a_copy_stuck_after_quit_is_ended_after_the_wait_and_a_fresh_one_runs() {
    let session = FakeInstance::new();
    let _stuck = ending(&session);
    let mut pauses = Vec::new();
    let later = start(&session.clone(), Command::Show, ENDING, |d| pauses.push(d));
    assert!(matches!(later, Start::Run { ended: true, .. }));
    assert_eq!(pauses, [ENDING.wait; 3], "only once `ending` has passed");
    assert_eq!(session.ends(), 1);
    assert_eq!(session.sent(), []);
}

#[test]
fn a_stuck_copy_that_goes_late_is_waited_for_and_not_ended_again() {
    let session = FakeInstance::new();
    session.set_end_lingers(true);
    let mut stuck = Some(ending(&session));
    let seen = session.clone();
    let mut pauses = 0;
    let later = start(&session.clone(), Command::Show, ENDING, |_| {
        pauses += 1;
        if seen.ends() == 1 {
            drop(stuck.take());
        }
    });
    assert!(matches!(later, Start::Run { ended: true, .. }));
    assert_eq!((pauses, session.ends()), (4, 1), "one pause after the end");
}

/// Two starts reach the end of their wait together: the OS refuses the second, as that copy is already going.
#[test]
fn a_stuck_copy_another_start_is_ending_is_waited_for() {
    let session = FakeInstance::new();
    session.set_end_refused(true);
    let mut stuck = Some(ending(&session));
    let mut pauses = 0;
    let later = start(&session.clone(), Command::Show, ENDING, |_| {
        pauses += 1;
        if pauses == 4 {
            drop(stuck.take());
        }
    });
    assert!(matches!(later, Start::Run { ended: false, .. }));
    assert_eq!((pauses, session.ends()), (4, 0));
}

#[test]
fn a_stuck_copy_is_ended_only_once() {
    let session = FakeInstance::new();
    session.set_end_lingers(true);
    let _stuck = ending(&session);
    let mut pauses = Vec::new();
    let later = start(&session.clone(), Command::Show, ENDING, |d| pauses.push(d));
    assert!(matches!(later, Start::Unanswered(UiError::NoWindow)));
    assert_eq!(pauses, [ENDING.wait; 6], "the wait again, no more");
    assert_eq!(session.ends(), 1, "never a second time");
}

#[test]
fn a_copy_that_does_not_listen_yet_is_never_ended() {
    let session = FakeInstance::new();
    let _quiet = session.claim().unwrap();
    let later = start(&session.clone(), Command::Show, ENDING, |_| {});
    assert!(matches!(later, Start::Unanswered(UiError::NoWindow)));
    assert_eq!(session.ends(), 0);
}
