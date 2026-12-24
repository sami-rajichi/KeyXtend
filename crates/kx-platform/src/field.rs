//! The OS-neutral half of a field watch (ADR-0033): the run and its thread, each read's deadline, and the rules every
//! OS shares. An adapter only says what box has focus and whether it is ours (`Probe`), and reads its text (`Reader`).

mod kind;
mod run;
mod shared;
mod sight;

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Instant;

use kx_module_api::ports::{FieldChange, FieldEnds, FieldError, FieldRead};

pub use kind::{BoxFacts, kind};
pub use kx_module_api::ports::after_first;
use run::Ask;
pub use run::{Job, Tell, spawn};
pub use shared::Shared;

/// What an adapter tells about one element that has or took the focus.
pub trait Probe {
    /// One element, as the OS hands it over.
    type El;

    /// Whether `el` shows in our own process.
    fn ours(&self, el: &Self::El) -> bool;

    /// The kind and id of box `el`; `None` when it did not say what it is, so the look at it is a miss.
    fn change(&self, el: &Self::El) -> Option<FieldChange>;
}

/// What an adapter reads on the watch's thread, each read by its deadline `by`, never logging what it reads. Each read
/// checks `el`'s kind afresh before any text call, and a password or unknown box gives `None`.
pub trait Reader: Probe {
    /// The element with the keyboard focus, in any app.
    ///
    /// # Errors
    /// `TimedOut` or `Refused`, as the OS answers.
    fn focused(&self) -> Result<Self::El, FieldError>;

    /// At most `max_words` words before the caret of `el`, or before a selection's start, with the kind its check found;
    /// no text when `el` is no text box or has no caret.
    ///
    /// # Errors
    /// `TimedOut` past `by`, `Refused` when the app refuses.
    fn before_cursor(
        &self,
        el: &Self::El,
        max_words: u8,
        by: Instant,
    ) -> Result<FieldRead, FieldError>;

    /// Whether the text before the caret of `el` ends with `text`, with the kind its check found: no for a selection
    /// that is not empty, which it says, or a box that is no text box; `None` when it has no caret or cannot tell its
    /// selection.
    ///
    /// # Errors
    /// `TimedOut` past `by`, `Refused` when the app refuses.
    fn ends_with(&self, el: &Self::El, text: &str, by: Instant) -> Result<FieldEnds, FieldError>;
}

/// The watch thread's loop: answers each job of `inbox`, and looks again when a missed look is due, until the run drops.
/// While the box is named it only waits.
pub fn attend<R: Reader>(reader: &R, inbox: &Receiver<Job>, shared: &Shared) {
    loop {
        let job = match shared.wait() {
            None => inbox.recv().map_err(RecvTimeoutError::from),
            Some(wait) => inbox.recv_timeout(wait),
        };
        match job {
            Ok(job) => serve(reader, job),
            Err(RecvTimeoutError::Timeout) => shared.again(reader),
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Answers `job` from the focused element: one past its deadline is `TimedOut` unstarted, and focus in our own process
/// reads as `None`, as it keeps the last box.
pub fn serve<R: Reader>(reader: &R, job: Job) {
    match job.0 {
        Ask::Before {
            max_words,
            by,
            reply,
        } => {
            let read = on_focus(reader, by, |el| {
                reader.before_cursor(el, max_words, by).map(Some)
            });
            let _ = reply.send(read);
        }
        Ask::Ends { text, by, reply } => {
            let read = on_focus(reader, by, |el| {
                reader.ends_with(el, text.expose(), by).map(Some)
            });
            let _ = reply.send(read);
        }
        Ask::Look { by, reply } => {
            let named = |el: &R::El| reader.change(el).map(Some).ok_or(FieldError::Refused);
            let _ = reply.send(on_focus(reader, by, named));
        }
        Ask::Wake => {}
    }
}

/// `read` on the focused element, unless `by` has passed; `None` when focus is in our own process.
fn on_focus<R: Reader, T>(
    reader: &R,
    by: Instant,
    read: impl FnOnce(&R::El) -> Result<Option<T>, FieldError>,
) -> Result<Option<T>, FieldError> {
    late(by)?;
    let el = reader.focused()?;
    if reader.ours(&el) {
        return Ok(None);
    }
    read(&el)
}

/// `TimedOut` once `by` has passed.
///
/// # Errors
/// `TimedOut` past `by`.
pub fn late(by: Instant) -> Result<(), FieldError> {
    if Instant::now() > by {
        Err(FieldError::TimedOut)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod script;
#[cfg(test)]
mod tests;
