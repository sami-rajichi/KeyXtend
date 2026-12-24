//! What this system cannot do at all, as an absent port says (P15): the log names each thing once a run, as "not on
//! this system", so one that Linux lacks is no warning at each try.

use super::Hub;
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::UiError;
use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

/// Keeping our windows out of other apps' captures.
pub(super) const SHIELD: &str = "keeping a window out of captures";
/// Hearing the hand's Esc while a snip shows.
pub(super) const ESC: &str = "hearing the Esc key";
/// A material behind a see-through plate.
pub(super) const BACKDROP: &str = "a backdrop behind the keyboard";
/// Giving the heaps' free pages back.
pub(super) const MEMORY: &str = "giving free memory back";

/// What the log named already this run.
#[derive(Default)]
pub(super) struct Lacks(Mutex<BTreeSet<&'static str>>);

impl Hub {
    /// True when `e` says that this system has no way to do `what`, which the log names once a run; any other refusal
    /// is the caller's to warn about.
    pub(super) fn lacks(&self, e: UiError, what: &'static str) -> bool {
        if e != UiError::Refused(NOT_BUILT) {
            return false;
        }
        let mut named = self.lacks.0.lock().unwrap_or_else(PoisonError::into_inner);
        let new = named.insert(what);
        drop(named);
        if new {
            tracing::info!("not on this system: {what}");
        }
        true
    }
}
