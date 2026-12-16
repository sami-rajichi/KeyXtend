//! A process on macOS: its end heard through a kernel queue from before it is checked, so one that went shows; its program
//! and user from `libproc`, and a socket's sender by `getpeereid`.
#![allow(
    unsafe_code,
    reason = "Four C library calls that fill locals; each says why it is sound."
)]

use super::super::{Proc, ids};
use super::timespec;
use rustix::event::kqueue::{
    Event, EventFilter, EventFlags, ProcessEvents, kevent_timespec, kqueue,
};
use rustix::process::{Pid, Signal, Uid, kill_process};
use std::mem::{MaybeUninit, size_of};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::ptr;
use std::time::Duration;

/// The longest program path `libproc` gives.
const PATH_MAX: usize = libc::PROC_PIDPATHINFO_MAXSIZE as usize;

/// The user at the other end of `stream`.
pub(in crate::instance) fn sender(stream: &UnixStream) -> Option<Uid> {
    let (mut user, mut group) = (0, 0);
    // SAFETY: the stream's descriptor is open, and both pointers name live locals the call fills.
    let got = unsafe { libc::getpeereid(stream.as_raw_fd(), &raw mut user, &raw mut group) };
    (got == 0).then(|| Uid::from_raw(user))
}

/// A process, its end heard on a kernel queue.
pub(in crate::instance) struct Held {
    pid: Pid,
    ends: OwnedFd,
}

impl Held {
    /// Process `pid`, while it runs.
    pub(in crate::instance) fn of(pid: Pid) -> Option<Self> {
        let ends = kqueue().ok()?;
        let filter = EventFilter::Proc {
            pid,
            flags: ProcessEvents::EXIT,
        };
        let asked = Event::new(filter, EventFlags::ADD, ptr::null_mut());
        let mut none: [Event; 0] = [];
        // SAFETY: the event names a process, never a descriptor, so none must stay open.
        unsafe { kevent_timespec(&ends, &[asked], &mut none[..], None) }.ok()?;
        Some(Self { pid, ends })
    }

    /// True when it runs as this user the same program as this process, and has not gone since it was held.
    pub(in crate::instance) fn ours(&self, _: &Proc) -> bool {
        let pid = self.pid.as_raw_nonzero().get();
        let me = i32::try_from(ids::pid()).ok().and_then(program);
        user(pid) == Some(ids::user().as_raw())
            && program(pid).is_some_and(|p| me == Some(p))
            && !self.gone(Duration::ZERO)
    }

    /// Ends it, then waits `wait` at most for it to go.
    pub(in crate::instance) fn end(self, wait: Duration) {
        // A refusal means it is going already, and one still going after the wait ends alone.
        let _ = kill_process(self.pid, Signal::KILL);
        self.gone(wait);
    }

    /// True once it has ended, waiting `wait` at most.
    fn gone(&self, wait: Duration) -> bool {
        let mut heard = Vec::with_capacity(1);
        let wait = timespec(wait);
        // SAFETY: no change is asked, so no descriptor is named.
        let got = unsafe {
            kevent_timespec(
                &self.ends,
                &[],
                rustix::buffer::spare_capacity(&mut heard),
                Some(&wait),
            )
        };
        got.is_ok_and(|n| n > 0)
    }
}

/// The program process `pid` runs.
fn program(pid: i32) -> Option<Vec<u8>> {
    let mut path = vec![0_u8; PATH_MAX];
    let size = u32::try_from(path.len()).ok()?;
    // SAFETY: the pointer and the size name `path`, which the call fills and does not keep.
    let len = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), size) };
    path.truncate(usize::try_from(len).ok().filter(|&n| n > 0)?);
    Some(path)
}

/// The user process `pid` runs as.
fn user(pid: i32) -> Option<u32> {
    let mut info = MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = i32::try_from(size_of::<libc::proc_bsdinfo>()).ok()?;
    // SAFETY: the pointer and the size name `info`, which the call fills and does not keep.
    let got = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        )
    };
    // SAFETY: the call says it filled the whole struct.
    (got == size).then(|| unsafe { info.assume_init() }.pbi_uid)
}
