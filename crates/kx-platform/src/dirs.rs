//! Where the program keeps its data: beside the program (portable) or in the per-user folder.

use std::path::{Path, PathBuf};

/// Name of the folder that, when it sits beside the program, makes the edition portable.
pub const PORTABLE_DIR: &str = "data";

/// Name of the program's folder inside the OS per-user data folder.
pub const APP_DIR_NAME: &str = "KeyXtend";

/// The folder beside the program with the licences of the parts by others, which the stage fills and Settings shows.
pub const LICENCES_DIR: &str = "licenses";

/// The folder under the data folder that holds the sealed clipboard history.
pub const CLIP_DIR: &str = "clipboard";

/// The folder under the data folder that holds the sealed learned words and emails.
pub const SEALED_DIR: &str = "words";

/// The folder under the data folder that holds Quick-fill's sealed notebook, with its own key (ADR-0038).
pub const VAULT_DIR: &str = "quickfill";

/// The folder under the data folder that holds voice typing's sealed history, recordings and counts (ADR-0042).
pub const VOICE_DIR: &str = "voice";

/// The folder under the data folder that holds the key guard's spare wrap key, where the system's key store is missing or
/// locked (ADR-0097).
pub const GUARD_DIR: &str = "keyguard";

/// The folder under the data folder that holds Snip's files (ADR-0056); a hidden run makes none.
pub const SNIP_DIR: &str = "snips";

/// The part of the Snips folder where a video is recorded and kept until it goes (ADR-0056 decision 3).
pub const UNSAVED_DIR: &str = "unsaved";

/// The Snips folder under `data` and its unsaved part, as the app makes them at boot.
#[must_use]
pub fn snip_dirs(data: &Path) -> (PathBuf, PathBuf) {
    let snips = data.join(SNIP_DIR);
    let unsaved = unsaved_dir(&snips);
    (snips, unsaved)
}

/// The unsaved part of the Snips folder `snips`.
#[must_use]
pub fn unsaved_dir(snips: &Path) -> PathBuf {
    snips.join(UNSAVED_DIR)
}

/// The folders an OS adapter reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppDirs {
    /// The folder of the running program.
    pub exe_dir: PathBuf,
    /// The OS per-user data folder of the program.
    pub user_dir: PathBuf,
}

/// The chosen data folder and the edition it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataDir {
    /// The portable edition: the `data` folder beside the program.
    Portable(PathBuf),
    /// The installed edition: the per-user folder.
    Installed(PathBuf),
}

impl DataDir {
    /// The folder's path.
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            Self::Portable(path) | Self::Installed(path) => path,
        }
    }
}

/// Picks the data folder: portable when `is_dir` says `exe_dir` holds a `data` folder, else installed.
#[must_use]
pub fn pick_data_dir(exe_dir: &Path, user_dir: &Path, is_dir: impl Fn(&Path) -> bool) -> DataDir {
    let portable = exe_dir.join(PORTABLE_DIR);
    if is_dir(&portable) {
        DataDir::Portable(portable)
    } else {
        DataDir::Installed(user_dir.to_path_buf())
    }
}

impl AppDirs {
    /// The folders for a program at `exe`: its own folder, and the app folder inside the per-user folder `per_user`;
    /// `None` when `exe` names no folder.
    #[must_use]
    pub fn of(exe: &Path, per_user: &Path) -> Option<Self> {
        let exe_dir = exe.parent().filter(|dir| !dir.as_os_str().is_empty())?;
        Some(Self {
            exe_dir: exe_dir.to_path_buf(),
            user_dir: per_user.join(APP_DIR_NAME),
        })
    }

    /// The data folder, checked on the real file system.
    #[must_use]
    pub fn data_dir(&self) -> DataDir {
        pick_data_dir(&self.exe_dir, &self.user_dir, Path::is_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_test_support::tempdir::TempDir;
    use std::cell::RefCell;

    fn dirs() -> (PathBuf, PathBuf) {
        (PathBuf::from("app"), PathBuf::from("user"))
    }

    #[test]
    fn a_data_folder_beside_the_exe_is_portable() {
        let (exe, user) = dirs();
        let got = pick_data_dir(&exe, &user, |_| true);
        assert_eq!(got, DataDir::Portable(exe.join(PORTABLE_DIR)));
    }

    #[test]
    fn no_data_folder_is_installed() {
        let (exe, user) = dirs();
        let got = pick_data_dir(&exe, &user, |_| false);
        assert_eq!(got, DataDir::Installed(user));
    }

    #[test]
    fn only_the_data_path_beside_the_exe_is_checked() {
        let (exe, user) = dirs();
        let asked = RefCell::new(Vec::new());
        let _ = pick_data_dir(&exe, &user, |p| {
            asked.borrow_mut().push(p.to_path_buf());
            false
        });
        assert_eq!(asked.into_inner(), vec![exe.join(PORTABLE_DIR)]);
    }

    #[test]
    fn the_sealed_folders_differ() {
        let dirs = [
            CLIP_DIR, SEALED_DIR, VAULT_DIR, VOICE_DIR, GUARD_DIR, SNIP_DIR,
        ];
        let apart = dirs
            .iter()
            .enumerate()
            .all(|(i, a)| !dirs[i + 1..].contains(a));
        assert!(apart, "{dirs:?}");
        assert_eq!(VAULT_DIR, "quickfill", "ADR-0038 decision 2");
        assert_eq!(VOICE_DIR, "voice", "the voice design's store");
    }

    #[test]
    fn the_snips_folder_is_apart_from_the_others_and_holds_its_unsaved_part() {
        assert_eq!((SNIP_DIR, UNSAVED_DIR), ("snips", "unsaved"), "the plan's");
        let others = [CLIP_DIR, SEALED_DIR, VAULT_DIR, VOICE_DIR, PORTABLE_DIR];
        assert!(!others.contains(&SNIP_DIR), "{others:?}");
        let data = Path::new("data");
        let unsaved = snip_dirs(data);
        assert_eq!(unsaved.0, data.join(SNIP_DIR));
        assert_eq!(unsaved.1, data.join(SNIP_DIR).join(UNSAVED_DIR));
    }

    #[test]
    fn a_program_gives_its_folder_and_the_app_folder_in_the_per_user_one() {
        let exe = Path::new("root").join("app").join("keyxtend");
        let got = AppDirs::of(&exe, Path::new("home")).unwrap();
        assert_eq!(got.exe_dir, Path::new("root").join("app"));
        assert_eq!(got.user_dir, Path::new("home").join(APP_DIR_NAME));
    }

    #[test]
    fn a_program_path_with_no_folder_gives_none() {
        assert_eq!(AppDirs::of(Path::new("keyxtend"), Path::new("home")), None);
    }

    #[test]
    fn the_path_is_the_folder_of_either_edition() {
        let (portable, installed) = (PathBuf::from("p"), PathBuf::from("i"));
        assert_eq!(DataDir::Portable(portable.clone()).path(), portable);
        assert_eq!(DataDir::Installed(installed.clone()).path(), installed);
    }

    fn real(exe: &TempDir, user: &TempDir) -> DataDir {
        let dirs = AppDirs {
            exe_dir: exe.path().to_path_buf(),
            user_dir: user.path().to_path_buf(),
        };
        dirs.data_dir()
    }

    #[test]
    fn a_real_data_folder_is_portable() {
        let (exe, user) = (TempDir::new("exe").unwrap(), TempDir::new("user").unwrap());
        std::fs::create_dir(exe.path().join(PORTABLE_DIR)).unwrap();
        let want = DataDir::Portable(exe.path().join(PORTABLE_DIR));
        assert_eq!(real(&exe, &user), want);
    }

    #[test]
    fn a_real_file_named_data_is_installed() {
        let (exe, user) = (TempDir::new("exe").unwrap(), TempDir::new("user").unwrap());
        std::fs::write(exe.path().join(PORTABLE_DIR), "x").unwrap();
        let want = DataDir::Installed(user.path().to_path_buf());
        assert_eq!(real(&exe, &user), want);
    }

    #[test]
    fn a_real_empty_folder_is_installed() {
        let (exe, user) = (TempDir::new("exe").unwrap(), TempDir::new("user").unwrap());
        let want = DataDir::Installed(user.path().to_path_buf());
        assert_eq!(real(&exe, &user), want);
    }
}
