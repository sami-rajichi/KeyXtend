//! The hook's thread on Linux (ADR-0100): it waits on every grabbed mouse, the wake and the device folder, hands each
//! frame to the host, takes in mice plugged in later and lets go of those pulled out. Nothing here logs an event.

use super::Table;
use super::dev::{Copy, Device};
use super::frame::Raw;
use super::guard::Beat;
use super::host::{Desk, Dev, Host, Look, stale};
use super::place::Scale;
use super::sys::may_point;
use crate::selection::near;
use crate::x11::{Link, X, areas, client, pointer, whole};
use kx_module_api::ports::{BASE_DPI, Point, Rect, Screen};
use kx_module_api::{Clock, Mono};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::{Errno, read};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// A grabbed mouse, its copy and, for a tablet, its axes' scale.
pub(super) struct Grabbed {
    id: u64,
    dev: Device,
    copy: Copy,
    scale: Option<Scale>,
}

/// The system's side of the host on Linux: the clock, the X server, the grabbed mice and the screens as last read.
pub(super) struct LinDesk {
    t: &'static Table,
    clock: Arc<dyn Clock>,
    x: Link,
    grabbed: Vec<Grabbed>,
    next: u64,
    screens: Vec<Screen>,
    read_at: Option<Mono>,
}

/// What `scan` met: a mouse or the copy maker it was not let open.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Met {
    pub denied: bool,
}

impl LinDesk {
    /// No mouse grabbed yet.
    pub(super) fn new(t: &'static Table, clock: Arc<dyn Clock>) -> Self {
        let (x, grabbed, next) = (Link::default(), Vec::new(), 0);
        Self {
            t,
            clock,
            x,
            grabbed,
            next,
            screens: Vec::new(),
            read_at: None,
        }
    }

    /// Reads the screens and their DPI again once they are the table's age, so a press never waits on them.
    pub(super) fn refresh(&mut self) {
        let now = self.clock.now();
        let every = Duration::from_millis(self.t.hook.screens_ms).as_micros();
        if !stale(self.read_at, now, u64::try_from(every).unwrap_or(u64::MAX)) {
            return;
        }
        if let Ok(x) = self.x.get() {
            self.screens = areas(&x);
        }
        self.read_at = Some(now);
    }

    /// True while a mouse is grabbed.
    pub(super) fn holds(&self) -> bool {
        !self.grabbed.is_empty()
    }

    /// Gives every mouse back to the system before its copy goes, so no press falls between them.
    pub(super) fn release(&mut self) {
        let t = self.t;
        for g in self.grabbed.drain(..) {
            let _ = g.dev.grab(t, false);
        }
    }

    /// Where the X server shows the pointer; the corner when it will not say.
    pub(super) fn pointer_at(&self) -> Point {
        let x = self.x.get().ok();
        x.and_then(|x| pointer(&x).ok())
            .map(|p| p.at)
            .unwrap_or_default()
    }

    /// Grabs each mouse in the device folder not grabbed yet, up to the table's most, each with its copy made first.
    pub(super) fn scan(&mut self, beat: &Beat) -> Met {
        let t = self.t;
        let mut met = Met::default();
        let desktop = self.x.get().ok().and_then(|x| desktop(&x));
        let listed = Path::new(&t.devices.sys.folder);
        for path in paths(t) {
            if self.grabbed.len() >= t.devices.most {
                break;
            }
            let held = self.grabbed.iter().any(|g| g.dev.path == path);
            if held || !may_point(t, listed, &path) {
                continue;
            }
            match take(t, &path, desktop) {
                Ok(Some((dev, copy, scale))) => {
                    self.next += 1;
                    beat.keep(self.next, dev.fd());
                    let id = self.next;
                    self.grabbed.push(Grabbed {
                        id,
                        dev,
                        copy,
                        scale,
                    });
                }
                Ok(None) => {}
                Err(e) => met.denied |= matches!(e, Errno::ACCESS | Errno::PERM),
            }
        }
        met
    }
}

impl Desk for LinDesk {
    fn now(&self) -> Mono {
        self.clock.now()
    }

    fn look(&self) -> Look {
        let blind = Look {
            dpi: BASE_DPI,
            ..Look::default()
        };
        let Ok(x) = self.x.get() else { return blind };
        let Ok(p) = pointer(&x) else { return blind };
        let spot = Rect {
            x: p.at.x,
            y: p.at.y,
            w: 1,
            h: 1,
        };
        Look {
            ours: p.on.is_some_and(|top| x.ours(client(&x, top, p.at))),
            dpi: near(&self.screens, Some(spot)).map_or(BASE_DPI, |s| s.dpi),
            at: p.on.map(|_| p.at),
        }
    }

    fn send(&mut self, dev: u64, raws: &[Raw]) -> bool {
        let found = self.grabbed.iter().find(|g| g.id == dev);
        found.is_some_and(|g| g.copy.send(raws).is_ok())
    }
}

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
        if let Some(f) = ends.folder.as_ref().filter(|_| ready.folder) {
            drain(f, room);
            host.desk.scan(&ends.beat);
        }
        heard(&mut host, &ready.devices, &ends.beat);
        host.turn(ready.woke);
        host.desk.refresh();
        ends.beat.idle();
    }
    host.stop();
    host.desk.release();
}

/// What woke the wait: the run's wake, the folder's change, and which grabbed mice have frames.
struct Ready {
    woke: bool,
    folder: bool,
    devices: Vec<bool>,
}

/// Waits for a frame, the wake, the folder or the engine's deadline.
fn wait(host: &mut Host<LinDesk>, ends: &Ends) -> rustix::io::Result<Ready> {
    let timeout = host.deadline().map(|due| span(due, host.desk.now()));
    let mut fds = vec![PollFd::new(&*ends.wake, PollFlags::IN)];
    fds.extend(ends.folder.iter().map(|f| PollFd::new(f, PollFlags::IN)));
    let devices = host.desk.grabbed.iter();
    fds.extend(devices.map(|g| PollFd::new(g.dev.fd(), PollFlags::IN)));
    match poll(&mut fds, timeout.as_ref()) {
        Ok(_) | Err(Errno::INTR) => {}
        Err(e) => return Err(e),
    }
    let on = |f: &PollFd<'_>| !f.revents().is_empty();
    let skip = 1 + usize::from(ends.folder.is_some());
    Ok(Ready {
        woke: fds.first().is_some_and(on),
        folder: ends.folder.is_some() && fds.get(1).is_some_and(on),
        devices: fds.iter().skip(skip).map(on).collect(),
    })
}

/// Hands each ready mouse's frames to the host; a mouse that fails, as one pulled out, lifts what it held and is let go.
fn heard(host: &mut Host<LinDesk>, ready: &[bool], beat: &Beat) {
    let t = host.desk.t;
    let mut gone = Vec::new();
    for (i, _) in ready.iter().enumerate().filter(|(_, on)| **on) {
        let Some(g) = host.desk.grabbed.get_mut(i) else {
            continue;
        };
        let dev = Dev {
            id: g.id,
            scale: g.scale,
        };
        let frames = g.dev.frames(t).unwrap_or_else(|_| {
            gone.push(i);
            g.dev.lift(t).into_iter().collect()
        });
        for f in &frames {
            host.frame(dev, f);
        }
    }
    for i in gone.into_iter().rev() {
        let g = host.desk.grabbed.remove(i);
        beat.forget(g.id);
        host.gone(g.id);
    }
}

/// A device grabbed, its copy and its scale.
type Taken = (Device, Copy, Option<Scale>);

/// Opens the device at `path`, makes its copy and grabs it; `None` for one that does not point or is held elsewhere.
fn take(t: &Table, path: &Path, desktop: Option<Rect>) -> rustix::io::Result<Option<Taken>> {
    let Some(dev) = Device::open(t, path)? else {
        return Ok(None);
    };
    let copy = Copy::make(t, &dev)?;
    if dev.grab(t, true).is_err() {
        return Ok(None);
    }
    let scale = dev.caps.ranges(t).zip(desktop);
    Ok(Some((
        dev,
        copy,
        scale.map(|((x, y), d)| Scale::new(x, y, d)),
    )))
}

/// The devices in the table's folder, by name.
fn paths(t: &Table) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(&t.devices.folder) else {
        return Vec::new();
    };
    let names = dir.flatten().map(|e| e.path());
    let mut all: Vec<PathBuf> = names
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&t.devices.prefix))
        })
        .collect();
    all.sort();
    all
}

/// The box around every screen, which a tablet's axes span.
fn desktop(x: &X) -> Option<Rect> {
    let all = whole(x);
    let first = all.first()?.0;
    let edge = |r: Rect| (r.x.saturating_add(r.w), r.y.saturating_add(r.h));
    let (mut a, mut b) = ((first.x, first.y), edge(first));
    for &(r, _) in &all {
        (a, b) = (
            (a.0.min(r.x), a.1.min(r.y)),
            (b.0.max(edge(r).0), b.1.max(edge(r).1)),
        );
    }
    Some(Rect {
        x: a.0,
        y: a.1,
        w: b.0.saturating_sub(a.0),
        h: b.1.saturating_sub(a.1),
    })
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
