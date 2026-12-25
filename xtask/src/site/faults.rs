//! What stops a build: every fault found, each with the place it stands at and one plain sentence.

use std::fmt;

/// One fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fault {
    /// The source file, with its line or the text's id.
    pub at: String,
    pub why: String,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.at, self.why)
    }
}

/// The faults of one build, in the order found, each once, as a page is read in every language.
#[derive(Debug, Default)]
pub(super) struct Faults(Vec<Fault>);

impl Faults {
    /// Adds a fault at `at`, unless it is known.
    pub(super) fn add(&mut self, at: impl Into<String>, why: impl Into<String>) {
        let (at, why) = (at.into(), why.into());
        let fault = Fault { at, why };
        if !self.0.contains(&fault) {
            self.0.push(fault);
        }
    }

    /// Whether nothing is wrong so far.
    pub(super) fn none(&self) -> bool {
        self.0.is_empty()
    }

    /// `made`, or every fault found.
    pub(super) fn or<T>(self, made: T) -> Result<T, Vec<Fault>> {
        if self.0.is_empty() {
            Ok(made)
        } else {
            Err(self.0)
        }
    }
}

/// The place of line `line` in `file`.
pub(super) fn line(file: &str, line: usize) -> String {
    format!("{file}, line {line}")
}
