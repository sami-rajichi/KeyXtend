//! A fake clipboard writer: it records every write with its parts and its kind in order, and answers each with the
//! result the test queued, or success. Its hidden writes carry its run's token, which the fake watch checks.

use super::FakeClipboard;
use super::echo::said;
use crate::{FakeClock, lock};
use kx_module_api::ports::{ClipError, ClipPart, ClipWait, ClipboardWriter};
use std::collections::VecDeque;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// A token no fake made before in this process, as each run makes a fresh one.
pub(super) fn fresh_token() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Which of the writer's calls set the clipboard, so a test tells their markers apart.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WriteKind {
    /// `write`: with our "leave out of history" marker.
    Marked,
    /// `write_lent`: with that marker and the private ones.
    Lent,
    /// `write_kept`: with none of our markers, so both histories keep it.
    Kept,
}

/// What the writes did, and what the test set for them.
#[derive(Default)]
struct Log {
    /// The results still to come, oldest first.
    queued: VecDeque<Result<(), ClipError>>,
    /// The parts of each write that set the clipboard, oldest first.
    writes: Vec<Vec<ClipPart>>,
    /// The kind of each of those writes.
    kinds: Vec<WriteKind>,
    last_wait: Option<ClipWait>,
    tries: usize,
    /// The clock each write moves on, and by how much.
    slow: Option<(FakeClock, Duration)>,
    /// The clipboard each write sets.
    follow: Option<FakeClipboard>,
    /// What the last write left on the clipboard, and its kind.
    left: Option<(Vec<ClipPart>, WriteKind)>,
}

/// A clipboard writer shared by its clones: each write takes the next queued result, success once none is left, and
/// only one that succeeds is recorded. A queued `Io` stands for a part that failed after the token and markers, which
/// `last` and `follow` then show alone; `Busy` and `Refused` change nothing.
#[derive(Clone)]
pub struct FakeClipboardWriter {
    log: Arc<Mutex<Log>>,
    /// The signal each write gives, for a test waiting on another thread.
    tried: Arc<Condvar>,
    /// The run's token its hidden writes carry.
    pub(super) token: u64,
}

impl Default for FakeClipboardWriter {
    /// A writer of a run of its own, with a fresh token.
    fn default() -> Self {
        Self::with_token(fresh_token())
    }
}

impl FakeClipboardWriter {
    /// A writer with no write and nothing queued, of a run of its own; `FakeClipboard::writer` gives one of its run.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A writer whose hidden writes carry `token`.
    pub(super) fn with_token(token: u64) -> Self {
        Self {
            log: Arc::default(),
            tried: Arc::default(),
            token,
        }
    }

    /// What the last write left on the clipboard, and its kind: its parts, or none past an `Io` failure; `None` when it
    /// failed otherwise, changing nothing, or none was tried.
    pub(super) fn last(&self) -> Option<(Vec<ClipPart>, WriteKind)> {
        lock(&self.log).left.clone()
    }

    /// Each write from now on, refused ones too, moves `clock` on by `by`, as a write that takes that long.
    pub fn slow(&self, clock: &FakeClock, by: Duration) {
        lock(&self.log).slow = Some((clock.clone(), by));
    }

    /// Each write from now on also sets `clip`'s text as the system's clipboard then holds it, marked when lent and
    /// empty past an `Io` failure; the watch still tells only what the test pushes.
    pub fn follow(&self, clip: &FakeClipboard) {
        lock(&self.log).follow = Some(clip.clone());
    }

    /// Queues `result` for a later write, after those already queued, such as `Err(ClipError::Busy)`.
    pub fn queue(&self, result: Result<(), ClipError>) {
        lock(&self.log).queued.push_back(result);
    }

    /// The parts of each write that set the clipboard, oldest first.
    #[must_use]
    pub fn writes(&self) -> Vec<Vec<ClipPart>> {
        lock(&self.log).writes.clone()
    }

    /// Whether each write that set the clipboard was lent, oldest first.
    #[must_use]
    pub fn lent(&self) -> Vec<bool> {
        let kinds = lock(&self.log).kinds.clone();
        kinds.into_iter().map(|k| k == WriteKind::Lent).collect()
    }

    /// The kind of each write that set the clipboard, oldest first.
    #[must_use]
    pub fn kinds(&self) -> Vec<WriteKind> {
        lock(&self.log).kinds.clone()
    }

    /// How many writes were asked, refused ones too.
    #[must_use]
    pub fn tries(&self) -> usize {
        lock(&self.log).tries
    }

    /// The wait the latest write took, refused or not.
    #[must_use]
    pub fn last_wait(&self) -> Option<ClipWait> {
        lock(&self.log).last_wait
    }

    /// Waits up to `within` until `count` writes were asked, so a test never sleeps; true when they were.
    #[must_use]
    pub fn wait_tries(&self, count: usize, within: Duration) -> bool {
        let waited = self
            .tried
            .wait_timeout_while(lock(&self.log), within, |l| l.tries < count);
        let (log, _) = waited.unwrap_or_else(PoisonError::into_inner);
        log.tries >= count
    }
}

/// Shows the counts, never the parts.
impl fmt::Debug for FakeClipboardWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let log = lock(&self.log);
        f.debug_struct("FakeClipboardWriter")
            .field("writes", &log.writes.len())
            .field("tries", &log.tries)
            .field("queued", &log.queued.len())
            .finish_non_exhaustive()
    }
}

impl FakeClipboardWriter {
    /// Takes the next queued result for a write of `parts` of `kind`, and records it when it succeeds.
    fn record(&self, parts: &[ClipPart], wait: ClipWait, kind: WriteKind) -> Result<(), ClipError> {
        let mut log = lock(&self.log);
        log.tries += 1;
        log.last_wait = Some(wait);
        self.tried.notify_all();
        if let Some((clock, by)) = &log.slow {
            clock.advance(*by);
        }
        let result = log.queued.pop_front().unwrap_or(Ok(()));
        // As the port says, `Busy` and `Refused` leave the clipboard as it was; `Io` stands for a part that failed
        // after the token and markers, so they alone are left.
        let left = match result {
            Ok(()) => Some(parts.to_vec()),
            Err(ClipError::Io) => Some(Vec::new()),
            Err(_) => None,
        };
        if result.is_ok() {
            log.writes.push(parts.to_vec());
            log.kinds.push(kind);
        }
        if let (Some(clip), Some(left)) = (&log.follow, &left) {
            clip.hold(said(left), kind == WriteKind::Lent);
        }
        log.left = left.map(|parts| (parts, kind));
        result
    }
}

impl ClipboardWriter for FakeClipboardWriter {
    fn write(&self, parts: &[ClipPart], wait: ClipWait) -> Result<(), ClipError> {
        self.record(parts, wait, WriteKind::Marked)
    }

    fn write_lent(&self, parts: &[ClipPart], wait: ClipWait) -> Result<(), ClipError> {
        self.record(parts, wait, WriteKind::Lent)
    }

    fn write_kept(&self, parts: &[ClipPart], wait: ClipWait) -> Result<(), ClipError> {
        self.record(parts, wait, WriteKind::Kept)
    }
}

#[cfg(test)]
mod tests;
