//! A later copy and a running copy that hears its command: a late answer counts, no answer within the whole wait ends
//! that copy, and no command is handed over again while the first may still be carried out.

use super::*;
use kx_platform::ui::{Answer, Asked, Handed, Reply};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Two tries, then up to 21 ms for an answer or an end, and 5 ms for a copy it ends to go.
pub(super) const HANGS: Reach = Reach {
    tries: 2,
    wait: Duration::from_millis(7),
    ending: Duration::from_millis(21),
    kill_wait: Duration::from_millis(5),
};

/// The answers the running copy still owes.
pub(super) type Owed = Arc<Mutex<Vec<Answer>>>;

/// A copy in `session` that hears each command and owes its answer.
pub(super) fn silent(session: &FakeInstance) -> (Box<dyn Claim>, Owed) {
    let owed = Owed::default();
    let into = Arc::clone(&owed);
    let mut claim = session.claim().unwrap();
    let keep = move |a: Asked| into.lock().unwrap().push(a.answer);
    claim.listen(Box::new(keep)).unwrap();
    (claim, owed)
}

/// Starts a later copy that never waits and calls `at` with the number of each pause; gives how many there were too.
pub(super) fn later(
    session: &FakeInstance,
    command: Command,
    mut at: impl FnMut(usize),
) -> (Start, usize) {
    let mut pauses = 0;
    let start = start(&session.clone(), command, HANGS, |d| {
        assert_eq!(d, HANGS.wait);
        pauses += 1;
        at(pauses);
    });
    (start, pauses)
}

#[test]
fn a_late_answer_within_the_wait_counts_and_ends_nobody() {
    for command in Command::ALL {
        for late in 1..=3 {
            let session = FakeInstance::new();
            let (_claim, owed) = silent(&session);
            let (start, pauses) = later(&session, command, |n| {
                if n == late {
                    owed.lock().unwrap().remove(0).give();
                }
            });
            assert!(matches!(start, Start::Done), "{command:?} {late}");
            assert_eq!(pauses, late, "{command:?}");
            assert_eq!(session.sent(), [command], "handed over once");
            assert_eq!(session.ends(), 0, "{command:?} {late}");
        }
    }
}

#[test]
fn a_copy_that_never_answers_is_ended_after_the_whole_wait_and_this_one_runs() {
    for command in [Command::Show, Command::Settings] {
        let session = FakeInstance::new();
        let _hangs = silent(&session);
        let (start, pauses) = later(&session, command, |_| {});
        assert!(
            matches!(start, Start::Run { ended: true, .. }),
            "{command:?}"
        );
        assert_eq!(pauses, 3, "only once `ending` has passed");
        assert_eq!((session.ends(), session.sent()), (1, vec![command]));
    }
}

#[test]
fn quit_ends_a_copy_that_never_answers_and_starts_nothing() {
    let session = FakeInstance::new();
    let _hangs = silent(&session);
    let (start, pauses) = later(&session, Command::Quit, |_| {});
    assert!(matches!(start, Start::Done));
    assert_eq!((pauses, session.ends()), (3, 1));
    assert_eq!(session.sent(), [Command::Quit], "asked once");
    assert!(session.claim().is_ok(), "nothing kept the session");
}

#[test]
fn a_hanging_copy_it_may_not_end_is_left_and_told() {
    let session = FakeInstance::new();
    session.set_end_refused(true);
    let _hangs = silent(&session);
    let (start, pauses) = later(&session, Command::Settings, |_| {});
    assert!(matches!(start, Start::Unanswered(UiError::NoWindow)));
    assert_eq!((pauses, session.ends()), (4, 0), "and `kill_wait` more");
    assert_eq!(session.sent(), [Command::Settings], "never a second window");
}

/// Two starts reach the end of their wait together: the OS refuses the second, as that copy is already going.
#[test]
fn a_hanging_copy_another_start_is_ending_is_waited_for() {
    let session = FakeInstance::new();
    session.set_end_refused(true);
    let mut held = Some(silent(&session));
    let (start, pauses) = later(&session, Command::Show, |n| {
        if n == 4 {
            drop(held.take());
        }
    });
    assert!(matches!(start, Start::Run { ended: false, .. }));
    assert_eq!((pauses, session.ends()), (4, 0));
}

#[test]
fn a_hanging_copy_is_ended_once_and_waited_for_when_it_goes_late() {
    let session = FakeInstance::new();
    session.set_end_lingers(true);
    let (claim, _owed) = silent(&session);
    let mut held = Some(claim);
    let seen = session.clone();
    let (start, pauses) = later(&session, Command::Show, |_| {
        if seen.ends() == 1 {
            drop(held.take());
        }
    });
    assert!(matches!(start, Start::Run { ended: true, .. }));
    assert_eq!((pauses, session.ends()), (4, 1), "one pause after the end");
    assert_eq!(session.sent(), [Command::Show]);
}

#[test]
fn a_hanging_copy_that_does_not_go_is_not_ended_again() {
    let session = FakeInstance::new();
    session.set_end_lingers(true);
    let _hangs = silent(&session);
    let (start, pauses) = later(&session, Command::Show, |_| {});
    assert!(matches!(start, Start::Unanswered(UiError::NoWindow)));
    assert_eq!((pauses, session.ends()), (6, 1), "the wait again, no more");
    assert_eq!(session.sent(), [Command::Show]);
}

#[test]
fn an_older_version_that_gives_no_answer_counts_as_having_taken_it() {
    for command in Command::ALL {
        let session = FakeInstance::new();
        session.set_older(true);
        let _older = silent(&session);
        let (start, pauses) = later(&session, command, |_| {});
        assert!(matches!(start, Start::Done), "{command:?}");
        assert_eq!((pauses, session.ends()), (0, 0));
        assert_eq!(session.sent(), [command]);
    }
}

#[test]
fn quit_waits_until_the_copy_that_took_it_has_gone() {
    let session = FakeInstance::new();
    let (claim, _owed) = silent(&session);
    let mut held = Some(claim);
    let (start, pauses) = later(&session, Command::Quit, |n| match n {
        1 => held.as_mut().unwrap().deafen(),
        3 => drop(held.take()),
        _ => {}
    });
    assert!(matches!(start, Start::Done));
    assert_eq!((pauses, session.ends()), (3, 0));
    assert_eq!(session.sent(), [Command::Quit]);
}

#[test]
fn a_copy_that_sticks_after_this_quit_gets_the_whole_wait_from_there() {
    let session = FakeInstance::new();
    let (mut claim, _owed) = silent(&session);
    let (start, pauses) = later(&session, Command::Quit, |n| {
        if n == 2 {
            claim.deafen();
        }
    });
    assert!(matches!(start, Start::Done));
    assert_eq!((pauses, session.ends()), (5, 1), "two, then the whole wait");
    assert_eq!(session.sent(), [Command::Quit]);
}

#[test]
fn a_copy_that_ends_with_a_command_in_hand_leaves_the_session_to_this_one() {
    let session = FakeInstance::new();
    let (claim, _owed) = silent(&session);
    let mut held = Some(claim);
    let (start, _) = later(&session, Command::Settings, |n| match n {
        1 => held.as_mut().unwrap().deafen(),
        _ => drop(held.take()),
    });
    assert!(matches!(start, Start::Run { ended: false, .. }));
    assert_eq!(session.sent(), [Command::Settings]);
}

#[test]
fn a_command_whose_copy_went_is_handed_to_the_next_one() {
    let session = FakeInstance::new();
    let mut held = Some(silent(&session).0);
    let (start, pauses) = later(&session, Command::Show, |n| {
        if n == 1 {
            drop(held.take());
            let mut next = session.claim().unwrap();
            answers(&mut next);
            held = Some(next);
        }
    });
    assert!(matches!(start, Start::Done));
    assert_eq!(pauses, 1, "at once, so its own wait is whole");
    assert_eq!(session.sent(), [Command::Show; 2], "one for each copy");
    assert_eq!(session.ends(), 0);
}

#[test]
fn copies_that_come_and_go_for_ever_end_the_tries_and_none_is_ended() {
    let session = FakeInstance::new();
    let mut held = Some(silent(&session));
    let (start, pauses) = later(&session, Command::Show, |_| {
        drop(held.take());
        held = Some(silent(&session));
    });
    assert!(matches!(start, Start::Unanswered(UiError::NoWindow)));
    assert!(pauses < 10, "bounded: {pauses}");
    assert_eq!(session.sent(), [Command::Show; 2], "one for each try");
    assert_eq!(session.ends(), 0, "none had the whole wait");
}

/// A running copy with one reply written down for each look; the OS lets nobody end it.
struct Scripted {
    replies: Mutex<Vec<Reply>>,
    /// How often a later copy tried to end it.
    ends: Arc<AtomicUsize>,
}

impl Instance for Scripted {
    fn claim(&self) -> Result<Box<dyn Claim>, Running> {
        Err(Running)
    }

    fn hand(&self, _: Command) -> Result<Box<dyn Handed>, UiError> {
        let left = std::mem::take(&mut *self.replies.lock().unwrap()).into_iter();
        let ends = Arc::clone(&self.ends);
        let last = Reply::Waiting;
        Ok(Box::new(Script { left, last, ends }))
    }

    fn end_stuck(&self, _: Duration) -> Result<(), UiError> {
        Err(UiError::NoWindow)
    }
}

/// The replies left, and the last one given, which stays once no more are left.
struct Script {
    left: std::vec::IntoIter<Reply>,
    last: Reply,
    ends: Arc<AtomicUsize>,
}

impl Handed for Script {
    fn reply(&mut self) -> Reply {
        self.last = self.left.next().unwrap_or(self.last);
        self.last
    }

    fn end(&self, _: Duration) -> Result<(), UiError> {
        self.ends.fetch_add(1, Ordering::SeqCst);
        Err(UiError::NoWindow)
    }
}

/// Four looks find no answer in the whole wait; the next one comes right before the end, and one more after it failed.
#[test]
fn an_answer_that_comes_as_the_wait_ends_still_counts() {
    for (silent, tried) in [(4, 0), (5, 1)] {
        let mut replies = vec![Reply::Waiting; silent];
        replies.push(Reply::Taken);
        let ends = Arc::default();
        let running = Scripted {
            replies: Mutex::new(replies),
            ends: Arc::clone(&ends),
        };
        let mut pauses = 0;
        let later = start(&running, Command::Show, HANGS, |_| pauses += 1);
        assert!(matches!(later, Start::Done), "after {silent} looks");
        assert_eq!((pauses, ends.load(Ordering::SeqCst)), (3, tried));
    }
}
