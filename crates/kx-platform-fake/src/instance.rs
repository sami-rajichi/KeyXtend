//! A fake of the one-running-copy port: copies share one fake session.
//! Like the adapter, the running copy hears commands in order, one at a time, outside the lock.

use crate::lock;
use kx_platform::ui::{Answer, Asked, Claim, Command, Handed, Instance, Running, UiError};
use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};
use std::time::Duration;

mod handed;

use handed::{FakeHanded, end};

/// Hears the commands a later copy hands over.
type OnCommand = Box<dyn Fn(Asked) + Send>;

/// How a test has the running copy behave.
#[derive(Clone, Copy, Default)]
struct Bent {
    /// An end leaves the session held until the claim drops.
    end_lingers: bool,
    /// No later copy may end it.
    end_refused: bool,
    /// It is an older version, which gives no answer.
    older: bool,
}

/// What the copies of one fake session share.
#[derive(Default)]
struct Session {
    /// The claim that holds the session, by number; `None` while no copy runs.
    holder: Option<u64>,
    /// How many claims were made; it numbers the next one.
    claims: u64,
    /// The running copy listens, as the adapter's copy has its command window.
    listening: bool,
    listener: Option<OnCommand>,
    /// Commands still to hear, oldest first, each with its ticket.
    queue: VecDeque<(Command, u64)>,
    /// How many commands were handed over, which numbers the next one's ticket, and the tickets answered.
    tickets: u64,
    answered: BTreeSet<u64>,
    /// The thread hearing commands now, if any.
    hearing: Option<ThreadId>,
    /// How many claim drops wait for that thread, so a test can see a drop wait.
    waiting: usize,
    sent: Vec<Command>,
    listen_error: Option<UiError>,
    /// The holder took Quit and stopped listening, as the adapter's copy shows its ending window.
    ending: bool,
    /// How many copies a later copy ended.
    ends: usize,
    bent: Bent,
}

/// The session, and its signal: hearing stopped, or a claim drop began to wait for it.
#[derive(Default)]
struct Shared {
    session: Mutex<Session>,
    idle: Condvar,
}

/// A fake user session; each clone is another copy of the app in it.
#[derive(Clone, Default)]
pub struct FakeInstance(Arc<Shared>);

impl FakeInstance {
    /// A session where no copy runs yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes later `listen` calls fail with `error`, or work again with `None`.
    pub fn set_listen_error(&self, error: Option<UiError>) {
        lock(&self.0.session).listen_error = error;
    }

    /// Every command that reached the running copy, oldest first.
    #[must_use]
    pub fn sent(&self) -> Vec<Command> {
        lock(&self.0.session).sent.clone()
    }

    /// How many times a later copy ended one stuck after Quit or hanging.
    #[must_use]
    pub fn ends(&self) -> usize {
        lock(&self.0.session).ends
    }

    /// Makes a later end leave the session held until the ended claim drops, as Windows may free it late.
    pub fn set_end_lingers(&self, on: bool) {
        lock(&self.0.session).bent.end_lingers = on;
    }

    /// Makes later ends fail, as for a copy the OS will not let this one end.
    pub fn set_end_refused(&self, on: bool) {
        lock(&self.0.session).bent.end_refused = on;
    }

    /// Makes the running copy an older version, which takes commands but gives no answer.
    pub fn set_older(&self, on: bool) {
        lock(&self.0.session).bent.older = on;
    }
}

impl fmt::Debug for FakeInstance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let session = lock(&self.0.session);
        f.debug_struct("FakeInstance")
            .field("claimed", &session.holder.is_some())
            .field("sent", &session.sent)
            .finish_non_exhaustive()
    }
}

impl Instance for FakeInstance {
    fn claim(&self) -> Result<Box<dyn Claim>, Running> {
        let mut session = lock(&self.0.session);
        if session.holder.is_some() {
            return Err(Running);
        }
        session.claims += 1;
        session.holder = Some(session.claims);
        let (shared, id) = (Arc::clone(&self.0), session.claims);
        Ok(Box::new(FakeClaim { shared, id }))
    }

    /// Reaches the running copy only once it listens, as the adapter finds it by its window.
    /// A command sent while another is heard, from any thread, waits its turn.
    fn hand(&self, command: Command) -> Result<Box<dyn Handed>, UiError> {
        let mut session = lock(&self.0.session);
        if !session.listening {
            return Err(UiError::NoWindow);
        }
        session.sent.push(command);
        session.tickets += 1;
        let handed = FakeHanded {
            shared: Arc::clone(&self.0),
            holder: session.holder,
            ticket: session.tickets,
        };
        session.queue.push_back((command, handed.ticket));
        if session.hearing.is_none() {
            session.hearing = Some(thread::current().id());
            hear(&self.0, session);
        }
        Ok(Box::new(handed))
    }

    /// Ends the holder only once it took Quit, freeing the session at once unless an end lingers; it never waits.
    fn end_stuck(&self, _wait: Duration) -> Result<(), UiError> {
        let session = lock(&self.0.session);
        if session.holder.is_none() || !session.ending {
            return Err(UiError::NoWindow);
        }
        end(session)
    }
}

/// Hears each waiting command outside the lock, then wakes a drop that waits; a listener set meanwhile wins.
fn hear<'a>(shared: &'a Arc<Shared>, mut session: MutexGuard<'a, Session>) {
    while let Some((command, ticket)) = session.queue.pop_front() {
        let holder = session.holder;
        let Some(on) = session.listener.take() else {
            break;
        };
        drop(session);
        let to = Arc::clone(shared);
        let answer = Answer::new(move || {
            lock(&to.session).answered.insert(ticket);
        });
        let _ = catch_unwind(AssertUnwindSafe(|| on(Asked { command, answer })));
        let mut now = lock(&shared.session);
        let stale = if now.holder == holder && now.listener.is_none() {
            now.listener = Some(on);
            None
        } else {
            Some(on)
        };
        drop(now);
        drop(stale);
        session = lock(&shared.session);
    }
    session.hearing = None;
    shared.idle.notify_all();
}

/// The running copy's claim; dropping it waits for a command being heard, then frees the session.
struct FakeClaim {
    shared: Arc<Shared>,
    id: u64,
}

impl Claim for FakeClaim {
    fn listen(&mut self, on: OnCommand) -> Result<(), UiError> {
        let mut session = lock(&self.shared.session);
        if let Some(error) = session.listen_error {
            return Err(error);
        }
        let earlier = session.listener.replace(on);
        session.listening = true;
        drop(session);
        drop(earlier);
        Ok(())
    }

    /// Closes the fake window as a drop does, keeping the session, and marks the copy as ending.
    fn deafen(&mut self) {
        let mut session = self.settled();
        if session.holder != Some(self.id) {
            return;
        }
        session.ending = true;
        let gone = deaf(&mut session);
        drop(session);
        drop(gone);
    }
}

impl FakeClaim {
    /// The session once no other thread hears a command, as the adapter joins its listener thread.
    fn settled(&self) -> MutexGuard<'_, Session> {
        let me = thread::current().id();
        let mut session = lock(&self.shared.session);
        let must_wait = session.hearing.is_some_and(|t| t != me);
        if must_wait {
            session.waiting += 1;
            self.shared.idle.notify_all();
        }
        while session.hearing.is_some_and(|t| t != me) {
            let waited = self.shared.idle.wait(session);
            session = waited.unwrap_or_else(PoisonError::into_inner);
        }
        if must_wait {
            session.waiting -= 1;
        }
        session
    }
}

/// Stops `session` listening and gives back its listener, which the caller drops outside the lock.
fn deaf(session: &mut Session) -> Option<OnCommand> {
    session.listening = false;
    session.queue.clear();
    session.listener.take()
}

impl Drop for FakeClaim {
    /// Waits while another thread hears a command, then frees the session.
    fn drop(&mut self) {
        let mut session = self.settled();
        if session.holder != Some(self.id) {
            return;
        }
        session.holder = None;
        session.ending = false;
        let gone = deaf(&mut session);
        drop(session);
        drop(gone);
    }
}

#[cfg(test)]
mod tests;
