//! What a Linux desktop shows the app by: the icon theme's files and the desktop files, staged where it looks for them
//! under the prefix. The packages take them from the stage.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::Copy;
use crate::config::ConfigError;
use crate::devtools::paths::{self, join_rel};
use crate::icons::Theme;

/// Where the files go, under the stage.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Desktop {
    /// The icon theme's folder.
    pub icons: String,
    /// The desktop files' folder.
    pub entries: String,
    /// The desktop files, under the workspace root.
    pub files: Vec<String>,
    /// The theme's files, which the icon tool's own settings name.
    #[serde(skip)]
    pub theme: Theme,
}

impl Desktop {
    /// Rejects a folder off the stage or a desktop file off the workspace.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        let folders = [&self.icons, &self.entries].into_iter();
        if folders
            .chain(&self.files)
            .all(|p| paths::is_relative_plain(p))
        {
            Ok(())
        } else {
            Err(ConfigError::NotRelative("desktop"))
        }
    }

    /// The copies of every file from the workspace `root` to its place in the stage.
    pub(crate) fn plan(&self, root: &Path) -> Vec<Copy> {
        let under = |folder: &str, file: &str| join_rel(join_rel(PathBuf::new(), folder), file);
        let from = join_rel(root.to_path_buf(), &self.theme.from);
        let icons = self.theme.files.iter().map(|file| Copy {
            from: join_rel(from.clone(), file),
            to: under(&self.icons, file),
        });
        let entries = self.files.iter().map(|file| Copy {
            from: join_rel(root.to_path_buf(), file),
            to: under(
                &self.entries,
                file.rsplit(paths::SEP).next().unwrap_or(file),
            ),
        });
        icons.chain(entries).collect()
    }
}

#[cfg(test)]
mod tests;
