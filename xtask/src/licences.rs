//! The `licences` subcommand: runs cargo-deny's licence check, lists licences, then gathers the notices that ship in
//! the folder beside the program, which `cargo xtask stage` stages.

mod crates;
mod gather;
mod held;
mod qt;
mod shown;
mod table;
mod texts;

use std::fmt;
use std::path::Path;

pub(crate) use self::crates::{Crate, TREE};
pub(crate) use self::gather::{Source, Tree, gather};
pub(crate) use self::held::{Held, Shipped, Versions, held};
pub(crate) use self::qt::Inside;
pub(crate) use self::shown::{Notice, notices};
pub(crate) use self::table::Table;

use crate::devtools::{DevError, paths, stage};

/// One argument list to run as `cargo <args>`.
type Step = &'static [&'static str];

/// The licence-check steps, run in order. Each is `cargo`'s own subcommand args.
const STEPS: &[Step] = &[&["deny", "check", "licenses"], &["deny", "list"]];

/// Why `cargo xtask licences` failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LicenceError {
    /// A step's process could not be started at all.
    Spawn {
        /// The step's display name: its arguments joined by spaces.
        step: String,
        /// Why the process could not start.
        reason: String,
    },
    /// A step ran but exited with a failure status.
    Failed {
        /// The step's display name: its arguments joined by spaces.
        step: String,
    },
    /// The table of notices is wrong.
    Table(String),
    /// A part that ships has no licence text.
    NoText {
        /// The part.
        part: String,
        /// What is missing, and where it was looked for.
        why: String,
    },
}

impl fmt::Display for LicenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn { step, reason } => write!(f, "could not run `cargo {step}`: {reason}"),
            Self::Failed { step } => write!(f, "`cargo {step}` failed"),
            Self::Table(why) => write!(f, "xtask/notices.toml: {why}"),
            Self::NoText { part, why } => write!(f, "no licence text for {part}: {why}"),
        }
    }
}

/// The text at the `/`-separated `rel` under `base`, with plain line ends, for `part`; a missing or empty one is refused.
fn read(part: &str, base: &Path, rel: &str) -> Result<String, LicenceError> {
    let refused = |why: String| LicenceError::NoText {
        part: part.to_string(),
        why,
    };
    let bytes = std::fs::read(paths::join_rel(base.to_path_buf(), rel));
    let bytes = bytes.map_err(|e| refused(format!("{rel}: {e}")))?;
    let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
    if text.trim().is_empty() {
        return Err(refused(format!("{rel} is empty")));
    }
    Ok(text)
}

/// A step's display name: its arguments joined by spaces.
fn step_name(step: Step) -> String {
    step.join(" ")
}

/// Runs every step in order with `run`, stopping at the first that fails or can't start.
///
/// `run` reports whether a step succeeded, or why it could not start, so tests never spawn a process.
pub(crate) fn run_steps(
    mut run: impl FnMut(&[&str]) -> Result<bool, String>,
) -> Result<(), LicenceError> {
    for step in STEPS {
        let name = step_name(step);
        match run(step) {
            Ok(true) => {}
            Ok(false) => return Err(LicenceError::Failed { step: name }),
            Err(reason) => return Err(LicenceError::Spawn { step: name, reason }),
        }
    }
    Ok(())
}

/// Spawns `cargo <args>` with inherited stdio, so the user sees cargo-deny's own output.
fn spawn_step(args: &[&str]) -> Result<bool, String> {
    crate::cargo::command()
        .args(args)
        .status()
        .map(|status| status.success())
        .map_err(|err| err.to_string())
}

/// Runs `cargo xtask licences`: cargo-deny's licence check, its dependency list, then the gathering of every notice that
/// ships.
pub(crate) fn run() -> Result<(), DevError> {
    run_steps(spawn_step)?;
    println!("Notices: {}", paths::text(&stage::notices()?));
    Ok(())
}

#[cfg(test)]
mod tests;
