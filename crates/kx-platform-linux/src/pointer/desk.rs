//! The system's side of the host on Linux (ADR-0100, ADR-0107): the clock, the X server's word, and the mice with their
//! copies. A mouse is grabbed only at rest, and only while this user may open it.

use super::Table;
use super::dev::{Copy, Device};
use super::frame::Raw;
use super::guard::Beat;
use super::host::{Desk, Dev, Look, stale};
use super::place::Scale;
use super::sys::may_point;
use crate::selection::near;
use crate::x11::{Link, X, areas, client, pointer, whole};
use kx_module_api::ports::{BASE_DPI, Point, Rect, Screen};
use kx_module_api::{Clock, Mono};
use rustix::fs::{Access, access};
use rustix::io::{self, Errno};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// An opened mouse and its copy; the desktop still hears the mouse itself until it is ours.
pub(super) struct Mouse {
    pub id: u64,
    pub dev: Device,
    copy: Copy,
    /// A tablet's axes onto the screens.
    scale: Option<Scale>,
    /// True once grabbed; false while something on it has been down since before.
    pub ours: bool,
}

impl Mouse {
    /// The mouse as the host names it.
    pub(super) const fn dev(&self) -> Dev {
        Dev {
            id: self.id,
            scale: self.scale,
        }
    }
}

/// The clock, the X server, the mice and the screens as last read.
pub(super) struct LinDesk {
    pub t: &'static Table,
    clock: Arc<dyn Clock>,
    x: Link,
    pub mice: Vec<Mouse>,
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
    /// No mouse yet.
    pub(super) fn new(t: &'static Table, clock: Arc<dyn Clock>) -> Self {
        Self {
            t,
            clock,
            x: Link::default(),
            mice: Vec::new(),
            next: 0,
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

    /// Gives every mouse back to the system before its copy goes, so no press falls between them.
    pub(super) fn release(&mut self) {
        let t = self.t;
        for m in self.mice.drain(..) {
            m.dev.free(t);
        }
    }

    /// Where the X server shows the pointer; the corner when it will not say.
    pub(super) fn pointer_at(&self) -> Point {
        let x = self.x.get().ok();
        x.and_then(|x| pointer(&x).ok())
            .map(|p| p.at)
            .unwrap_or_default()
    }

    /// Takes in each mouse in the device folder not held yet, up to the table's most, each with its copy made first.
    pub(super) fn scan(&mut self, beat: &Beat) -> Met {
        let t = self.t;
        let mut met = Met::default();
        let desktop = self.x.get().ok().and_then(|x| desktop(&x));
        let listed = Path::new(&t.devices.sys.folder);
        for path in paths(t) {
            if self.mice.len() >= t.devices.most {
                break;
            }
            let held = self.mice.iter().any(|m| m.dev.path == path);
            if held || !may_point(t, listed, &path) {
                continue;
            }
            match open(t, &path, desktop, self.next + 1) {
                Ok(Some(mouse)) => {
                    self.next = mouse.id;
                    beat.keep(mouse.id, mouse.dev.fd(), mouse.copy.fd());
                    self.mice.push(mouse);
                }
                Ok(None) => {}
                Err(e) => met.denied |= matches!(e, Errno::ACCESS | Errno::PERM),
            }
        }
        met
    }

    /// Which mice this user may no longer open, as once another user is in front: an open handle would go on reading.
    pub(super) fn barred(&self) -> Vec<usize> {
        let shut = |m: &Mouse| access(&m.dev.path, Access::READ_OK).is_err();
        let all = self.mice.iter().enumerate();
        all.filter(|(_, m)| shut(m)).map(|(i, _)| i).collect()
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
        let found = self.mice.iter().find(|m| m.id == dev);
        found.is_some_and(|m| m.copy.send(raws).is_ok())
    }
}

/// Opens the mouse at `path` as `id`, makes its copy and grabs it unless something on it is down; `None` for one that
/// does not point or is held elsewhere.
fn open(t: &Table, path: &Path, desktop: Option<Rect>, id: u64) -> io::Result<Option<Mouse>> {
    let Some(dev) = Device::open(t, path)? else {
        return Ok(None);
    };
    let copy = Copy::make(t, &dev)?;
    let Ok(ours) = dev.take(t) else {
        return Ok(None);
    };
    let scale = dev.caps.ranges(t).zip(desktop);
    Ok(Some(Mouse {
        id,
        dev,
        copy,
        scale: scale.map(|((x, y), d)| Scale::new(x, y, d)),
        ours,
    }))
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
