//! The kept answer: read here the first time, then again through the spawner, one read at a time.

use super::super::fresh::{Fresh, Spawn};
use std::cell::{Cell, RefCell};

thread_local! {
    /// The reads a test spawner holds until the test runs them.
    static HELD: RefCell<Vec<Box<dyn FnOnce() + Send>>> = RefCell::new(Vec::new());
    /// How often a refusing spawner was asked.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

/// Runs the read at once.
fn now(job: Box<dyn FnOnce() + Send>) -> bool {
    job();
    true
}

/// Holds the read until the test runs it.
fn hold(job: Box<dyn FnOnce() + Send>) -> bool {
    HELD.with(|h| h.borrow_mut().push(job));
    true
}

/// Starts nothing, as when no thread starts.
fn refuse(_: Box<dyn FnOnce() + Send>) -> bool {
    ASKED.with(|n| n.set(n.get() + 1));
    false
}

fn fresh(spawn: Spawn) -> Fresh<u32> {
    Fresh::new(spawn)
}

#[test]
fn the_first_answer_is_read_here_and_later_ones_come_after_the_caller() {
    let f = fresh(now);
    assert_eq!(f.get(|| 1), 1);
    assert_eq!(
        f.get(|| 2),
        1,
        "the caller takes the answer before the new read"
    );
    assert_eq!(f.get(|| 3), 2);
}

#[test]
fn one_read_at_a_time_runs_through_the_spawner() {
    let f = fresh(hold);
    assert_eq!(f.get(|| 1), 1);
    assert_eq!(f.get(|| 2), 1);
    assert_eq!(f.get(|| 3), 1, "a read is under way, so none starts");
    let held: Vec<_> = HELD.with(|h| h.borrow_mut().drain(..).collect());
    assert_eq!(held.len(), 1);
    for job in held {
        job();
    }
    assert_eq!(f.get(|| 4), 2);
}

#[test]
fn a_read_that_cannot_start_is_tried_again_next_time() {
    let f = fresh(refuse);
    assert_eq!(f.get(|| 1), 1);
    assert_eq!(f.get(|| 2), 1);
    assert_eq!(f.get(|| 3), 1);
    assert_eq!(ASKED.with(Cell::get), 2);
}

#[test]
fn our_own_change_is_the_last_answer_at_once() {
    let f = fresh(now);
    f.set(1);
    assert_eq!(f.get(|| 2), 1);
    f.set(3);
    assert_eq!(f.get(|| 4), 3);
}
