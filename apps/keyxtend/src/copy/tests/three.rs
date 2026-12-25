//! Three starts in a row while the running copy hangs, as somebody who clicks again and again makes them: one ends it
//! and runs, the others hand their command to that one, and no new copy is ever ended.

use super::hanging::{HANGS, silent};
use super::*;
use std::cell::Cell;
use std::sync::Barrier;
use std::thread;

/// How many pauses each start's thread makes beside the others, more than any start needs; past them it runs alone, so
/// a fault ends the test instead of holding it.
const ROUNDS: usize = 60;

/// Starts three copies for `command` in `session`, each after its number of pauses in `after`, all pausing together.
/// The one that runs hears later copies `deaf` pauses after it claimed.
fn three(session: &FakeInstance, command: Command, after: [usize; 3], deaf: usize) -> [Start; 3] {
    let beat = Arc::new(Barrier::new(after.len()));
    let threads = after.map(|late| {
        let (session, beat) = (session.clone(), Arc::clone(&beat));
        thread::spawn(move || {
            let round = Cell::new(0);
            let pause = || {
                if round.get() < ROUNDS {
                    beat.wait();
                }
                round.set(round.get() + 1);
            };
            (0..late).for_each(|_| pause());
            let mut copy = start(&session, command, HANGS, |_| pause());
            if let Start::Run { claim, .. } = &mut copy {
                (0..deaf).for_each(|_| pause());
                answers(claim);
            }
            while round.get() < ROUNDS {
                pause();
            }
            copy
        })
    });
    threads.map(|t| t.join().unwrap())
}

#[test]
fn three_starts_while_a_copy_hangs_leave_one_new_copy_and_end_only_the_old_one() {
    for command in [Command::Show, Command::Settings] {
        for after in [[0, 0, 0], [0, 1, 2], [0, 2, 3], [0, 3, 3]] {
            for deaf in 0..=2 {
                let session = FakeInstance::new();
                let _hangs = silent(&session);
                let copies = three(&session, command, after, deaf);
                let ran = copies.iter().filter(|c| matches!(c, Start::Run { .. }));
                assert_eq!(ran.count(), 1, "{command:?} {after:?} {deaf}");
                let done = copies.iter().filter(|c| matches!(c, Start::Done));
                assert_eq!(done.count(), 2, "{command:?} {after:?} {deaf}");
                assert_eq!(session.ends(), 1, "only the old one");
                assert!(session.claim().is_err(), "the new copy holds the session");
            }
        }
    }
}
