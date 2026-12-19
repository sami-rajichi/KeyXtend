//! The scroll target on Linux: the windows and the pointer read through X11, and the wheel turned through `XTest` on X11
//! or the portal's EIS pointer on Wayland.

use super::{TABLE, Table, xtest};
use crate::wayland::{EisPointer, Trip};
use crate::x11::{self, Link, X};
use kx_module_api::ports::{
    BASE_DPI, Dir, Point, Rect, Screen, ScrollConfig, ScrollError, ScrollRun, ScrollTarget,
};
use kx_platform_unix::scroll::{Desk, Entries, Entry, Found, Pointer, Run};
use std::sync::Arc;

/// How the wheel turns in this session.
#[derive(Clone)]
enum Wheel {
    /// `XTest`, on X11.
    XTest,
    /// The portal's EIS pointer, on Wayland.
    Eis(Arc<EisPointer>),
}

/// Scrolls the window the user pointed at.
pub struct LinuxScroll {
    link: Arc<Link>,
    entries: Arc<Entries>,
    wheel: Wheel,
}

impl LinuxScroll {
    /// The target on X11, with the entries the guard notes in `entries`.
    #[must_use]
    pub fn x11(entries: Arc<Entries>) -> Self {
        Self::on(entries, Wheel::XTest)
    }

    /// The target on Wayland, through the session's one pointer.
    #[must_use]
    pub fn wayland(entries: Arc<Entries>, input: &crate::wayland::WaylandInput) -> Self {
        Self::on(entries, Wheel::Eis(input.pointer()))
    }

    /// The target whose wheel is `wheel`, on a connection made at its first run.
    fn on(entries: Arc<Entries>, wheel: Wheel) -> Self {
        Self {
            link: Arc::default(),
            entries,
            wheel,
        }
    }
}

impl ScrollTarget for LinuxScroll {
    fn open(&self, config: ScrollConfig) -> Result<Box<dyn ScrollRun>, ScrollError> {
        let table = TABLE.as_ref().ok_or(ScrollError::Refused)?;
        self.link.get().map_err(|_| ScrollError::Refused)?;
        let desk = LinuxDesk {
            link: Arc::clone(&self.link),
            entries: Arc::clone(&self.entries),
            wheel: self.wheel.clone(),
            table,
        };
        Ok(Box::new(Run::new(desk, config, table.wheel)))
    }
}

/// The desk of one run.
struct LinuxDesk {
    link: Arc<Link>,
    entries: Arc<Entries>,
    wheel: Wheel,
    table: &'static Table,
}

impl LinuxDesk {
    /// The X server, connected again when the last connection broke.
    fn x(&self) -> Option<Arc<X>> {
        self.link.get().ok()
    }
}

/// The app window at `at` inside top-level window `top`.
fn found(x: &X, top: u32, at: Point) -> Found {
    let id = x11::client(x, top, at);
    Found {
        id,
        ours: x.ours(id),
    }
}

impl Desk for LinuxDesk {
    fn pointer(&self) -> Option<Pointer> {
        let x = self.x()?;
        let now = x11::pointer(&x).ok()?;
        Some(Pointer {
            at: now.at,
            pressed: now.pressed,
            on: now.on.map(|top| found(&x, top, now.at)),
        })
    }

    fn window(&self, at: Point) -> Option<Found> {
        let x = self.x()?;
        x11::at(&x, at).map(|top| found(&x, top, at))
    }

    fn paging(&self) -> Option<u32> {
        let x = self.x()?;
        self.entries.paging(|w| x.viewable(w))
    }

    fn entry(&self) -> Option<Entry> {
        self.entries.last()
    }

    fn screens(&self) -> Vec<Screen> {
        self.x().map(|x| x11::areas(&x)).unwrap_or_default()
    }

    fn bounds(&self, id: u32) -> Option<Rect> {
        x11::frame_box(&*self.x()?, id)
    }

    fn shows(&self, id: u32) -> bool {
        self.x().is_some_and(|x| x.viewable(id))
    }

    fn turn(&self, from: Point, to: Point, dir: Dir, notches: u32) -> bool {
        if from != to {
            self.entries.back(from);
        }
        match &self.wheel {
            Wheel::XTest => {
                let button = self.table.buttons.of(dir);
                let x = self.x();
                x.is_some_and(|x| xtest::turn(&x, from, to, button, notches).is_some())
            }
            Wheel::Eis(pointer) => {
                let scale = f64::from(self.dpi()) / f64::from(BASE_DPI);
                let away = [to.x - from.x, to.y - from.y].map(|d| f64::from(d) / scale);
                pointer.turn(Trip {
                    away,
                    dir,
                    notches,
                    nudge: self.window(to).is_some(),
                })
            }
        }
    }
}

impl LinuxDesk {
    /// The screens' DPI, by which Xwayland's pixels differ from the compositor's where X11 apps scale themselves.
    fn dpi(&self) -> u32 {
        let first = self.screens().first().map(|s| s.dpi);
        first.filter(|&d| d > 0).unwrap_or(BASE_DPI)
    }
}
