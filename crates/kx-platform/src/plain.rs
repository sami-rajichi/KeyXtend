//! A platform of a clock and folders alone (P15): what every adapter hands the kernel first, the folders read from its
//! `dirs.toml`. An adapter with more to hold keeps one inside.

use crate::{AppDirs, DirsError, HomeTable, Platform, SteadyClock};
use kx_module_api::Clock;
use std::sync::Arc;

/// The standard monotonic clock and the program and per-user folders.
#[derive(Debug)]
pub struct PlainPlatform {
    clock: SteadyClock,
    dirs: AppDirs,
}

impl PlainPlatform {
    /// The platform over `dirs`, its clock starting now.
    #[must_use]
    pub fn new(dirs: AppDirs) -> Self {
        Self {
            clock: SteadyClock::new(),
            dirs,
        }
    }

    /// The platform over the folders the folder table `text` names, from this process's environment.
    ///
    /// # Errors
    /// `DirsError` with its cause: the table does not parse, or a folder is unknown.
    pub fn from_table(text: &str) -> Result<Self, DirsError> {
        Ok(Self::new(HomeTable::parse(text)?.app_dirs()?))
    }
}

impl Platform for PlainPlatform {
    fn clock(&self) -> Arc<dyn Clock> {
        Arc::new(self.clock)
    }

    fn dirs(&self) -> &AppDirs {
        &self.dirs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn it_hands_its_folders_and_one_clock() {
        let dirs = AppDirs {
            exe_dir: PathBuf::from("app"),
            user_dir: PathBuf::from("user"),
        };
        let platform = PlainPlatform::new(dirs.clone());
        assert_eq!(platform.dirs(), &dirs);
        let (first, second) = (platform.clock().now(), platform.clock().now());
        assert!(second >= first, "both clocks share one start");
    }

    #[test]
    fn a_table_that_does_not_parse_says_so() {
        let got = PlainPlatform::from_table("not toml =");
        assert!(matches!(got, Err(DirsError::Table)));
    }
}
