//! The key guard's one worker: each call to the key store runs on its thread, one at a time, over the state it keeps for
//! the run. A caller waits the table's time at most; a store that let one wait run out rests, so start-up pays it once.

use super::{Fault, guard_error};
use kx_crypto::GuardError;
use std::io;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// The worker thread's name.
const THREAD: &str = "kx-keyguard";

/// A call the worker runs with its state; false when the store failed it, so the state goes.
type Job<S> = Box<dyn FnOnce(&mut S) -> bool + Send>;

/// The worker's mailbox, how long a caller waits, how long a slow store rests, and when it last was slow.
pub struct Desk<S> {
    jobs: Sender<Job<S>>,
    wait: Duration,
    rest: Duration,
    slow: Mutex<Option<Instant>>,
}

impl<S: Default + 'static> Desk<S> {
    /// Starts the worker, whose state starts as `S::default()` on its own thread, and again after a fault: the store
    /// may have been unlocked or replaced since.
    ///
    /// # Errors
    /// The OS's error when the thread cannot start.
    pub fn start(wait: Duration, rest: Duration) -> io::Result<Self> {
        let (jobs, inbox) = mpsc::channel::<Job<S>>();
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let mut state = S::default();
                for job in inbox {
                    if !job(&mut state) {
                        state = S::default();
                    }
                }
            })?;
        Ok(Self {
            jobs,
            wait,
            rest,
            slow: Mutex::new(None),
        })
    }
}

impl<S> Desk<S> {
    /// Runs `work` on the worker and waits for its answer, the desk's wait at most; after a slow one the store rests.
    ///
    /// # Errors
    /// `Refused` for a missing wrap key, `Unavailable` for any other fault.
    pub fn ask<T, F>(&self, work: F) -> Result<T, GuardError>
    where
        T: Send + 'static,
        F: FnOnce(&mut S) -> Result<T, Fault> + Send + 'static,
    {
        if self.rests() {
            return Err(GuardError::Unavailable);
        }
        let (reply, answer) = mpsc::sync_channel(1);
        let job: Job<S> = Box::new(move |state| {
            let got = work(state);
            let kept = !matches!(&got, Err(fault) if *fault != Fault::NoItem);
            let _ = reply.send(got);
            kept
        });
        let got = match self.jobs.send(job) {
            Ok(()) => answer
                .recv_timeout(self.wait)
                .unwrap_or_else(|e| Err(lost(e))),
            Err(_) => Err(Fault::Other),
        };
        got.map_err(|fault| self.failed(fault))
    }

    /// Whether a slow answer was less than the rest ago.
    fn rests(&self) -> bool {
        let slow = *self.slow.lock().unwrap_or_else(PoisonError::into_inner);
        slow.is_some_and(|at| at.elapsed() < self.rest)
    }

    /// Logs `fault`'s kind, never a value, and lets a slow store rest.
    fn failed(&self, fault: Fault) -> GuardError {
        tracing::debug!(?fault, "the key store gave no wrap key");
        if fault == Fault::Slow {
            let mut slow = self.slow.lock().unwrap_or_else(PoisonError::into_inner);
            *slow = Some(Instant::now());
        }
        guard_error(fault)
    }
}

/// Why no answer came: the wait ran out, or the worker is gone.
fn lost(e: RecvTimeoutError) -> Fault {
    match e {
        RecvTimeoutError::Timeout => Fault::Slow,
        RecvTimeoutError::Disconnected => Fault::Other,
    }
}

#[cfg(test)]
mod tests;
