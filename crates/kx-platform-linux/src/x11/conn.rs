//! One X11 connection with the atoms the guard and the screens use; every read and request answers in the port's
//! `UiError`, an X error by its code. A connection that broke says so, and `Link` then makes a new one.

use super::table::{Atoms, Names, TABLE, Table};
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::UiError;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use x11rb::connection::Connection;
use x11rb::cookie::{Cookie, VoidCookie};
use x11rb::errors::{ConnectionError, ReplyError};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, MapState, PropMode, Window,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// The format of a property or a client message of 32-bit values.
const LONGS: u8 = 32;

/// One connection to the X server in `DISPLAY`, its first screen's root and the atoms.
pub(crate) struct X {
    pub conn: RustConnection,
    pub root: Window,
    pub atoms: Atoms,
    pub table: &'static Table,
    /// This process, as `_NET_WM_PID` names it on our windows.
    me: u32,
    /// This machine, as Qt names it in `WM_CLIENT_MACHINE` (`QSysInfo::machineHostName`, the kernel's node name).
    host: Vec<u8>,
    /// True once a request found the connection broken.
    broken: AtomicBool,
    /// The pixel kept under every window (`floor`), once made; `None` when refused.
    pub floor: OnceLock<Option<Window>>,
}

impl X {
    /// Connects to the display `DISPLAY` names and interns the table's atoms.
    ///
    /// # Errors
    /// `Refused` when there is no X server to reach or it refuses.
    pub(crate) fn open() -> Result<Self, UiError> {
        let table = TABLE.as_ref().ok_or(UiError::Refused(NOT_BUILT))?;
        let lost = UiError::Refused(table.codes.lost);
        let (conn, screen) = RustConnection::connect(None).map_err(|_| lost)?;
        let root = conn.setup().roots.get(screen).ok_or(lost)?.root;
        let atoms = intern(&conn, &table.atoms).map_err(|e| refusal(table, e))?;
        let host = rustix::system::uname().nodename().to_bytes().to_vec();
        Ok(Self {
            conn,
            root,
            atoms,
            table,
            me: std::process::id(),
            host,
            broken: AtomicBool::new(false),
            floor: OnceLock::new(),
        })
    }

    /// `e` as the port's refusal; a broken connection is marked so `Link` replaces it.
    pub(crate) fn refused(&self, e: impl Into<ReplyError>) -> UiError {
        let e = e.into();
        if breaks(&e) {
            self.broken.store(true, Ordering::Relaxed);
        }
        refusal(self.table, e)
    }

    /// True once a request found the connection broken.
    pub(crate) fn broken(&self) -> bool {
        self.broken.load(Ordering::Relaxed)
    }

    /// The reply `cookie` brings.
    pub(crate) fn reply<R: x11rb::x11_utils::TryParse>(
        &self,
        cookie: Result<Cookie<'_, RustConnection, R>, ConnectionError>,
    ) -> Result<R, UiError> {
        cookie
            .map_err(|e| self.refused(e))?
            .reply()
            .map_err(|e| self.refused(e))
    }

    /// Waits until the server took `cookie`'s request.
    pub(crate) fn done(
        &self,
        cookie: Result<VoidCookie<'_, RustConnection>, ConnectionError>,
    ) -> Result<(), UiError> {
        cookie
            .map_err(|e| self.refused(e))?
            .check()
            .map_err(|e| self.refused(e))
    }

    /// The 32-bit values of `prop` on `win`, of any type; empty when it is not set or holds another format.
    pub(crate) fn longs(&self, win: Window, prop: impl Into<Atom>) -> Result<Vec<u32>, UiError> {
        let ask = self.conn.get_property(
            false,
            win,
            prop,
            AtomEnum::ANY,
            0,
            self.table.limits.read_longs,
        );
        let reply = self.reply(ask)?;
        Ok(reply.value32().map(Iterator::collect).unwrap_or_default())
    }

    /// The bytes of `prop` on `win`, of any type; empty when it is not set or holds another format.
    pub(crate) fn bytes(&self, win: Window, prop: impl Into<Atom>) -> Result<Vec<u8>, UiError> {
        let ask = self.conn.get_property(
            false,
            win,
            prop,
            AtomEnum::ANY,
            0,
            self.table.limits.read_longs,
        );
        let reply = self.reply(ask)?;
        Ok(reply.value8().map(Iterator::collect).unwrap_or_default())
    }

    /// Writes `values` as `prop` of type `kind` on `win`.
    pub(crate) fn put(
        &self,
        win: Window,
        prop: impl Into<Atom>,
        kind: impl Into<Atom>,
        values: &[u32],
    ) -> Result<(), UiError> {
        let write = self
            .conn
            .change_property32(PropMode::REPLACE, win, prop, kind, values);
        self.done(write)
    }

    /// Sends the window manager a client message about `win`, as EWMH asks: to the root, for its redirect.
    pub(crate) fn ask(&self, win: Window, kind: Atom, data: [u32; 5]) -> Result<(), UiError> {
        let event = ClientMessageEvent::new(LONGS, win, kind, data);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        self.done(self.conn.send_event(false, self.root, mask, event))
    }

    /// True while a window manager runs: the root names its check window.
    pub(crate) fn managed(&self) -> bool {
        self.longs(self.root, self.atoms.check)
            .is_ok_and(|w| w.first().is_some_and(|&w| w != 0))
    }

    /// True when the window manager lists `hint` in `_NET_SUPPORTED`.
    pub(crate) fn supports(&self, hint: Atom) -> bool {
        self.longs(self.root, self.atoms.supported)
            .is_ok_and(|s| s.contains(&hint))
    }

    /// The top-level windows, bottom to top: the window manager's list, else the root's children.
    ///
    /// # Errors
    /// `Refused` when the server will not say.
    pub(crate) fn stack(&self) -> Result<Vec<Window>, UiError> {
        let listed = self.longs(self.root, self.atoms.stacking)?;
        if !listed.is_empty() {
            return Ok(listed);
        }
        Ok(self.reply(self.conn.query_tree(self.root))?.children)
    }

    /// The shown top-level windows that no window manager manages, bottom to top, asked about all at once; one gone
    /// meanwhile is left out.
    ///
    /// # Errors
    /// `Refused` when the server will not list the windows.
    pub(crate) fn free(&self) -> Result<Vec<Window>, UiError> {
        let all = self.reply(self.conn.query_tree(self.root))?.children;
        let ask = |&w: &Window| Some((w, self.conn.get_window_attributes(w).ok()?));
        let asked: Vec<_> = all.iter().filter_map(ask).collect();
        let free = asked.into_iter().filter_map(|(w, c)| {
            let a = self.reply(Ok(c)).ok()?;
            (a.override_redirect && a.map_state == MapState::VIEWABLE).then_some(w)
        });
        Ok(free.collect())
    }

    /// True when no window manager manages `win`, as X11 marks it (override-redirect).
    ///
    /// # Errors
    /// `Refused` when the window is gone or the server will not say.
    pub(crate) fn unmanaged(&self, win: Window) -> Result<bool, UiError> {
        Ok(self
            .reply(self.conn.get_window_attributes(win))?
            .override_redirect)
    }

    /// True when `win` is one of this process's windows: its `_NET_WM_PID` is ours on this machine, as EWMH asks.
    pub(crate) fn ours(&self, win: Window) -> bool {
        let pid = self.longs(win, self.atoms.pid);
        let ours = pid.is_ok_and(|p| p.first() == Some(&self.me));
        ours && self
            .bytes(win, AtomEnum::WM_CLIENT_MACHINE)
            .is_ok_and(|m| m == self.host)
    }

    /// True while `win` shows: it and every window it lies in are mapped.
    pub(crate) fn viewable(&self, win: Window) -> bool {
        self.reply(self.conn.get_window_attributes(win))
            .is_ok_and(|a| a.map_state == MapState::VIEWABLE)
    }

    /// The title of `win`: its UTF-8 one, else its plain one; empty when it has none or is gone.
    pub(crate) fn title(&self, win: Window) -> String {
        let utf8 = self.bytes(win, self.atoms.name).unwrap_or_default();
        let text = if utf8.is_empty() {
            self.bytes(win, AtomEnum::WM_NAME).unwrap_or_default()
        } else {
            utf8
        };
        String::from_utf8_lossy(&text).into_owned()
    }

    /// The window `win` is transient for, if any.
    pub(crate) fn owner(&self, win: Window) -> Option<Window> {
        let owner = self.longs(win, AtomEnum::WM_TRANSIENT_FOR).ok()?;
        owner.first().copied().filter(|&o| o != 0)
    }
}

/// True when `e` leaves the connection unusable: an I/O error, as `RustConnection` reports a lost server; a missing
/// extension or a refused request leaves it working.
fn breaks(e: &ReplyError) -> bool {
    matches!(e, ReplyError::ConnectionError(ConnectionError::IoError(_)))
}

/// `e` as the port's refusal under `table`: an X error by its code, a lost connection by the table's.
fn refusal(table: &Table, e: impl Into<ReplyError>) -> UiError {
    match e.into() {
        ReplyError::X11Error(x) => UiError::Refused(i32::from(x.error_code)),
        ReplyError::ConnectionError(_) => UiError::Refused(table.codes.lost),
    }
}

/// Interns every atom `names` lists on `conn`, all asked before the first answer is read.
fn intern(conn: &RustConnection, names: &Names) -> Result<Atoms, ReplyError> {
    let ask = |name: &str| conn.intern_atom(false, name.as_bytes());
    let cookies: Vec<_> = names.all().into_iter().map(ask).collect();
    let mut got = Vec::with_capacity(cookies.len());
    for cookie in cookies {
        got.push(cookie?.reply()?.atom);
    }
    Atoms::of(names, &got).ok_or(ReplyError::ConnectionError(ConnectionError::UnknownError))
}

/// A connection made at its first use and kept; a refused connect is tried again at the next use, and a broken
/// connection is replaced.
#[derive(Default)]
pub(crate) struct Link(Mutex<Option<Arc<X>>>);

impl Link {
    /// The kept connection, made now when there is none or it broke.
    ///
    /// # Errors
    /// `Refused` when there is no X server to reach.
    pub(crate) fn get(&self) -> Result<Arc<X>, UiError> {
        let mut kept = lock(&self.0);
        if let Some(x) = kept.as_ref().filter(|x| !x.broken()) {
            return Ok(Arc::clone(x));
        }
        *kept = None;
        let x = Arc::new(X::open()?);
        *kept = Some(Arc::clone(&x));
        Ok(x)
    }
}

/// `m` locked; a lock a panic left behind still holds plain data, so it is taken as it is.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
