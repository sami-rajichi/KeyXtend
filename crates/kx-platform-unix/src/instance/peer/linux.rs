//! A process on Linux: held by a pidfd, its program and user read from `/proc`, and a socket's sender by `SO_PEERCRED`.

use super::super::{Proc, ids};
use super::timespec;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::net::sockopt::socket_peercred;
use rustix::process::{Pid, PidfdFlags, Signal, Uid, pidfd_open, pidfd_send_signal};
use std::fs;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// The user at the other end of `stream`.
pub(in crate::instance) fn sender(stream: &UnixStream) -> Option<Uid> {
    socket_peercred(stream).ok().map(|peer| peer.uid)
}

/// A process, held by its pidfd.
pub(in crate::instance) struct Held {
    pid: Pid,
    fd: OwnedFd,
}

impl Held {
    /// Process `pid`, while it runs.
    pub(in crate::instance) fn of(pid: Pid) -> Option<Self> {
        let fd = pidfd_open(pid, PidfdFlags::empty()).ok()?;
        Some(Self { pid, fd })
    }

    /// True when it runs as this user the same program as this process, also after an update put a new file in its place.
    pub(in crate::instance) fn ours(&self, proc: &Proc) -> bool {
        let theirs = proc.root.join(self.pid.as_raw_nonzero().to_string());
        let mine = proc.root.join(&proc.me);
        let same_user = fs::metadata(&theirs).is_ok_and(|m| m.uid() == ids::user().as_raw());
        same_user && program(&theirs, proc).is_some_and(|p| program(&mine, proc) == Some(p))
    }

    /// Ends it, then waits `wait` at most for it to go.
    pub(in crate::instance) fn end(self, wait: Duration) {
        // A refusal means it is going already.
        let _ = pidfd_send_signal(&self.fd, Signal::KILL);
        let mut fds = [PollFd::new(&self.fd, PollFlags::IN)];
        // A copy still going after the wait ends alone.
        let _ = poll(&mut fds, Some(&timespec(wait)));
    }
}

/// The whole path of the program the process folder `dir` shows, without the ending the kernel gives a file that is gone.
fn program(dir: &Path, proc: &Proc) -> Option<Vec<u8>> {
    let link = fs::read_link(dir.join(&proc.exe)).ok()?;
    let path = link.as_os_str().as_bytes();
    let gone = proc.gone.as_bytes();
    Some(path.strip_suffix(gone).unwrap_or(path).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{TABLE, Table};
    use kx_test_support::tempdir::TempDir;
    use rustix::process::getpid;
    use std::os::unix::fs::symlink;

    /// True when a process that runs `theirs` counts as one of ours, which runs `mine`, by a made `/proc`.
    fn same(mine: &str, theirs: &str) -> bool {
        let root = TempDir::new("i-proc").unwrap();
        let mut proc = toml::from_str::<Table>(TABLE).unwrap().proc;
        root.path().clone_into(&mut proc.root);
        let me = getpid();
        let id = me.as_raw_nonzero().to_string();
        for (name, program) in [(&proc.me, mine), (&id, theirs)] {
            let folder = root.path().join(name);
            fs::create_dir(&folder).unwrap();
            symlink(program, folder.join(&proc.exe)).unwrap();
        }
        Held::of(me).unwrap().ours(&proc)
    }

    /// The kernel marks a program whose file is gone, as an update's old copy is.
    #[test]
    fn a_copy_an_update_replaced_is_still_ours() {
        let (new, old) = ("/opt/k/bin/k", "/opt/k/bin/k (deleted)");
        for (mine, theirs) in [(new, new), (new, old), (old, new), (old, old)] {
            assert!(same(mine, theirs), "{mine} and {theirs}");
        }
    }

    #[test]
    fn another_program_is_never_ours_gone_or_not() {
        for theirs in [
            "/home/u/bin/k",
            "/home/u/bin/k (deleted)",
            "/opt/k/bin/k2 (deleted)",
            "/opt/k/bin/k(deleted)",
            "/opt/k/bin/k (deleted) (deleted)",
        ] {
            assert!(!same("/opt/k/bin/k", theirs), "{theirs}");
        }
    }
}
