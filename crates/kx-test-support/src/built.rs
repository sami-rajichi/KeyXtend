//! Where Cargo puts what it builds beside the running test program: programs in the profile's folder, such as
//! `target/debug`, and each package's own output in `build/<package>/<hash>/out` there.

use std::path::{Path, PathBuf};
use std::{env, fs};

/// The folder of every package's output, in the profile's folder.
const BUILD: &str = "build";
/// The folder of one build's files, in its hash's folder.
const OUT: &str = "out";

/// The folder of the running test program's profile, or `None` when Cargo did not build it.
#[must_use]
pub fn profile_dir() -> Option<PathBuf> {
    profile_of(&env::current_exe().ok()?).map(Path::to_path_buf)
}

/// The `file` Cargo built last for `package` in that profile; every set of features has a hash of its own.
#[must_use]
pub fn newest(package: &str, file: &str) -> Option<PathBuf> {
    newest_in(&profile_dir()?, package, file)
}

/// The profile's folder above the program `exe`.
fn profile_of(exe: &Path) -> Option<&Path> {
    let build = exe
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == BUILD))?;
    build.parent()
}

/// The newest `file` of `package` under the folder `profile`.
fn newest_in(profile: &Path, package: &str, file: &str) -> Option<PathBuf> {
    let hashes = fs::read_dir(profile.join(BUILD).join(package)).ok()?;
    let files = hashes.filter_map(|h| Some(h.ok()?.path().join(OUT).join(file)));
    let dated = files.filter_map(|f| Some((fs::metadata(&f).ok()?.modified().ok()?, f)));
    dated.max().map(|(_, f)| f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tempdir::TempDir;
    use std::time::{Duration, SystemTime};

    #[test]
    fn the_profiles_folder_holds_the_build_folder() {
        let profile = Path::new("target").join("debug");
        let exe = profile.join(BUILD).join("kx-a").join("1a2b").join(OUT);
        assert_eq!(profile_of(&exe.join("a-1a2b.exe")), Some(&*profile));
        assert_eq!(profile_of(&profile.join("a.exe")), None);
        assert!(profile_dir().unwrap().join(BUILD).is_dir(), "this test's");
    }

    #[test]
    fn the_newest_build_of_a_file_is_taken_and_a_missing_one_is_none() {
        let dir = TempDir::new("built").unwrap();
        let outs =
            ["1a", "2b", "3c"].map(|h| dir.path().join(BUILD).join("kx-a").join(h).join(OUT));
        for (out, age) in outs.iter().zip([9, 1, 5]) {
            fs::create_dir_all(out).unwrap();
            let file = fs::File::create(out.join("a.dll")).unwrap();
            let at = SystemTime::UNIX_EPOCH + Duration::from_secs(100 - age);
            file.set_modified(at).unwrap();
        }
        let found = |package, file| newest_in(dir.path(), package, file);
        assert_eq!(found("kx-a", "a.dll"), Some(outs[1].join("a.dll")));
        assert_eq!(found("kx-a", "b.dll"), None);
        assert_eq!(found("kx-b", "a.dll"), None);
    }
}
