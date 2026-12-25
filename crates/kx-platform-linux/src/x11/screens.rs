//! The X11 screens: each `RandR` monitor, cut to the window manager's work area (Mutter's per-monitor one where it
//! publishes it), at the desktop's DPI (`Xft.dpi`), and the pointer, all in the X server's pixels (ADR-0074).

use super::area::{self, desktop_area, xft_dpi};
use super::conn::{Link, X};
use super::scale::lists;
use super::settle::settle;
use kx_module_api::ports::{BASE_DPI, Point, Rect, Screen};
use kx_platform::ui::{Screens, UiError};
use x11rb::NONE;
use x11rb::connection::Connection;
use x11rb::protocol::randr::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{Atom, ConnectionExt as _};

/// The X11 screens, over a connection made at their first call.
#[derive(Default)]
pub struct X11Screens {
    link: Link,
}

impl X11Screens {
    /// Screens that connect at their first call.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Screens for X11Screens {
    fn work_areas(&self) -> Vec<Screen> {
        self.link.get().map_or_default(|x| areas(&x))
    }

    fn cursor(&self) -> Result<Point, UiError> {
        let x = self.link.get()?;
        let at = x.reply(x.conn.query_pointer(x.root))?;
        Ok(Point {
            x: at.root_x.into(),
            y: at.root_y.into(),
        })
    }
}

/// Every screen's whole box, work area or not, and its DPI.
pub(crate) fn whole(x: &X) -> Vec<(Rect, u32)> {
    let dpi = dpi(x).unwrap_or(BASE_DPI);
    monitors(x)
        .into_iter()
        .map(|(rect, _)| (rect, dpi))
        .collect()
}

/// The desktop's DPI, when it sets one.
pub(super) fn dpi(x: &X) -> Option<u32> {
    let text = x.bytes(x.root, x.atoms.resources).unwrap_or_default();
    xft_dpi(&String::from_utf8_lossy(&text), &x.table.resources.dpi)
}

/// True when a settings manager gives the DPI, so Qt follows a new one while it runs.
pub(super) fn followed(x: &X) -> bool {
    let t = &x.table.settings;
    let (Some(owner), Some(list)) = (known(x, &t.owner), known(x, &t.list)) else {
        return false;
    };
    let manager = x.reply(x.conn.get_selection_owner(owner));
    let manager = manager.map_or(NONE, |m| m.owner);
    manager != NONE && x.bytes(manager, list).is_ok_and(|l| lists(&l, &t.dpi))
}

/// The atom `name` has, when any program asked for it before.
fn known(x: &X, name: &str) -> Option<Atom> {
    let atom = x
        .reply(x.conn.intern_atom(true, name.as_bytes()))
        .ok()?
        .atom;
    (atom != NONE).then_some(atom)
}

/// Every screen on `x`'s display.
pub(crate) fn areas(x: &X) -> Vec<Screen> {
    let desktop = x
        .longs(x.root, x.atoms.desktop)
        .ok()
        .and_then(|d| d.first().copied());
    let work = x.longs(x.root, x.atoms.workarea).ok();
    let size = x.longs(x.root, x.atoms.geometry).unwrap_or_default();
    let monitors = monitors(x);
    let work = work
        .and_then(|v| desktop_area(&v, desktop))
        .map(|area| settle(area, &size, &monitors));
    let listed = desktop.map_or_default(|d| per_monitor(x, d));
    area::screens(&monitors, &listed, work, dpi(x))
}

/// Mutter's per-monitor work areas of desktop `desktop` (`_GTK_WORKAREAS_D<n>`), read as GTK reads them: only while the
/// window manager says it publishes them, and only when the desktop's atom exists. Empty otherwise.
fn per_monitor(x: &X, desktop: u32) -> Vec<u32> {
    if !x.supports(x.atoms.gtk_workareas) {
        return Vec::new();
    }
    let name = format!("{}{desktop}", x.table.gtk.workareas);
    known(x, &name).map_or_default(|atom| x.longs(x.root, atom).unwrap_or_default())
}

/// Each active `RandR` monitor's box and primary flag; the root's whole box as the one monitor when `RandR` lists none.
fn monitors(x: &X) -> Vec<(Rect, bool)> {
    let (major, minor) = randr::X11_XML_VERSION;
    // The version talk only tells the server what this client speaks; a refusal shows in the next request.
    let _ = x.reply(x.conn.randr_query_version(major, minor));
    let listed = x.reply(x.conn.randr_get_monitors(x.root, true));
    let boxes: Vec<(Rect, bool)> = listed
        .map_or_default(|r| r.monitors)
        .iter()
        .map(|m| (rect(m.x, m.y, m.width, m.height), m.primary))
        .collect();
    if !boxes.is_empty() {
        return boxes;
    }
    let root = x.conn.setup().roots.iter().find(|s| s.root == x.root);
    root.map_or_default(|s| vec![(rect(0, 0, s.width_in_pixels, s.height_in_pixels), true)])
}

/// An X box as a rect.
fn rect(x: i16, y: i16, w: u16, h: u16) -> Rect {
    Rect {
        x: x.into(),
        y: y.into(),
        w: w.into(),
        h: h.into(),
    }
}
