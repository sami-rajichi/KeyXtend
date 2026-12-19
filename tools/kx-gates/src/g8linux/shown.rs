//! When a process's keyboard shows: Qt draws through X11 in every Linux session, through `XWayland` on Wayland, so it
//! is the first map under the root of a window whose `_NET_WM_PID` names the process and that takes clicks, as the
//! keyboard's shadow and the tray icon's painter take none.

use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::shape::{ConnectionExt as _, SK};
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, Window,
};
use x11rb::rust_connection::RustConnection;

/// The property that names a window's process, as EWMH asks.
const PID_ATOM: &[u8] = b"_NET_WM_PID";

/// A watch on the root's maps, opened before the process starts so its first map is never missed.
pub struct Watch {
    conn: RustConnection,
    pid_atom: u32,
}

impl Watch {
    /// Watches the maps on the display that `DISPLAY` names.
    pub fn open() -> Result<Self, String> {
        let fail = |e: &dyn std::fmt::Display| format!("the X display could not be watched: {e}");
        let (conn, screen) = RustConnection::connect(None).map_err(|e| fail(&e))?;
        let root = conn
            .setup()
            .roots
            .get(screen)
            .ok_or_else(|| fail(&"no screen"))?
            .root;
        let pid_atom = conn.intern_atom(false, PID_ATOM).map_err(|e| fail(&e))?;
        let pid_atom = pid_atom.reply().map_err(|e| fail(&e))?.atom;
        let aux = ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY);
        let asked = conn
            .change_window_attributes(root, &aux)
            .map_err(|e| fail(&e))?;
        asked.check().map_err(|e| fail(&e))?;
        Ok(Self { conn, pid_atom })
    }

    /// When a window of `pid` that takes clicks first showed, looked at every `look`; none within `wait`, or once
    /// `gone` says the process ended.
    pub fn first(
        &self,
        pid: u32,
        wait: Duration,
        look: Duration,
        mut gone: impl FnMut() -> bool,
    ) -> Option<Instant> {
        let until = Instant::now() + wait;
        while Instant::now() < until && !gone() {
            match self.conn.poll_for_event().ok()? {
                Some(Event::MapNotify(e))
                    if self.pid_of(e.window) == Some(pid) && self.clicked(e.window) =>
                {
                    return Some(Instant::now());
                }
                Some(_) => {}
                None => std::thread::sleep(look),
            }
        }
        None
    }

    /// True unless window `w`'s input shape is empty, as a click-through window's is; a shape not read counts as taking
    /// clicks.
    fn clicked(&self, w: Window) -> bool {
        let asked = self.conn.shape_get_rectangles(w, SK::INPUT);
        let reply = asked.ok().and_then(|c| c.reply().ok());
        reply.is_none_or(|r| !r.rectangles.is_empty())
    }

    /// The process that window `w` names; none when it names none or has gone.
    fn pid_of(&self, w: Window) -> Option<u32> {
        let asked = self
            .conn
            .get_property(false, w, self.pid_atom, AtomEnum::CARDINAL, 0, 1);
        asked.ok()?.reply().ok()?.value32()?.next()
    }
}
