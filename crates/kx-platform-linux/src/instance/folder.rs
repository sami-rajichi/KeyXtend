//! The app's folder in the runtime folder: the runtime folder must be ours and closed to others' writes, the app's
//! folder ours alone. On Linux both are checked through handles, and each file in it opens relative to that handle,
//! never through a link.

/// The permission bits of a file mode, as POSIX lays them out.
const PERM_BITS: u32 = 0o777;
/// The group's and others' write bits.
const OTHERS_WRITE: u32 = 0o022;

/// True when an entry with `mode`, owned by `owner`, is a real folder of user `me` with no permission beyond `want`.
pub(super) fn private(is_dir: bool, mode: u32, owner: u32, me: u32, want: u32) -> bool {
    is_dir && owner == me && mode & PERM_BITS & !want == 0
}

/// True when an entry with `mode`, owned by `owner`, is a folder of user `me` that no one else may write in.
pub(crate) fn guarded(is_dir: bool, mode: u32, owner: u32, me: u32) -> bool {
    is_dir && owner == me && mode & OTHERS_WRITE == 0
}

#[cfg(target_os = "linux")]
pub(super) use linux::{check, make};
#[cfg(target_os = "linux")]
pub(crate) use linux::{create, read, remove};

#[cfg(target_os = "linux")]
mod linux {
    use super::{guarded, private};
    use rustix::fs::{self as rfs, AtFlags, FileType, Mode, OFlags, Stat, fstat, mkdirat, openat};
    use rustix::io::Errno;
    use rustix::process::geteuid;
    use std::fs::File;
    use std::io;
    use std::os::fd::{AsFd, OwnedFd};
    use std::path::Path;

    /// How a folder is opened: to read, as a folder, closed in a started program.
    const DIR: OFlags = OFlags::RDONLY
        .union(OFlags::DIRECTORY)
        .union(OFlags::CLOEXEC);
    /// How a file in the app's folder is opened: never through a link, closed in a started program.
    const FILE: OFlags = OFlags::NOFOLLOW.union(OFlags::CLOEXEC);

    /// Makes the app's folder `app` in runtime folder `root` with `mode` unless it is there, then opens it as `check`.
    pub(crate) fn make(root: &Path, app: &str, mode: u32) -> io::Result<OwnedFd> {
        opened(root, app, mode, true)
    }

    /// Opens the app's folder `app` in runtime folder `root` and checks both through their handles.
    ///
    /// # Errors
    /// The OS's error when a folder cannot be opened, `ELOOP` for a link, `EACCES` when either is not ours as it must be.
    pub(crate) fn check(root: &Path, app: &str, mode: u32) -> io::Result<OwnedFd> {
        opened(root, app, mode, false)
    }

    /// The steps of `make` and `check`.
    fn opened(root: &Path, app: &str, mode: u32, making: bool) -> io::Result<OwnedFd> {
        let me = geteuid().as_raw();
        let parent = rfs::open(root, DIR, Mode::empty())?;
        let st = fstat(&parent)?;
        if !guarded(is_dir(&st), st.st_mode, st.st_uid, me) {
            return Err(Errno::ACCESS.into());
        }
        if making {
            match mkdirat(&parent, app, Mode::from_raw_mode(mode)) {
                Ok(()) | Err(Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
        }
        let dir = openat(&parent, app, DIR | OFlags::NOFOLLOW, Mode::empty())?;
        let st = fstat(&dir)?;
        if private(is_dir(&st), st.st_mode, st.st_uid, me, mode) {
            Ok(dir)
        } else {
            Err(Errno::ACCESS.into())
        }
    }

    /// True when `st` is a folder's.
    fn is_dir(st: &Stat) -> bool {
        FileType::from_raw_mode(st.st_mode).is_dir()
    }

    /// Opens file `name` in folder `dir` to read and write, made with `mode` when missing and emptied when `empty`.
    pub(crate) fn create(dir: impl AsFd, name: &str, mode: u32, empty: bool) -> io::Result<File> {
        let mut flags = FILE | OFlags::RDWR | OFlags::CREATE;
        flags.set(OFlags::TRUNC, empty);
        Ok(File::from(openat(
            dir,
            name,
            flags,
            Mode::from_raw_mode(mode),
        )?))
    }

    /// Opens file `name` in folder `dir` to read.
    pub(crate) fn read(dir: impl AsFd, name: &str) -> io::Result<File> {
        Ok(File::from(openat(
            dir,
            name,
            FILE | OFlags::RDONLY,
            Mode::empty(),
        )?))
    }

    /// Removes entry `name` from folder `dir`; a link goes, never what it names.
    pub(crate) fn remove(dir: impl AsFd, name: &str) -> io::Result<()> {
        rfs::unlinkat(dir, name, AtFlags::empty()).map_err(io::Error::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The folder mode the table asks for.
    const WANT: u32 = 0o700;
    /// A user id.
    const ME: u32 = 1000;
    /// The type bits of a folder in a full mode.
    const DIR_BITS: u32 = 0o040_000;

    #[test]
    fn a_folder_of_ours_with_no_other_bits_is_private() {
        assert!(private(true, DIR_BITS | 0o700, ME, ME, WANT));
        assert!(private(true, DIR_BITS | 0o500, ME, ME, WANT), "fewer bits");
    }

    #[test]
    fn another_owner_a_group_or_other_bit_or_a_non_folder_is_refused() {
        assert!(!private(true, 0o700, ME + 1, ME, WANT), "another owner");
        for mode in [0o710, 0o701, 0o740, 0o770, 0o777] {
            assert!(!private(true, mode, ME, ME, WANT), "{mode:o}");
        }
        assert!(!private(false, 0o700, ME, ME, WANT), "a file or a link");
    }

    #[test]
    fn a_runtime_folder_of_ours_that_no_one_else_may_write_in_is_guarded() {
        for mode in [0o700, 0o755, 0o711, DIR_BITS | 0o700] {
            assert!(guarded(true, mode, ME, ME), "{mode:o}");
        }
    }

    #[test]
    fn a_runtime_folder_another_may_write_in_or_owns_is_refused() {
        for mode in [0o720, 0o702, 0o770, 0o777, 0o1777] {
            assert!(!guarded(true, mode, ME, ME), "{mode:o}");
        }
        assert!(!guarded(true, 0o700, ME + 1, ME), "another owner");
        assert!(!guarded(false, 0o700, ME, ME), "not a folder");
    }
}
