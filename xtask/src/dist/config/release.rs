//! A release's own settings (`[workspace.metadata.dist.release]`, ADR-0120) and their checks.

use serde::Deserialize;

use super::VERSION;
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths::{is_plain_name, is_relative_plain};

/// What stands for the system a parts list is of, in its name.
pub(crate) const SYSTEM: &str = "{system}";

/// Where a release's files are gathered, the parts lists' name and the notes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Release {
    /// Folder, under the workspace root, for the gathered files, one folder a system.
    pub out_dir: String,
    /// A parts list's name, with `{product}`, `{version}` and `{system}`.
    pub sbom: String,
    /// The notes' template, under the workspace root.
    pub notes: String,
}

impl Release {
    /// Rejects a path off its root, the folder `packages` are made in, and a list's name without its version or system.
    pub(super) fn check(&self, packages: &str) -> Result<(), ConfigError> {
        let rel = [
            ("release.out_dir", &self.out_dir),
            ("release.notes", &self.notes),
        ];
        first_failing(&rel, is_relative_plain, ConfigError::NotRelative)?;
        if self.out_dir == packages {
            return Err(ConfigError::Same("release.out_dir", "out_dir"));
        }
        let sbom = [("release.sbom", &self.sbom)];
        first_failing(&sbom, is_plain_name, ConfigError::NotPlain)?;
        let lacks = [VERSION, SYSTEM];
        let lacks = lacks.iter().find(|mark| !self.sbom.contains(**mark));
        lacks.map_or(Ok(()), |mark| Err(ConfigError::Lacks("release.sbom", mark)))
    }
}
