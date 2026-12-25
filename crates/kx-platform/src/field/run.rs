//! The watch's run: its thread, and the reads and looks handed to it, each answered within `read_ms` or given up.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use kx_module_api::ports::{
    FieldChange, FieldConfig, FieldEnds, FieldError, FieldKind, FieldRead, FieldRun,
};
use kx_module_api::{Clock, Redacted};

use super::shared::{Moved, Shared};
use super::sight::gaps;
use crate::{SteadyClock, deadline};

/// The watch thread's name.
const THREAD: &str = "kx-field";

/// The module's callback for each focus change.
pub type Tell = Box<dyn Fn(FieldChange) + Send>;

/// Where a read answers: what it read, `None` when focus is in our own process or the box does not tell.
pub(super) type Reply<T> = Sender<Result<Option<T>, FieldError>>;

/// One job for the watch's thread, which hands it to `serve`; one past its deadline is answered `TimedOut` unstarted.
pub struct Job(pub(super) Ask);

/// What a job asks.
pub(super) enum Ask {
    /// At most `max_words` words before the caret.
    Before {
        max_words: u8,
        by: Instant,
        reply: Reply<FieldRead>,
    },
    /// Whether the text before the caret ends with `text`.
    Ends {
        text: Redacted<String>,
        by: Instant,
        reply: Reply<FieldEnds>,
    },
    /// The kind and id of the box with focus now; no text.
    Look {
        by: Instant,
        reply: Reply<FieldChange>,
    },
    /// Nothing: the thread wakes to see when it is to look again.
    Wake,
}

/// Starts `body` as the watch's thread with `cfg`, never waiting for it: reads queue behind its start, each within
/// `read_ms`.
///
/// # Errors
/// `Unavailable` when the thread does not start.
pub fn spawn<B>(cfg: FieldConfig, tell: Tell, body: B) -> Result<Box<dyn FieldRun>, FieldError>
where
    B: FnOnce(&Receiver<Job>, &Arc<Shared>, FieldConfig) + Send + 'static,
{
    start(cfg, Arc::new(SteadyClock::new()), gaps(), tell, body)
}

/// Like `spawn`, with the clock and the waits the looks after a miss go by.
fn start<B>(
    cfg: FieldConfig,
    clock: Arc<dyn Clock>,
    gaps: &'static [Duration],
    tell: Tell,
    body: B,
) -> Result<Box<dyn FieldRun>, FieldError>
where
    B: FnOnce(&Receiver<Job>, &Arc<Shared>, FieldConfig) + Send + 'static,
{
    let (jobs, inbox) = mpsc::channel();
    let shared = Arc::new(Shared::new(tell, jobs.clone(), clock, gaps));
    let theirs = Arc::clone(&shared);
    let started = thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(move || body(&inbox, &theirs, cfg));
    if let Err(e) = started {
        tracing::warn!(error = %e, "no field watch: its thread did not start");
        return Err(FieldError::Unavailable);
    }
    let cap = Duration::from_millis(u64::from(cfg.read_ms));
    Ok(Box::new(Run {
        shared,
        jobs,
        cap,
        cfg,
    }))
}

/// A running watch; dropping it stops its tells, and its thread ends once the running read returns.
struct Run {
    shared: Arc<Shared>,
    jobs: Sender<Job>,
    /// How long a read may take.
    cap: Duration,
    /// The watch's config, whose `read_chars` bounds an end `ends_with` checks.
    cfg: FieldConfig,
}

impl Run {
    /// Hands the read `make` builds to the thread and waits for its answer for the cap at most.
    fn ask<T>(&self, make: impl FnOnce(Reply<T>, Instant) -> Ask) -> Result<Option<T>, FieldError> {
        let (reply, answer) = mpsc::channel();
        let job = Job(make(reply, deadline(self.cap)));
        self.jobs.send(job).map_err(|_| FieldError::Unavailable)?;
        answer.recv_timeout(self.cap).unwrap_or_else(|e| {
            Err(match e {
                RecvTimeoutError::Timeout => FieldError::TimedOut,
                RecvTimeoutError::Disconnected => FieldError::Unavailable,
            })
        })
    }

    /// Whether the box told last may be read: only a text box is.
    fn readable(&self) -> bool {
        self.shared.kind().reads()
    }
}

impl FieldRun for Run {
    fn kind(&self) -> FieldKind {
        self.shared.kind()
    }

    fn before_cursor(&mut self, max_words: u8) -> Result<FieldRead, FieldError> {
        if self.shared.dead() {
            return Err(FieldError::Unavailable);
        }
        let told = FieldRead {
            kind: self.shared.kind(),
            text: None,
        };
        if !self.readable() {
            return Ok(told);
        }
        let read = self.ask(|reply, by| Ask::Before {
            max_words,
            by,
            reply,
        })?;
        Ok(read.unwrap_or(told))
    }

    fn ends_with(&mut self, text: &Redacted<String>) -> FieldEnds {
        let kind = self.shared.kind();
        if !kind.reads() {
            return FieldEnds::new(kind, Some(false));
        }
        let unsure = FieldEnds::new(kind, None);
        if !self.cfg.fits(text.expose()) {
            return unsure;
        }
        let text = text.clone();
        let ended = self.ask(|reply, by| Ask::Ends { text, by, reply });
        ended.ok().flatten().unwrap_or(unsure)
    }

    fn look(&mut self) -> Result<Option<FieldChange>, FieldError> {
        if self.shared.dead() {
            return Err(FieldError::Unavailable);
        }
        self.ask(|reply, by| Ask::Look { by, reply })
    }

    fn nudge(&mut self) {
        self.shared.nudge();
    }

    fn hear_caret(&mut self, moved: Moved) {
        self.shared.hear_caret(moved);
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        self.shared.stop();
    }
}

#[cfg(test)]
mod tests;
