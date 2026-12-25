//! Whatever a running copy does while a later one waits, no copy is ended before its whole wait, none more than once,
//! and none is handed the command twice.

use super::hanging::{HANGS, later, silent};
use super::*;
use kx_platform::ui::Answer;
use proptest::collection::vec;
use proptest::prelude::*;

/// The pauses a copy gets at least from its last change until it is ended.
const WHOLE: usize = 3;
/// More pauses than any start may take.
const BOUND: usize = 24;

/// What the running copy does in one pause of the later one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    Rest,
    Answers,
    StopsHearing,
    Goes,
    /// It goes, and another silent copy runs in its place.
    Replaced,
}

fn turn() -> impl Strategy<Value = Turn> {
    prop_oneof![
        4 => Just(Turn::Rest),
        1 => Just(Turn::Answers),
        2 => Just(Turn::StopsHearing),
        1 => Just(Turn::Goes),
        2 => Just(Turn::Replaced),
    ]
}

proptest! {
    #[test]
    fn no_copy_is_ended_early_or_twice_or_handed_a_command_twice(
        turns in vec(turn(), 0..12),
        command in proptest::sample::select(Command::ALL.to_vec()),
    ) {
        let session = FakeInstance::new();
        let mut held = Some(silent(&session));
        let (mut copies, mut hears, mut changed) = (1, true, 0);
        let (start, pauses) = later(&session, command, |n| {
            match (turns.get(n - 1).copied().unwrap_or(Turn::Rest), &mut held) {
                (Turn::Answers, Some((_, owed))) => {
                    owed.lock().unwrap().drain(..).for_each(Answer::give);
                }
                (Turn::StopsHearing, Some((claim, _))) if hears => {
                    claim.deafen();
                    (hears, changed) = (false, n);
                }
                (Turn::Goes, Some(_)) => held = None,
                // One for each try the reach allows.
                (Turn::Replaced, Some(_)) if copies < HANGS.tries => {
                    drop(held.take());
                    held = Some(silent(&session));
                    (copies, hears, changed) = (copies + 1, true, n);
                }
                _ => {}
            }
        });
        let ends = session.ends();
        prop_assert!(ends <= 1 && pauses < BOUND, "{ends} ends, {pauses} pauses");
        prop_assert!(ends == 0 || pauses - changed >= WHOLE, "ended early");
        prop_assert!(session.sent().len() <= usize::try_from(copies).unwrap());
        if let Start::Run { ended, .. } = start {
            prop_assert_eq!(ended, ends == 1, "it tells what it ended");
        }
    }
}
