//! The variables Qt needs at start on a system, picked by its adapter before Qt's harden clears the rest.

/// The variables Qt needs at start, and whether the caller picked Qt's platform itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QtVars {
    /// Each variable's name and value.
    pub vars: Vec<(&'static str, String)>,
    /// True when the caller's own platform is kept, so our windows may not stay on top.
    pub theirs: bool,
}
