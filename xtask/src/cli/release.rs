//! The arguments of `cargo xtask release`, the steps of the release workflow (ADR-0120).

use super::{UsageError, is_path};

/// The steps, as they are written.
const TAG: &str = "tag";
const FILES: &str = "files";
const NOTES: &str = "notes";
const NEWEST: &str = "newest";

/// One step of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReleaseStep {
    /// Check that a pushed tag names the workspace's version.
    Tag(String),
    /// Gather this system's files with their fingerprints.
    Files,
    /// Print the notes, their title first.
    Notes,
    /// Make the website's file that names the newest version.
    Newest,
}

/// The parts of the usage line after the subcommand's name `sub`.
pub(super) fn forms(sub: &str) -> Vec<String> {
    [&format!("{TAG} <tag>"), FILES, NOTES, NEWEST]
        .map(|step| format!("{sub} {step}"))
        .into()
}

/// Parses what follows `release`.
pub(super) fn parse(rest: &[String]) -> Result<ReleaseStep, UsageError> {
    match rest {
        [step, tag] if step == TAG && is_path(tag) => Ok(ReleaseStep::Tag(tag.clone())),
        [step] if step == FILES => Ok(ReleaseStep::Files),
        [step] if step == NOTES => Ok(ReleaseStep::Notes),
        [step] if step == NEWEST => Ok(ReleaseStep::Newest),
        _ => Err(UsageError),
    }
}
