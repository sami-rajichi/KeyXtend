//! A process on Linux: held by a pidfd, its program and user read from `/proc`, and a socket's sender by `SO_PEERCRED`.

use super::super::{Proc, ids};
use super::timespec;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::net::sockopt::socket_peercred;
use rustix::process::{Pid, PidfdFlags, Signal, Uid, pidfd_open, pidfd_send_signal};
use std::fs;
use std::os::fd::OwnedFd;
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

    /// True when it runs as this user the same program as this process.
    pub(in crate::instance) fn ours(&self, proc: &Proc) -> bool {
        let theirs = proc.root.join(self.pid.as_raw_nonzero().to_string());
        let mine = proc.root.join(&proc.me);
        let same_user = fs::metadata(&theirs).is_ok_and(|m| m.uid() == ids::user().as_raw());
        let program = |dir: &Path| fs::read_link(dir.join(&proc.exe)).ok();
        same_user && program(&theirs).is_some_and(|p| program(&mine) == Some(p))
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
