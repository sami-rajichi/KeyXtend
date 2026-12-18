//! What the watch, the reads and the writer share on X11: the table's atoms, hidden windows, the selection's owner, and
//! a thread on one connection that ends when its handle drops.

use super::{TABLE, Table};
use crate::x11::X;
use kx_module_api::ports::{ClipError, ClipRun};
use kx_platform::clip::Formats;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, Window,
    WindowClass,
};
use x11rb::{COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT, NONE};

/// The format of a client message of 32-bit values.
const LONGS: u8 = 32;

/// The table's names as atoms.
#[derive(Clone)]
pub(super) struct Ids {
    pub selection: Atom,
    pub targets: Atom,
    pub incr: Atom,
    pub multiple: Atom,
    pub pairs: Atom,
    pub protocol: Vec<Atom>,
    pub hint: Atom,
    pub own: Atom,
    pub lent: Atom,
    pub formats: Formats,
}

impl Ids {
    /// The atoms of `t`'s names on `x`; `None` when the server will not say.
    fn of(x: &X, t: &Table) -> Option<Self> {
        let atom = |name: &str| atom(x, name);
        Some(Self {
            selection: atom(&t.x11.selection)?,
            targets: atom(&t.x11.targets)?,
            incr: atom(&t.x11.incr)?,
            multiple: atom(&t.x11.multiple)?,
            pairs: atom(&t.x11.pairs)?,
            protocol: t
                .x11
                .protocol
                .iter()
                .map(|n| atom(n))
                .collect::<Option<_>>()?,
            hint: atom(&t.marks.hint)?,
            own: atom(&t.marks.own)?,
            lent: atom(&t.marks.lent)?,
            formats: t.targets.formats(atom)?,
        })
    }
}

/// The atom of `name` on `x`.
pub(super) fn atom(x: &X, name: &str) -> Option<Atom> {
    let asked = x.conn.intern_atom(false, name.as_bytes());
    x.reply(asked).ok().map(|r| r.atom)
}

/// A connection of its own with the table's atoms.
pub(super) fn open() -> Result<(X, Ids, &'static Table), ClipError> {
    let t = TABLE.as_ref().ok_or(ClipError::Refused)?;
    let x = X::open().map_err(|_| ClipError::Refused)?;
    let ids = Ids::of(&x, t).ok_or(ClipError::Refused)?;
    Ok((x, ids, t))
}

/// A hidden window of ours on `x` that hears `events`.
pub(super) fn window(x: &X, events: EventMask) -> Result<Window, ClipError> {
    let win = x.conn.generate_id().map_err(|_| ClipError::Refused)?;
    let aux = CreateWindowAux::new().event_mask(events);
    let (depth, class, visual) = (
        COPY_DEPTH_FROM_PARENT,
        WindowClass::INPUT_ONLY,
        COPY_FROM_PARENT,
    );
    let made = x
        .conn
        .create_window(depth, win, x.root, 0, 0, 1, 1, 0, class, visual, &aux);
    x.done(made).map_err(|_| ClipError::Refused)?;
    Ok(win)
}

/// Whether the clipboard has an owner, asking the X server alone; `None` when it does not answer.
pub(super) fn owned() -> Option<bool> {
    let found = open().and_then(|(x, ids, _)| owner(&x, &ids));
    found.ok().map(|o| o != NONE)
}

/// The selection's owner now; `NONE` when it holds nothing.
pub(super) fn owner(x: &X, ids: &Ids) -> Result<Window, ClipError> {
    let now = x.reply(x.conn.get_selection_owner(ids.selection));
    now.map(|r| r.owner).map_err(|_| ClipError::Refused)
}

/// Says to a thread that it should end, once the next event wakes it.
pub(super) type Stop = Arc<AtomicBool>;

/// A thread that reads the events of `x`; dropping it wakes the thread and waits the table's time at most.
pub(super) struct Loop {
    x: Arc<X>,
    win: Window,
    stop: Stop,
    ended: Receiver<()>,
    t: &'static Table,
}

impl Loop {
    /// Runs `body` on a thread named `name`; it reads `x`'s events, where `win` is its own window, until `stop` is set.
    ///
    /// # Errors
    /// `Refused` when the thread does not start.
    pub(super) fn start(
        name: &str,
        (x, win, t): (Arc<X>, Window, &'static Table),
        body: impl FnOnce(&Stop) + Send + 'static,
    ) -> Result<Self, ClipError> {
        let (done, ended) = mpsc::channel();
        let stop = Stop::default();
        let seen = Arc::clone(&stop);
        let run = move || {
            body(&seen);
            let _ = done.send(());
        };
        let spawned = thread::Builder::new().name(name.to_owned()).spawn(run);
        spawned.map_err(|_| ClipError::Refused)?;
        Ok(Self {
            x,
            win,
            stop,
            ended,
            t,
        })
    }
}

impl ClipRun for Loop {}

impl Drop for Loop {
    /// One that an app's slow answer holds ends alone after the wait.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let wake = ClientMessageEvent::new(LONGS, self.win, AtomEnum::NOTICE, [0; 5]);
        let sent = self
            .x
            .conn
            .send_event(false, self.win, EventMask::NO_EVENT, wake);
        if self.x.done(sent).is_ok() && self.ended.recv_timeout(self.t.limits.reply()).is_err() {
            tracing::warn!("a clipboard thread did not stop in time");
        }
    }
}
