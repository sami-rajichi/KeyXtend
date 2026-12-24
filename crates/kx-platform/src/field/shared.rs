//! What the focus handler, the run and the watch's thread share: the box told last, the module's callbacks until the run
//! drops, and a look that got no answer, which is made again.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kx_module_api::Clock;
use kx_module_api::ports::{FieldChange, FieldKind};

use super::run::{Ask, Job, Tell};
use super::sight::Sight;
use super::{Probe, Reader};
use crate::lock;

/// The message of the line logged with the focus counts when a run ends.
const STOPPED: &str = "focused box watch stopped";

/// The module's callback for each move of the caret.
pub(super) type Moved = Box<dyn Fn() + Send>;

/// The box told last, how many boxes were told, how many of them were that same box again, how often the system named
/// none, whether it named the last, and whether the watch failed to start.
struct State {
    last: FieldChange,
    named: u64,
    again: u64,
    unseen: u64,
    sight: Sight,
    dead: bool,
}

/// How often a box was told, the same one again, and none named.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Counts {
    pub(super) told: u64,
    pub(super) again: u64,
    pub(super) unseen: u64,
}

/// What the focus handler, the run and the watch's thread share: the state, and the callbacks until the run drops.
pub struct Shared {
    state: Mutex<State>,
    tell: Mutex<Option<Tell>>,
    moved: Mutex<Option<Moved>>,
    /// Held from a look at the focus until it is told, so the last look is told last.
    turn: Mutex<()>,
    /// A look waits for `turn`, so it will be newer than any event that comes meanwhile.
    waits: AtomicBool,
    /// Wakes the watch's thread, until the run drops.
    jobs: Mutex<Option<Sender<Job>>>,
    /// The time the looks after a miss go by.
    clock: Arc<dyn Clock>,
    /// The wait before each look made by itself after a miss.
    gaps: &'static [Duration],
}

impl Shared {
    /// The shared part of a watch that tells `tell` and wakes its thread through `jobs`, before any box; after a miss it
    /// looks again by `clock`, once after each of `gaps`.
    pub(super) fn new(
        tell: Tell,
        jobs: Sender<Job>,
        clock: Arc<dyn Clock>,
        gaps: &'static [Duration],
    ) -> Self {
        let last = FieldChange {
            kind: FieldKind::None,
            box_id: 0,
        };
        let state = State {
            last,
            named: 0,
            again: 0,
            unseen: 0,
            sight: Sight::Named,
            dead: false,
        };
        Self {
            state: Mutex::new(state),
            tell: Mutex::new(Some(tell)),
            moved: Mutex::default(),
            turn: Mutex::default(),
            waits: AtomicBool::new(false),
            jobs: Mutex::new(Some(jobs)),
            clock,
            gaps,
        }
    }

    /// Keeps and tells box `el`, which took the focus, for a system with no one to ask; focus in our own process keeps
    /// the last box.
    pub fn moved<P: Probe>(&self, probe: &P, el: &P::El) {
        let _turn = lock(&self.turn);
        self.name(probe, el, 0);
    }

    /// Hears that `el` says it took the focus, and tells the box the system names. Programs behind the front one say it
    /// too, such as a browser with no window, so `el` alone proves nothing.
    pub fn heard<R: Reader>(&self, reader: &R, el: &R::El) {
        if !reader.ours(el) {
            self.look(reader);
        }
    }

    /// Asks the system which box has the focus and tells it. A look that already waits for its turn will be newer than this
    /// one, so it is left to that.
    pub fn look<R: Reader>(&self, reader: &R) {
        if self.waits.swap(true, Ordering::SeqCst) {
            return;
        }
        let _turn = lock(&self.turn);
        self.waits.store(false, Ordering::SeqCst);
        self.see(reader, 0);
    }

    /// Looks again when a missed look is due, on the watch's thread.
    pub(super) fn again<R: Reader>(&self, reader: &R) {
        let _turn = lock(&self.turn);
        let due = lock(&self.state).sight.due(self.clock.now());
        if let Some(misses) = due {
            self.see(reader, misses);
        }
    }

    /// How long the watch's thread waits before it looks again; `None` while no look is due, as on an idle keyboard.
    pub(super) fn wait(&self) -> Option<Duration> {
        lock(&self.state).sight.wait(self.clock.now())
    }

    /// The user typed or clicked: while the box is unnamed and no look is coming, the watch's thread looks once more.
    pub(super) fn nudge(&self) {
        let now = self.clock.now();
        let due = lock(&self.state).sight.nudge(self.gaps, now);
        if due {
            self.wake();
        }
    }

    /// Tells that the caret moved in box `el`, which has the focus, unless it is ours; only to a run that asked.
    pub fn caret<P: Probe>(&self, probe: &P, el: &P::El) {
        if let Some(moved) = lock(&self.moved).as_ref()
            && !probe.ours(el)
        {
            moved();
        }
    }

    /// From now on also tells `moved` each move of the caret.
    pub(super) fn hear_caret(&self, moved: Moved) {
        *lock(&self.moved) = Some(moved);
    }

    /// Marks the watch dead after the step `why` failed at start-up: it logs and tells `Unknown` once, and no read
    /// or look runs from then on. That is no miss.
    pub fn fail(&self, why: &'static str) {
        let tell = lock(&self.tell);
        let mut state = lock(&self.state);
        if state.dead {
            return;
        }
        tracing::warn!(cause = why, "no field watch: every box reads as unknown");
        state.dead = true;
        state.sight = Sight::Named;
        state.last.kind = FieldKind::Unknown;
        let change = state.last;
        drop(state);
        if let Some(tell) = tell.as_ref() {
            tell(change);
        }
    }

    /// The kind of the box told last; `Unknown` once the watch is dead.
    pub fn kind(&self) -> FieldKind {
        lock(&self.state).last.kind
    }

    /// Whether the watch failed to start.
    pub(super) fn dead(&self) -> bool {
        lock(&self.state).dead
    }

    /// The counts so far.
    pub(super) fn counts(&self) -> Counts {
        let state = lock(&self.state);
        Counts {
            told: state.named,
            again: state.again,
            unseen: state.unseen,
        }
    }

    /// Lets go of the callbacks and the thread, so nothing is told, kept or looked at from now on, and logs the counts:
    /// many told `again` mean a program says over and over that it took the focus.
    pub(super) fn stop(&self) {
        let gone = (
            lock(&self.tell).take(),
            lock(&self.moved).take(),
            lock(&self.jobs).take(),
        );
        drop(gone);
        let Counts {
            told,
            again,
            unseen,
        } = self.counts();
        tracing::info!(told, again, unseen, "{STOPPED}");
    }

    /// Looks at the box with the focus and tells it, while there is someone to tell; a look with no answer is a miss after
    /// `misses` others. The caller holds `turn`.
    fn see<R: Reader>(&self, reader: &R, misses: usize) {
        if lock(&self.tell).is_none() || self.dead() {
            return;
        }
        match reader.focused() {
            Ok(el) => self.name(reader, &el, misses),
            Err(_) => self.missed(misses),
        }
    }

    /// Tells box `el`, or a miss after `misses` others when it does not say what it is; one of ours keeps the last box.
    fn name<P: Probe>(&self, probe: &P, el: &P::El, misses: usize) {
        if probe.ours(el) {
            lock(&self.state).sight = Sight::Named;
        } else if let Some(change) = probe.change(el) {
            self.told(change);
        } else {
            self.missed(misses);
        }
    }

    /// Keeps `change` as the box with focus and tells it; a dead watch or a dropped run does neither.
    fn told(&self, change: FieldChange) {
        let tell = lock(&self.tell);
        let Some(tell) = tell.as_ref() else {
            return;
        };
        let mut state = lock(&self.state);
        if state.dead {
            return;
        }
        state.again += u64::from(state.named > 0 && state.last == change);
        state.named += 1;
        state.last = change;
        state.sight = Sight::Named;
        drop(state);
        tell(change);
    }

    /// The system named no box, after `misses` others in a row: the box is unknown until a later look names it, and one of
    /// a password stays one, as with no answer a box only closes.
    fn missed(&self, misses: usize) {
        let tell = lock(&self.tell);
        let Some(tell) = tell.as_ref() else {
            return;
        };
        let mut state = lock(&self.state);
        if state.dead {
            return;
        }
        state.unseen += 1;
        state.sight = state.sight.missed(misses, self.gaps, self.clock.now());
        let closes = state.last != FieldChange::UNSEEN && state.last.kind != FieldKind::Password;
        if closes {
            state.last = FieldChange::UNSEEN;
        }
        drop(state);
        if closes {
            tell(FieldChange::UNSEEN);
        }
        self.wake();
    }

    /// Wakes the watch's thread, so it waits anew for the next look that is due.
    fn wake(&self) {
        if let Some(jobs) = lock(&self.jobs).as_ref() {
            // Only a thread that ended misses this, and it looks no more.
            let _ = jobs.send(Job(Ask::Wake));
        }
    }
}

#[cfg(test)]
mod tests;
