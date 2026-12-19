//! Folders this user alone may write in: the app's folder in the runtime folder must be ours alone, and the folder above
//! it ours and closed to others' writes. Both are checked through handles, and each file in one opens relative to that
//! handle, never through a link.

/// The permission bits of a file mode, as POSIX lays them out.
const PERM_BITS: u32 = 0o777;
/// The group's and others' write bits.
const OTHERS_WRITE: u32 = 0o022;

/// True when an entry of the right kind (`kind`), with `mode` and owned by `owner`, is user `me`'s with no permission
/// beyond `want`.
pub(crate) fn private(kind: bool, mode: u32, owner: u32, me: u32, want: u32) -> bool {
    kind && owner == me && mode & PERM_BITS & !want == 0
}

/// True when an entry with `mode`, owned by `owner`, is a folder of user `me` that no one else may write in.
#[must_use]
pub fn guarded(is_dir: bool, mode: u32, owner: u32, me: u32) -> bool {
    is_dir && owner == me && mode & OTHERS_WRITE == 0
}

#[cfg(unix)]
pub(crate) use unix::{check, check_in, make, make_in};
#[cfg(unix)]
pub use unix::{create, read, remove};

#[cfg(unix)]
mod unix {
    use super::{guarded, private};
    use rustix::fs::{self as rfs, AtFlags, Mode, OFlags, RawMode, mkdirat, openat};
    use rustix::io::Errno;
    use rustix::process::geteuid;
    use std::fs::File;
    use std::io;
    use std::os::fd::{AsFd, OwnedFd};
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;

    /// How a folder is opened: to read, as a folder, closed in a started program.
    const DIR: OFlags = OFlags::RDONLY
        .union(OFlags::DIRECTORY)
        .union(OFlags::CLOEXEC);
    /// How a file in the app's folder is opened: never through a link, closed in a started program.
    const FILE: OFlags = OFlags::NOFOLLOW.union(OFlags::CLOEXEC);
    /// A rule on a folder's kind, mode and owner for this user.
    type Rule = fn(bool, u32, u32, u32) -> bool;

    /// Makes the app's folder `app` in runtime folder `root` with `mode` unless it is there, then opens it as `check`.
    pub(crate) fn make(root: &Path, app: &str, mode: u32) -> io::Result<OwnedFd> {
        opened(root, app, mode, true, guarded)
    }

    /// Opens the app's folder `app` in runtime folder `root` and checks both through their handles.
    ///
    /// # Errors
    /// The OS's error when a folder cannot be opened, `ELOOP` for a link, `EACCES` when either is not ours as it must be.
    pub(crate) fn check(root: &Path, app: &str, mode: u32) -> io::Result<OwnedFd> {
        opened(root, app, mode, false, guarded)
    }

    /// As `make`, in any folder `root`: only the made folder's own handle is trusted, so a group may write in `root`.
    pub(crate) fn make_in(root: &Path, app: &str, mode: u32) -> io::Result<OwnedFd> {
        opened(root, app, mode, true, any)
    }

    /// As `check`, in any folder `root`, trusted as `make_in` trusts it.
    ///
    /// # Errors
    /// The OS's error when a folder cannot be opened, `ELOOP` for a link, `EACCES` when `app` is not ours alone.
    pub(crate) fn check_in(root: &Path, app: &str, mode: u32) -> io::Result<OwnedFd> {
        opened(root, app, mode, false, any)
    }

    /// Takes any folder above: a link or another's write there can swap in only a folder that `private` refuses.
    const fn any(_: bool, _: u32, _: u32, _: u32) -> bool {
        true
    }

    /// The steps of `make` and `check`, whose folder above must pass `above`.
    fn opened(root: &Path, app: &str, mode: u32, making: bool, above: Rule) -> io::Result<OwnedFd> {
        let parent = trusted(rfs::open(root, DIR, Mode::empty())?, above)?;
        if making {
            match mkdirat(&parent, app, bits(mode)) {
                Ok(()) | Err(Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
        }
        let dir = openat(&parent, app, DIR | OFlags::NOFOLLOW, Mode::empty())?;
        trusted(dir, |is_dir, got, owner, me| {
            private(is_dir, got, owner, me, mode)
        })
    }

    /// `entry` when `rule` takes its kind, mode and owner for this user, else `EACCES`.
    fn trusted(entry: OwnedFd, rule: impl Fn(bool, u32, u32, u32) -> bool) -> io::Result<OwnedFd> {
        let entry = File::from(entry);
        let is = entry.metadata()?;
        if rule(is.is_dir(), is.mode(), is.uid(), geteuid().as_raw()) {
            Ok(entry.into())
        } else {
            Err(Errno::ACCESS.into())
        }
    }

    /// Mode `mode` as the system takes it, whose number is 16 bits wide on macOS.
    fn bits(mode: u32) -> Mode {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "The bits past the permissions are not asked for."
        )]
        let raw = mode as RawMode;
        Mode::from_raw_mode(raw)
    }

    /// Opens file `name` in folder `dir` to read and write, made with `mode` when missing and emptied when `empty`.
    ///
    /// # Errors
    /// The OS's error, `ELOOP` for a link.
    pub fn create(dir: impl AsFd, name: &str, mode: u32, empty: bool) -> io::Result<File> {
        let mut flags = FILE | OFlags::RDWR | OFlags::CREATE;
        flags.set(OFlags::TRUNC, empty);
        Ok(File::from(openat(dir, name, flags, bits(mode))?))
    }

    /// Opens file `name` in folder `dir` to read.
    ///
    /// # Errors
    /// The OS's error, `ELOOP` for a link.
    pub fn read(dir: impl AsFd, name: &str) -> io::Result<File> {
        Ok(File::from(openat(
            dir,
            name,
            FILE | OFlags::RDONLY,
            Mode::empty(),
        )?))
    }

    /// Removes entry `name` from folder `dir`; a link goes, never what it names.
    ///
    /// # Errors
    /// The OS's error, as for one that is not there.
    pub fn remove(dir: impl AsFd, name: &str) -> io::Result<()> {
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
