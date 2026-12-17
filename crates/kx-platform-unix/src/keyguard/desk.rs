//! The key guard's one worker: each call to the key store runs on its thread, one at a time, over the state it keeps for
//! the run. A caller waits the table's time at most, and after an unavailable answer every later call fails at once.

use super::{Fault, guard_error};
use kx_crypto::GuardError;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

/// The worker thread's name.
const THREAD: &str = "kx-keyguard";

/// A call the worker runs with its state.
type Job<S> = Box<dyn FnOnce(&mut S) + Send>;

/// The worker's mailbox, how long a caller waits, and whether the service is out for this run.
pub struct Desk<S> {
    jobs: Sender<Job<S>>,
    wait: Duration,
    out: AtomicBool,
}

impl<S: Default + 'static> Desk<S> {
    /// Starts the worker, whose state starts as `S::default()` on its own thread.
    ///
    /// # Errors
    /// The OS's error when the thread cannot start.
    pub fn start(wait: Duration) -> io::Result<Self> {
        let (jobs, inbox) = mpsc::channel::<Job<S>>();
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let mut state = S::default();
                for job in inbox {
                    job(&mut state);
                }
            })?;
        Ok(Self {
            jobs,
            wait,
            out: AtomicBool::new(false),
        })
    }
}

impl<S> Desk<S> {
    /// Runs `work` on the worker and waits for its answer, the desk's wait at most; a slow, lost or unavailable answer
    /// leaves the store out for the run.
    ///
    /// # Errors
    /// `Refused` for a missing wrap key, `Unavailable` for any other fault.
    pub fn ask<T, F>(&self, work: F) -> Result<T, GuardError>
    where
        T: Send + 'static,
        F: FnOnce(&mut S) -> Result<T, Fault> + Send + 'static,
    {
        if self.out.load(Ordering::Acquire) {
            return Err(GuardError::Unavailable);
        }
        let (reply, answer) = mpsc::sync_channel(1);
        let job: Job<S> = Box::new(move |state| {
            let _ = reply.send(work(state));
        });
        let got = match self.jobs.send(job) {
            Ok(()) => answer
                .recv_timeout(self.wait)
                .unwrap_or_else(|e| Err(lost(e))),
            Err(_) => Err(Fault::Other),
        };
        got.map_err(|fault| self.failed(fault))
    }

    /// Logs `fault`'s kind, never a value, and keeps the service out when it reads as unavailable.
    fn failed(&self, fault: Fault) -> GuardError {
        tracing::debug!(?fault, "the key store gave no wrap key");
        let error = guard_error(fault);
        if error == GuardError::Unavailable {
            self.out.store(true, Ordering::Release);
        }
        error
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
