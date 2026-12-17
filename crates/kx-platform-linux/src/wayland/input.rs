//! The Wayland input session's handle (P15, ADR-0075): its `kx-wayland` thread asks the portal at start, keeps the new
//! restore token, then follows the EIS devices. The injector and the shortcuts type in the layout its one layout source
//! names, and the scroll target turns the wheel; a link that ended comes back at the next of them (ADR-0093).

use super::again::Again;
use super::known::Known;
use super::portal::{Granted, ask};
use super::wait::unless_closed;
use super::{EisDevices, EisPointer, EisRoute, Fault, TABLE, Table, eis, token};
use crate::Desktop;
use crate::layouts::LinuxLayouts;
use std::fmt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

/// The thread's name.
const THREAD: &str = "kx-wayland";

/// The Wayland input session, shared by every port that types, scrolls or reads the layout in front.
#[derive(Clone)]
pub struct WaylandInput {
    layouts: Arc<LinuxLayouts>,
    route: Arc<EisRoute>,
    pointer: Arc<EisPointer>,
    _end: Option<Arc<End>>,
}

/// What the handles share: the last one dropping it ends the thread, whether it follows its devices or rests.
struct End {
    /// Our end of a pair the thread watches while it follows them.
    _line: UnixStream,
    again: Arc<Again>,
}

impl Drop for End {
    fn drop(&mut self) {
        self.again.end();
    }
}

impl WaylandInput {
    /// Starts asking for the keyboard and the pointer on its own thread for `desktop`, with the restore token kept in
    /// data folder `data`; nothing types or scrolls until the portal and the compositor give them.
    #[must_use]
    pub fn start(desktop: Desktop, data: PathBuf) -> Self {
        let devices = EisDevices::new();
        let end = spawn(data, devices.clone()).map(Arc::new);
        if end.is_none() {
            tracing::warn!(fault = ?Fault::Other, "typing on Wayland is off");
        }
        let EisDevices {
            keyboard, pointer, ..
        } = devices;
        let layouts = Arc::new(LinuxLayouts::wayland(desktop, &keyboard));
        let front = Arc::clone(&layouts) as _;
        Self {
            layouts,
            route: Arc::new(Known { keyboard, front }),
            pointer,
            _end: end,
        }
    }

    /// The layout source, whose own switches the typing follows at once.
    #[must_use]
    pub fn layouts(&self) -> Arc<LinuxLayouts> {
        Arc::clone(&self.layouts)
    }

    /// The keyboard the ports type through, in the layout in front.
    pub(crate) fn route(&self) -> Arc<EisRoute> {
        Arc::clone(&self.route)
    }

    /// The pointer the scroll target turns the wheel with.
    pub(crate) fn pointer(&self) -> Arc<EisPointer> {
        Arc::clone(&self.pointer)
    }
}

/// Shows nothing of the session, as its state follows what is typed.
impl fmt::Debug for WaylandInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WaylandInput")
    }
}

/// Starts the thread over `devices`; what ends it, or `None` when it could not start.
fn spawn(data: PathBuf, devices: EisDevices) -> Option<End> {
    let (line, stop) = UnixStream::pair().ok()?;
    let again = Arc::clone(&devices.again);
    let run = move || follow(&data, &devices, &stop);
    thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(run)
        .ok()?;
    Some(End { _line: line, again })
}

/// Serves one link after another: once one ends, the thread rests until a key or a scroll wants the next. Why it ended
/// is a warning only when it changed, as a user who keeps refusing would fill the log.
fn follow(data: &Path, devices: &EisDevices, stop: &UnixStream) {
    let mut last = None;
    loop {
        let table = TABLE.as_ref();
        let fault = table.map_or(Fault::Other, |t| serve(data, devices, stop, t));
        devices.clear();
        if fault == Fault::Closed {
            break;
        }
        if last.replace(fault) == Some(fault) {
            tracing::debug!(?fault, "typing on Wayland waits for the next key again");
        } else {
            tracing::warn!(?fault, "typing on Wayland waits for the next key");
        }
        if !devices.again.rest() {
            break;
        }
    }
    tracing::debug!("typing on Wayland ended with the app");
}

/// Asks the portal, keeps its new token, then follows the EIS devices until the link ends or `stop`'s other end
/// closes; says why typing stopped.
fn serve(data: &Path, devices: &EisDevices, stop: &UnixStream, t: &Table) -> Fault {
    let kept = token::load(data, &t.token);
    let granted = match zbus::block_on(unless_closed(stop, ask(&t.portal, kept.as_ref()))) {
        Some(Ok(granted)) => granted,
        Some(Err(fault)) => return fault,
        None => return Fault::Closed,
    };
    // The bus and the session stay until this returns, as the portal ends a session whose bus goes.
    let Granted {
        bus: _bus,
        session: _session,
        socket,
        token: fresh,
    } = granted;
    let next = fresh.as_ref().map(|w| w.expose().as_str());
    if let Err(e) = token::keep(data, next, &t.token) {
        tracing::warn!(kind = ?e.kind(), "the portal's restore token was not kept, so it asks again next start");
    }
    match eis::open(socket, &t.eis) {
        Ok((context, events)) => eis::run(&context, events, devices, stop, &t.eis),
        Err(fault) => fault,
    }
}
