//! One running copy per user session: the first copy claims the session and runs, and a later copy hands its command
//! to the running one and waits for its answer, or for its end. A copy that gives neither for the whole wait hangs, so
//! the later one ends it once and runs itself, but Quit starts nothing.

use kx_platform::ui::{Claim, Command, Instance, Running, UiError};
use kx_ui::UiSettings;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

mod way;

use way::Way;

/// How a later copy reaches the running one: how many tries, the pause between two tries, and how long it goes on
/// trying a copy that gives no answer or, as one that is ending, no longer hears.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Reach {
    /// Tries before it gives up.
    pub tries: u32,
    /// The pause between two tries.
    pub wait: Duration,
    /// How long it goes on, past its tries, while the running copy gives no answer or no longer hears.
    pub ending: Duration,
    /// How long it waits for a copy it ended to go.
    pub kill_wait: Duration,
}

impl Reach {
    /// The reach `settings` give (`[ui] send_tries`, `send_wait_ms`, `end_wait_ms` and `kill_wait_ms`).
    #[must_use]
    pub fn of(settings: &UiSettings) -> Self {
        Self {
            tries: settings.send_tries,
            wait: Duration::from_millis(settings.send_wait_ms),
            ending: Duration::from_millis(settings.end_wait_ms),
            kill_wait: Duration::from_millis(settings.kill_wait_ms),
        }
    }

    /// True when a later copy tries again after `tried` tries and `waited` in pauses, the last failing with `last`, or
    /// with none while no answer came. With no pause, `waited` cannot grow, so only the tries count.
    fn again(self, tried: u32, waited: Duration, last: Option<UiError>) -> bool {
        let silent = last.is_none_or(|e| e == UiError::NoWindow);
        let ending = silent && !self.wait.is_zero() && waited < self.ending;
        tried < self.tries || ending
    }
}

/// What this copy does next.
pub enum Start {
    /// It is the running copy: it holds the session until the claim drops; `ended` says it first ended a hanging copy.
    Run {
        /// Its hold on the session.
        claim: Box<dyn Claim>,
        /// It ended a hanging copy to run.
        ended: bool,
    },
    /// Its work is done: the running copy answered that it took the command, or Quit found none running.
    Done,
    /// Another copy holds the session but never took the command, for the reason given.
    Unanswered(UiError),
    /// The command line named a command, but this system cannot reach a running copy, so it would act blind.
    Blind,
}

/// Why a named command was refused on a system that cannot reach a running copy, for standard error and the log.
pub const BLIND: &str =
    "this system cannot reach a running copy yet, so only a start with no argument works";

/// As [`start`], but a command the command line `named` is refused where the system cannot reach a running copy;
/// a plain start still runs there.
pub fn begin(
    instance: &dyn Instance,
    command: Command,
    named: bool,
    reach: Reach,
    pause: impl FnMut(Duration),
) -> Start {
    if named && !instance.reaches() {
        return Start::Blind;
    }
    start(instance, command, reach, pause)
}

/// Claims the session for `command`, or hands it to the copy that holds it, claiming again first on each try, `pause`
/// apart, until that copy answers. Past the whole wait it ends a copy that hangs, once, then tries again as at first.
pub fn start(
    instance: &dyn Instance,
    command: Command,
    reach: Reach,
    mut pause: impl FnMut(Duration),
) -> Start {
    let mut way = Way::new(instance, command, reach);
    loop {
        let ended = way.ended;
        let last = match instance.claim() {
            Ok(_) if command == Command::Quit => return Start::Done,
            Ok(claim) => return Start::Run { claim, ended },
            Err(Running) => match way.look() {
                Ok(true) => return Start::Done,
                Ok(false) => None,
                Err(e) => Some(e),
            },
        };
        if way.again(last) {
            pause(reach.wait);
        } else if let Err(e) = way.end(last) {
            return Start::Unanswered(e);
        }
    }
}

/// How this copy came to run: whether later copies can reach it, and whether it ended a copy that hung.
#[derive(Debug)]
pub struct Became {
    /// How its `listen` went.
    pub listened: Result<(), UiError>,
    /// It ended a hanging copy to run.
    pub ended: bool,
}

impl Became {
    /// Logs, once the log is open, a later copy that cannot reach this one and a hanging copy it ended, with no values.
    pub fn tell(&self) {
        if self.ended {
            tracing::warn!("an earlier copy that hung was ended, so this one runs");
        }
        if let Err(e) = self.listened {
            tracing::warn!(error = %e, "a second copy cannot reach this one");
        }
    }
}

/// This copy's claim, shared by the main thread, which frees it at the end, and the kernel's thread, which deafens it
/// at Quit, so a later copy waits for the end instead of handing its command to a copy that is going.
#[derive(Clone)]
pub struct Session(Arc<Mutex<Option<Box<dyn Claim>>>>);

impl Session {
    /// Shares `claim`.
    #[must_use]
    pub fn new(claim: Box<dyn Claim>) -> Self {
        Self(Arc::new(Mutex::new(Some(claim))))
    }

    /// Stops hearing later copies but keeps the session, so they wait for this copy to end.
    pub fn deafen(&self) {
        if let Some(claim) = self.lock().as_mut() {
            claim.deafen();
        }
    }

    /// Lets go of the session, so a later copy runs; it waits for a running listener.
    pub fn free(&self) {
        let claim = self.lock().take();
        drop(claim);
    }

    fn lock(&self) -> MutexGuard<'_, Option<Box<dyn Claim>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests;
