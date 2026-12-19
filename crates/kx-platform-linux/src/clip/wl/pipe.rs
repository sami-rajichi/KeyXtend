//! One transfer through a pipe: the other app writes or reads its end, and our side waits `wait` at most for each
//! piece, never reading past the cap and one byte.

use kx_module_api::Zeroizing;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::{Errno, ioctl_fionbio, read, write};
use rustix::pipe::{PipeFlags, pipe_with};
use std::os::fd::{AsFd, OwnedFd};
use std::time::Duration;

/// What a read brought.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Drained {
    /// Every byte, up to the sender's end.
    Whole(Vec<u8>),
    /// At least this many bytes, past the cap, so the rest was left.
    Over(u64),
    /// The sender stayed silent past the wait, or the pipe failed.
    Lost,
}

/// A new pipe, its read end first, closed in a started program; only our read end waits on nothing.
pub(super) fn pipe() -> Option<(OwnedFd, OwnedFd)> {
    let (ours, theirs) = pipe_with(PipeFlags::CLOEXEC).ok()?;
    ioctl_fionbio(&ours, true).ok()?;
    Some((ours, theirs))
}

/// Reads `from` to the sender's end in pieces of `piece` bytes, each within `wait`, stopping once past `cap`.
pub(super) fn drain(from: &OwnedFd, cap: u64, piece: usize, wait: Duration) -> Drained {
    let mut got = Vec::new();
    let mut buf = Zeroizing::new(vec![0; piece.max(1)]);
    loop {
        if !ready(from, PollFlags::IN, wait) {
            return Drained::Lost;
        }
        match read(from, &mut buf[..]) {
            Ok(0) => return Drained::Whole(got),
            Ok(n) => got.extend_from_slice(buf.get(..n).unwrap_or_default()),
            Err(Errno::AGAIN | Errno::INTR) => continue,
            Err(_) => return Drained::Lost,
        }
        let had = u64::try_from(got.len()).unwrap_or(u64::MAX);
        if had > cap {
            got.fill(0);
            return Drained::Over(had);
        }
    }
}

/// Writes `bytes` whole to `to`, each piece within `wait`; false when the reader went or stalled.
pub(super) fn fill(to: &OwnedFd, bytes: &[u8], wait: Duration) -> bool {
    if ioctl_fionbio(to, true).is_err() {
        return false;
    }
    let mut sent = 0;
    while let Some(rest) = bytes.get(sent..).filter(|r| !r.is_empty()) {
        if !ready(to, PollFlags::OUT, wait) {
            return false;
        }
        match write(to, rest) {
            Ok(n) => sent += n,
            Err(Errno::AGAIN | Errno::INTR) => {}
            Err(_) => return false,
        }
    }
    true
}

/// Whether `fd` is ready as `event` says within `wait`; a hang-up counts, so the next call sees the end.
fn ready(fd: impl AsFd, event: PollFlags, wait: Duration) -> bool {
    let limit = Timespec {
        tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(wait.subsec_nanos()),
    };
    let mut fds = [PollFd::new(&fd, event)];
    loop {
        match poll(&mut fds, Some(&limit)) {
            Ok(0) => return false,
            Ok(_) => return true,
            Err(Errno::INTR) => {}
            Err(_) => return false,
        }
    }
}

#[cfg(test)]
mod tests;
