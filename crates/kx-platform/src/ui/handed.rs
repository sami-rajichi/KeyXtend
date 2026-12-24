//! A later copy's command on its way: what the running copy hears, the answer it owes, and what the later copy sees.

use super::{Command, UiError};
use std::fmt;
use std::time::Duration;

/// A command a later copy handed over, with the answer that copy waits for.
#[derive(Debug)]
pub struct Asked {
    /// What it asks for.
    pub command: Command,
    /// Given once the part that carries the command out took it.
    pub answer: Answer,
}

/// Tells a later copy that its command was taken. Dropped, it tells nothing: a copy that goes on hearing without an
/// answer counts as hanging. Quit needs none, as the copy stops hearing then (`Claim::deafen`).
pub struct Answer(Box<dyn FnOnce() + Send>);

impl Answer {
    /// An answer that `tell` carries to the later copy, from any thread.
    #[must_use]
    pub fn new(tell: impl FnOnce() + Send + 'static) -> Self {
        Self(Box::new(tell))
    }

    /// Tells the later copy that its command was taken.
    pub fn give(self) {
        (self.0)();
    }
}

impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Answer").finish_non_exhaustive()
    }
}

/// What became of a command handed over.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// The running copy took it, or is an older version, which gives no answer.
    Taken,
    /// No answer yet.
    Waiting,
    /// The running copy stopped hearing, as one that ends does.
    Gone,
}

/// A command the running copy was handed, as the later copy sees it.
pub trait Handed {
    /// What became of it so far; it never waits.
    fn reply(&mut self) -> Reply;

    /// Ends the copy it went to, once that never answered. It must run this same program in this session and never be
    /// this process; `Ok` once it was told to end, after waiting `wait` at most for it to go.
    ///
    /// # Errors
    /// `NoWindow` when that copy no longer runs or the OS will not let this one end it.
    fn end(&self, wait: Duration) -> Result<(), UiError>;
}
