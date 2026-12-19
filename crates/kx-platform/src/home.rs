//! Where a system keeps per-user app data, as its adapter's `dirs.toml` names it (P15): a variable that names that
//! folder itself, else a path inside the home folder. Only absolute paths count, so a relative value never moves it.

use crate::AppDirs;
use serde::Deserialize;
use std::env;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// Why the app's folders are unknown; no variant names a path, so no user name reaches a log.
#[derive(Debug, Error)]
pub enum DirsError {
    /// The adapter's folder table does not parse.
    #[error("the folder table does not parse")]
    Table,
    /// The running program's path is unknown.
    #[error("the running program's path is unknown: {0}")]
    ExePath(io::Error),
    /// The running program's path names no folder.
    #[error("the running program's path names no folder")]
    NoExeDir,
    /// Neither the table's own variable nor its home variable names an absolute folder.
    #[error("no absolute data or home folder is set")]
    NoHome,
}

/// An adapter's folder table.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct HomeTable {
    /// The variable that names the home folder.
    home: String,
    /// The variable that names the data folder itself, which wins when it is absolute.
    #[serde(default)]
    own: Option<String>,
    /// The data folder's parts inside the home folder.
    in_home: Vec<String>,
}

impl HomeTable {
    /// The table `text` holds.
    ///
    /// # Errors
    /// `Table` for text of another shape.
    pub fn parse(text: &str) -> Result<Self, DirsError> {
        toml::from_str(text).map_err(|_| DirsError::Table)
    }

    /// The data folder from the variables `var` reads: `own` when absolute, else `in_home` inside an absolute home.
    #[must_use]
    pub fn folder(&self, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
        let absolute = |name: &str| var(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let inside = |home: PathBuf| self.in_home.iter().fold(home, |path, part| path.join(part));
        let own = self.own.as_deref().and_then(absolute);
        own.or_else(|| absolute(&self.home).map(inside))
    }

    /// The data folder from this process's environment.
    #[must_use]
    pub fn current(&self) -> Option<PathBuf> {
        self.folder(|name| env::var_os(name))
    }

    /// The running program's folder and the app folder in the data folder, from this process's environment.
    ///
    /// # Errors
    /// `ExePath` or `NoExeDir` when the program's folder is unknown, `NoHome` when the data folder is.
    pub fn app_dirs(&self) -> Result<AppDirs, DirsError> {
        self.dirs_of(env::current_exe(), |name| env::var_os(name))
    }

    /// The folders of the program at `exe`, with the variables `var` reads.
    fn dirs_of(
        &self,
        exe: io::Result<PathBuf>,
        var: impl Fn(&str) -> Option<OsString>,
    ) -> Result<AppDirs, DirsError> {
        let exe = exe.map_err(DirsError::ExePath)?;
        let data = self.folder(var).ok_or(DirsError::NoHome)?;
        AppDirs::of(&exe, &data).ok_or(DirsError::NoExeDir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table with a variable of its own, as Linux's is.
    const OWN: &str = "home = \"H\"\nown = \"O\"\nin_home = [\"a\", \"b\"]";
    /// A table with the home folder alone, as macOS's is.
    const HOME_ONLY: &str = "home = \"H\"\nin_home = [\"a\"]";

    /// An absolute folder on this system.
    fn absolute(name: &str) -> PathBuf {
        env::temp_dir().join(name)
    }

    /// Variables `H` and `O` with the values given.
    fn vars(h: Option<OsString>, o: Option<OsString>) -> impl Fn(&str) -> Option<OsString> {
        move |name| if name == "H" { h.clone() } else { o.clone() }
    }

    #[test]
    fn an_absolute_own_folder_wins() {
        let table = HomeTable::parse(OWN).unwrap();
        let (home, own) = (absolute("home"), absolute("own"));
        assert_eq!(
            table.folder(vars(Some(home.into()), Some(own.clone().into()))),
            Some(own)
        );
    }

    #[test]
    fn a_missing_empty_or_relative_own_folder_falls_back_inside_the_home_folder() {
        let table = HomeTable::parse(OWN).unwrap();
        let home = absolute("home");
        let want = Some(home.join("a").join("b"));
        for own in [None, Some(OsString::new()), Some("own".into())] {
            assert_eq!(
                table.folder(vars(Some(home.clone().into()), own.clone())),
                want,
                "{own:?}"
            );
        }
    }

    #[test]
    fn a_table_without_its_own_variable_reads_the_home_folder_alone() {
        let table = HomeTable::parse(HOME_ONLY).unwrap();
        let (home, own) = (absolute("home"), absolute("own"));
        assert_eq!(
            table.folder(vars(Some(home.clone().into()), Some(own.into()))),
            Some(home.join("a"))
        );
    }

    #[test]
    fn no_absolute_home_folder_gives_none() {
        let table = HomeTable::parse(OWN).unwrap();
        for home in [None, Some(OsString::new()), Some("home".into())] {
            assert_eq!(table.folder(vars(home.clone(), None)), None, "{home:?}");
        }
    }

    #[test]
    fn a_table_of_another_shape_is_refused() {
        for text in [
            "home = \"H\"",
            "home = \"H\"\nin_home = []\nextra = 1",
            "not toml =",
        ] {
            assert!(
                matches!(HomeTable::parse(text), Err(DirsError::Table)),
                "{text}"
            );
        }
    }

    #[test]
    fn the_app_dirs_are_the_programs_folder_and_the_app_folder_in_the_data_folder() {
        let table = HomeTable::parse(OWN).unwrap();
        let (exe, own) = (absolute("app").join("keyxtend"), absolute("own"));
        let dirs = table
            .dirs_of(Ok(exe), vars(None, Some(own.clone().into())))
            .unwrap();
        assert_eq!(dirs.exe_dir, absolute("app"));
        assert_eq!(dirs.user_dir, own.join(crate::APP_DIR_NAME));
    }

    #[test]
    fn each_unknown_folder_keeps_its_own_cause() {
        let table = HomeTable::parse(OWN).unwrap();
        let (exe, own) = (absolute("app").join("keyxtend"), absolute("own"));
        let lost = Err(io::ErrorKind::NotFound.into());
        let got = table.dirs_of(lost, vars(None, Some(own.clone().into())));
        assert!(matches!(got, Err(DirsError::ExePath(_))));
        let got = table.dirs_of(Ok(exe), vars(None, None));
        assert!(matches!(got, Err(DirsError::NoHome)));
        let bare = PathBuf::from("keyxtend");
        let got = table.dirs_of(Ok(bare), vars(None, Some(own.into())));
        assert!(matches!(got, Err(DirsError::NoExeDir)));
    }
}
