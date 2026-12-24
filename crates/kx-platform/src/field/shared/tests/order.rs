//! The order of the looks: the one at the start, two at the same time, and events that wait for one.

use super::super::super::script::El;
use super::*;
use kx_module_api::Redacted;
use kx_module_api::ports::{FieldEnds, FieldRead};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Instant;

/// How long a thread of these tests may take; a wait, never a sleep.
const LONG: Duration = Duration::from_secs(5);
/// How long the first look may stay inside the system, time enough for another to overtake it if it could.
const HELD: Duration = Duration::from_millis(100);

/// A desk whose first look says it began, then waits for `go`, `held` at most; it names the old box, and every later look
/// the new one.
struct Slow {
    held: Duration,
    began: Sender<()>,
    go: Mutex<Option<Receiver<()>>>,
    looks: Mutex<usize>,
}

impl Slow {
    /// The desk, what tells that its first look began, and what lets it end.
    fn new(held: Duration) -> (Self, Receiver<()>, Sender<()>) {
        let (began, inside) = mpsc::channel();
        let (end, go) = mpsc::channel();
        let desk = Self {
            held,
            began,
            go: Mutex::new(Some(go)),
            looks: Mutex::default(),
        };
        (desk, inside, end)
    }
}

impl Probe for Slow {
    type El = El;

    fn ours(&self, el: &El) -> bool {
        el.0
    }

    fn change(&self, el: &El) -> Option<FieldChange> {
        el.1
    }
}

impl Reader for Slow {
    fn focused(&self) -> Result<El, FieldError> {
        *lock(&self.looks) += 1;
        let first = lock(&self.go).take();
        let Some(go) = first else {
            return Ok(other(FieldKind::Text, 2));
        };
        let _ = self.began.send(());
        let _ = go.recv_timeout(self.held);
        Ok(other(FieldKind::Password, 1))
    }

    fn before_cursor(&self, _: &El, _: u8, _: Instant) -> Result<FieldRead, FieldError> {
        Ok(FieldRead {
            kind: FieldKind::Unknown,
            text: None::<Redacted<String>>,
        })
    }

    fn ends_with(&self, _: &El, _: &str, _: Instant) -> Result<FieldEnds, FieldError> {
        Ok(FieldEnds::new(FieldKind::Unknown, None))
    }
}

#[test]
fn a_miss_before_the_look_at_the_start_never_throws_its_answer_away() {
    let rig = Rig::new();
    let desk = Desk::on(Err(FieldError::TimedOut));
    rig.shared.heard(&desk, &other(FieldKind::None, 2));
    desk.put(Ok(other(FieldKind::Text, 1)));
    rig.shared.look(&desk);
    let told = [FieldChange::UNSEEN, change(FieldKind::Text, 1)];
    assert_eq!(rig.heard(), told);
}

#[test]
fn the_look_at_the_start_after_an_event_tells_the_box_in_front_now() {
    let rig = Rig::new();
    let desk = Desk::on(Ok(other(FieldKind::Text, 1)));
    rig.shared.heard(&desk, &other(FieldKind::None, 2));
    desk.put(Ok(other(FieldKind::Password, 3)));
    rig.shared.look(&desk);
    let told = [change(FieldKind::Text, 1), change(FieldKind::Password, 3)];
    assert_eq!(rig.heard(), told);
}

#[test]
fn a_miss_at_the_start_is_made_good_too() {
    let rig = Rig::new();
    let desk = Desk::on(Err(FieldError::Refused));
    rig.shared.look(&desk);
    desk.put(Ok(other(FieldKind::Text, 1)));
    assert!(rig.waited(&desk));
    assert_eq!(rig.shared.kind(), FieldKind::Text);
}

#[test]
fn a_later_look_never_overtakes_one_still_inside_the_system() {
    let rig = Rig::new();
    let (desk, inside, _end) = Slow::new(HELD);
    thread::scope(|scope| {
        scope.spawn(|| rig.shared.look(&desk));
        assert_eq!(inside.recv_timeout(LONG), Ok(()));
        scope.spawn(|| rig.shared.look(&desk));
    });
    let told = [change(FieldKind::Password, 1), change(FieldKind::Text, 2)];
    assert_eq!(rig.heard(), told, "the last look is told last");
}

#[test]
fn an_event_that_finds_another_waiting_leaves_the_look_to_it() {
    let rig = Rig::new();
    let (desk, inside, end) = Slow::new(LONG);
    let by = Instant::now() + LONG;
    thread::scope(|scope| {
        scope.spawn(|| rig.shared.look(&desk));
        assert_eq!(inside.recv_timeout(LONG), Ok(()));
        scope.spawn(|| rig.shared.heard(&desk, &other(FieldKind::Text, 2)));
        while !rig.shared.waits.load(Ordering::SeqCst) && Instant::now() < by {
            thread::yield_now();
        }
        for _ in 0..3 {
            rig.shared.heard(&desk, &other(FieldKind::Text, 2));
        }
        let _ = end.send(());
    });
    assert_eq!(*lock(&desk.looks), 2, "one inside, one for all that came");
    assert_eq!(rig.shared.kind(), FieldKind::Text);
}
