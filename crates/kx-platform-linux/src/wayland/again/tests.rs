use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;

/// A wait no test sits out.
const LONG: Duration = Duration::from_secs(3600);

/// Wants a device that never comes, again and again, until `done`.
fn want_until(again: &Again, done: impl Fn() -> bool) {
    while !done() {
        again.want(|| false, LONG);
        thread::yield_now();
    }
}

#[test]
fn a_thread_that_asks_already_is_left_alone() {
    let again = Again::default();
    again.want(|| false, LONG);
    assert_eq!(*again.now(), State::Busy, "no wait, no second ask");
}

#[test]
fn a_key_wakes_the_rest_and_waits_for_its_device() {
    let (again, ready) = (Arc::new(Again::default()), Arc::new(AtomicBool::new(false)));
    let rests = {
        let (again, ready) = (Arc::clone(&again), Arc::clone(&ready));
        thread::spawn(move || {
            let woken = again.rest();
            ready.store(true, Ordering::SeqCst);
            again.told();
            woken
        })
    };
    let there = || ready.load(Ordering::SeqCst);
    while !there() {
        again.want(there, LONG);
        thread::yield_now();
    }
    assert!(rests.join().unwrap());
}

#[test]
fn an_ask_that_fails_lets_the_key_go_at_once_and_the_next_key_asks_anew() {
    let (again, asks) = (Arc::new(Again::default()), Arc::new(AtomicU32::new(0)));
    let rests = {
        let (again, asks) = (Arc::clone(&again), Arc::clone(&asks));
        thread::spawn(move || {
            while again.rest() {
                asks.fetch_add(1, Ordering::SeqCst);
            }
        })
    };
    want_until(&again, || asks.load(Ordering::SeqCst) >= 2);
    again.end();
    rests.join().unwrap();
}

#[test]
fn a_rest_is_not_broken_by_a_device_that_is_ready_and_ends_with_the_last_handle() {
    let again = Arc::new(Again::default());
    let rests = {
        let again = Arc::clone(&again);
        thread::spawn(move || again.rest())
    };
    while *again.now() != State::Resting {
        thread::yield_now();
    }
    again.want(|| true, LONG);
    again.told();
    assert_eq!(*again.now(), State::Resting);
    again.end();
    assert!(!rests.join().unwrap());
    assert!(!again.rest(), "over for good");
}
