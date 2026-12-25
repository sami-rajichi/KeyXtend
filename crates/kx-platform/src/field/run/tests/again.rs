//! The watch's own thread after a miss: it looks again by itself or at a letter, with no event, and serves reads
//! meanwhile; it ends with the run even while a look is due.

use super::super::super::attend;
use super::super::super::script::{Desk, El};
use super::*;

/// Waits that are over at once, so the thread's looks need no time.
const NOW: [Duration; 2] = [Duration::ZERO; 2];
/// A wait no test reaches.
const NEVER: [Duration; 1] = [Duration::from_secs(3_600)];

/// The front window's text box.
fn front() -> El {
    other(FieldKind::Text, 1)
}

/// A run whose thread attends `desk` with the waits `gaps`, its shared part, each change it told, and what tells that its
/// thread ended.
fn attended(
    desk: &Arc<Desk>,
    gaps: &'static [Duration],
) -> (
    Box<dyn FieldRun>,
    Arc<Shared>,
    Receiver<FieldChange>,
    Receiver<()>,
) {
    let (told, changes) = mpsc::channel();
    let (give, got) = mpsc::channel();
    let (ended, done) = mpsc::channel();
    let desk = Arc::clone(desk);
    let body = move |inbox: &Receiver<Job>, shared: &Arc<Shared>, _: FieldConfig| {
        let _ = give.send(Arc::clone(shared));
        attend(&*desk, inbox, shared);
        let _ = ended.send(());
    };
    let tell: Tell = Box::new(move |change| {
        let _ = told.send(change);
    });
    let cfg = FieldConfig {
        read_ms: LONG_MS,
        read_chars: CHARS,
    };
    let run = start(cfg, Arc::new(SteadyClock::new()), gaps, tell, body).unwrap();
    (run, got.recv_timeout(WAIT).unwrap(), changes, done)
}

#[test]
fn a_missed_look_is_made_again_by_the_thread_with_no_event() {
    let desk = Arc::new(Desk::on(Err(FieldError::TimedOut)));
    let (mut run, shared, changes, _) = attended(&desk, &NOW);
    shared.heard(&*desk, &front());
    assert_eq!(changes.recv_timeout(WAIT), Ok(FieldChange::UNSEEN));
    desk.put(Ok(front()));
    run.nudge();
    assert_eq!(changes.recv_timeout(WAIT), Ok(change(FieldKind::Text, 1)));
    assert_eq!(read(run.as_mut(), 2), Ok(Some("2 words".to_owned())));
}

#[test]
fn the_thread_ends_with_the_run_even_while_a_look_is_due() {
    let desk = Arc::new(Desk::on(Err(FieldError::TimedOut)));
    let (run, shared, changes, done) = attended(&desk, &NEVER);
    shared.heard(&*desk, &front());
    assert_eq!(changes.recv_timeout(WAIT), Ok(FieldChange::UNSEEN));
    drop(run);
    assert_eq!(done.recv_timeout(WAIT), Ok(()));
    assert_eq!(desk.looks(), 1);
}
