//! The hook's thread on Linux (ADR-0100, ADR-0107): it waits on every mouse, the wake and the device folder, hands each
//! frame to the host, takes in mice plugged in later and lets go of those pulled out or no longer this user's. Nothing
//! here logs an event.

use super::desk::LinDesk;
use super::guard::Beat;
use super::host::{Desk, Host};
use kx_module_api::Mono;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::{Errno, read};
use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The run's own ends: the wake, the device folder's watch, the stop and the guard's beat.
pub(super) struct Ends {
    pub wake: Arc<OwnedFd>,
    pub folder: Option<OwnedFd>,
    pub stop: Arc<AtomicBool>,
    pub beat: Arc<Beat>,
}

/// Runs the hook until the stop or the guard gave the mice back, then lets go of what the engine holds.
pub(super) fn work(mut host: Host<LinDesk>, ends: &Ends) {
    while !ends.stop.load(Ordering::Acquire) && !ends.beat.gave_up() {
        let Ok(ready) = wait(&mut host, ends) else {
            break;
        };
        ends.beat.busy(host.desk.now());
        let room = host.desk.t.devices.drain;
        drain(&ends.wake, room);
        heard(&mut host, &ready.mice, &ends.beat);
        if let Some(f) = ends.folder.as_ref().filter(|_| ready.folder) {
            drain(f, room);
            let barred = host.desk.barred();
            let_go(&mut host, &barred, &ends.beat);
            host.desk.scan(&ends.beat);
        }
        host.turn(ready.woke);
        host.desk.refresh();
        ends.beat.idle();
    }
    ends.beat.busy(host.desk.now());
    host.stop();
    host.desk.release();
    ends.beat.idle();
}

/// What woke the wait: the run's wake, the folder's change, and which mice have something to read.
struct Ready {
    woke: bool,
    folder: bool,
    mice: Vec<bool>,
}

/// Waits for a frame, the wake, the folder or the engine's deadline.
fn wait(host: &mut Host<LinDesk>, ends: &Ends) -> rustix::io::Result<Ready> {
    let timeout = host.deadline().map(|due| span(due, host.desk.now()));
    let mut fds = vec![PollFd::new(&*ends.wake, PollFlags::IN)];
    fds.extend(ends.folder.iter().map(|f| PollFd::new(f, PollFlags::IN)));
    let mice = host.desk.mice.iter();
    fds.extend(mice.map(|m| PollFd::new(m.dev.fd(), PollFlags::IN)));
    match poll(&mut fds, timeout.as_ref()) {
        Ok(_) | Err(Errno::INTR) => {}
        Err(e) => return Err(e),
    }
    let on = |f: &PollFd<'_>| !f.revents().is_empty();
    let skip = 1 + usize::from(ends.folder.is_some());
    Ok(Ready {
        woke: fds.first().is_some_and(on),
        folder: ends.folder.is_some() && fds.get(1).is_some_and(on),
        mice: fds.iter().skip(skip).map(on).collect(),
    })
}

/// Hands each ready mouse's frames to the host, and takes one that waited for its buttons once they are up; a mouse that
/// fails, as one pulled out, is let go.
fn heard(host: &mut Host<LinDesk>, ready: &[bool], beat: &Beat) {
    let t = host.desk.t;
    let mut gone = Vec::new();
    for (i, _) in ready.iter().enumerate().filter(|(_, on)| **on) {
        let Some(m) = host.desk.mice.get_mut(i) else {
            continue;
        };
        if !m.ours {
            match m.dev.take(t) {
                Ok(ours) => m.ours = ours,
                Err(_) => gone.push(i),
            }
            continue;
        }
        let dev = m.dev();
        match m.dev.frames(t) {
            Ok(frames) => frames.iter().for_each(|f| host.frame(dev, f)),
            Err(_) => gone.push(i),
        }
    }
    let_go(host, &gone, beat);
}

/// Lets go of the mice at `gone`, given lowest first: each lifts what it held, then goes back to the system.
fn let_go(host: &mut Host<LinDesk>, gone: &[usize], beat: &Beat) {
    let t = host.desk.t;
    for &i in gone.iter().rev() {
        let Some(m) = host.desk.mice.get_mut(i) else {
            continue;
        };
        let dev = m.dev();
        if let Some(lift) = m.dev.lift(t) {
            host.frame(dev, &lift);
        }
        let m = host.desk.mice.remove(i);
        m.dev.free(t);
        beat.forget(m.id);
        host.gone(m.id);
    }
}

/// The time from `now` until `due`; none when it passed.
fn span(due: Mono, now: Mono) -> Timespec {
    let d = Duration::from_micros(due.as_us().saturating_sub(now.as_us()));
    Timespec {
        tv_sec: i64::try_from(d.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(d.subsec_nanos()),
    }
}

/// Reads all that waits on `fd`, which never blocks, `room` bytes at a time.
fn drain(fd: &OwnedFd, room: usize) {
    let mut buf = vec![0u8; room];
    while matches!(read(fd, &mut buf), Ok(n) if n > 0) {}
}
