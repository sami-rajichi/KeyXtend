use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The longest a test waits for the worker's answer; it never sleeps.
const WAIT: Duration = Duration::from_secs(10);

/// A rest no test outlives.
const LONG: Duration = Duration::from_secs(3600);

/// A desk whose worker counts its calls in its own state, and rests long after a slow answer.
fn desk(wait: Duration) -> Desk<u32> {
    Desk::start(wait, LONG).unwrap()
}

/// A count of the jobs that ran, and a job that bumps it.
fn counted() -> (
    Arc<AtomicUsize>,
    impl FnOnce(&mut u32) -> Result<(), Fault> + Send + 'static,
) {
    let ran = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&ran);
    (ran, move |_: &mut u32| {
        seen.fetch_add(1, Ordering::SeqCst);
        Ok(())
    })
}

#[test]
fn each_answer_comes_from_the_one_worker_and_its_state_stays() {
    let desk = desk(WAIT);
    let bump = |n: &mut u32| {
        *n += 1;
        Ok(*n)
    };
    assert_eq!(desk.ask(bump), Ok(1));
    assert_eq!(
        desk.ask(bump),
        Ok(2),
        "the same state, so one connection a run"
    );
}

#[test]
fn a_store_the_user_unlocks_later_is_asked_again() {
    let desk = desk(WAIT);
    for fault in [Fault::Locked, Fault::NoService, Fault::NoCollection] {
        assert_eq!(
            desk.ask(move |_| Err::<(), _>(fault)),
            Err(GuardError::Unavailable)
        );
    }
    let (ran, job) = counted();
    assert_eq!(desk.ask(job), Ok(()));
    assert_eq!(ran.load(Ordering::SeqCst), 1);
}

#[test]
fn a_fault_drops_the_state_so_the_next_call_opens_the_store_anew() {
    let desk = desk(WAIT);
    let bump = |n: &mut u32| {
        *n += 1;
        Ok(*n)
    };
    assert_eq!(desk.ask(bump), Ok(1));
    assert_eq!(
        desk.ask(|_| Err::<(), _>(Fault::Other)),
        Err(GuardError::Unavailable)
    );
    assert_eq!(desk.ask(bump), Ok(1), "a fresh state");
}

#[test]
fn a_slow_store_is_asked_again_once_its_rest_is_over() {
    let desk: Desk<u32> = Desk::start(WAIT, Duration::ZERO).unwrap();
    assert_eq!(
        desk.ask(|_| Err::<(), _>(Fault::Slow)),
        Err(GuardError::Unavailable)
    );
    let (ran, job) = counted();
    assert_eq!(desk.ask(job), Ok(()));
    assert_eq!(ran.load(Ordering::SeqCst), 1);
}

#[test]
fn a_worker_slower_than_the_wait_rests_and_costs_no_second_wait() {
    let desk = desk(Duration::ZERO);
    let (release, gate) = mpsc::channel::<()>();
    let stuck = move |_: &mut u32| {
        let _ = gate.recv();
        Ok(())
    };
    assert_eq!(desk.ask(stuck), Err(GuardError::Unavailable));
    let (ran, job) = counted();
    assert_eq!(desk.ask(job), Err(GuardError::Unavailable));
    drop(release);
    assert_eq!(ran.load(Ordering::SeqCst), 0, "never queued");
}

#[test]
fn a_missing_key_is_refused_each_time_and_never_remembered() {
    let desk = desk(WAIT);
    assert_eq!(
        desk.ask(|_| Err::<(), _>(Fault::NoItem)),
        Err(GuardError::Refused)
    );
    let (ran, job) = counted();
    assert_eq!(desk.ask(job), Ok(()));
    assert_eq!(ran.load(Ordering::SeqCst), 1);
}

#[test]
fn a_worker_that_panics_is_unavailable_and_never_hangs() {
    let desk = desk(WAIT);
    assert_eq!(
        desk.ask(|_| -> Result<(), Fault> { panic!("a bug in a call") }),
        Err(GuardError::Unavailable)
    );
    let (ran, job) = counted();
    assert_eq!(desk.ask(job), Err(GuardError::Unavailable));
    assert_eq!(ran.load(Ordering::SeqCst), 0);
}
