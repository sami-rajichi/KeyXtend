//! The Wayland keyboard session's handle (P15, ADR-0075): its `kx-wayland` thread asks the portal at start, keeps the
//! new restore token, then follows the EIS keyboard for the run; the injector and the shortcuts type through it in the
//! layout its one layout source names.
//! A refusal or a missing portal leaves typing off and is logged once; the last handle going ends the thread.

use super::known::Known;
use super::portal::{Granted, ask};
use super::wait::unless_closed;
use super::{EisKeyboard, EisRoute, Fault, TABLE, Table, eis, token};
use crate::Desktop;
use crate::layouts::LinuxLayouts;
use std::fmt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

/// The thread's name.
const THREAD: &str = "kx-wayland";

/// The Wayland keyboard session, shared by every port that types or reads the layout in front.
#[derive(Clone)]
pub struct WaylandInput {
    layouts: Arc<LinuxLayouts>,
    route: Arc<EisRoute>,
    /// Our end of a pair the thread watches: the last handle dropping it closes it, which ends the thread.
    _end: Option<Arc<UnixStream>>,
}

impl WaylandInput {
    /// Starts asking for the keyboard on its own thread for `desktop`, with the restore token kept in data folder
    /// `data`; nothing types until the portal and the compositor give a keyboard.
    #[must_use]
    pub fn start(desktop: Desktop, data: PathBuf) -> Self {
        let keyboard = Arc::new(EisKeyboard::default());
        let end = spawn(data, &keyboard).map(Arc::new);
        if end.is_none() {
            tracing::warn!(fault = ?Fault::Other, "typing on Wayland is off");
        }
        let layouts = Arc::new(LinuxLayouts::wayland(desktop, &keyboard));
        let front = Arc::clone(&layouts) as _;
        Self {
            layouts,
            route: Arc::new(Known { keyboard, front }),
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
}

/// Shows nothing of the session, as its state follows what is typed.
impl fmt::Debug for WaylandInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WaylandInput")
    }
}

/// Starts the thread over `keyboard`; our end of the pair it watches, or `None` when it could not start.
fn spawn(data: PathBuf, keyboard: &Arc<EisKeyboard>) -> Option<UnixStream> {
    let (end, stop) = UnixStream::pair().ok()?;
    let shared = Arc::clone(keyboard);
    let run = move || {
        let fault = TABLE
            .as_ref()
            .map_or(Fault::Other, |t| serve(&data, &shared, &stop, t));
        shared.clear();
        if fault == Fault::Closed {
            tracing::debug!("typing on Wayland ended with the app");
        } else {
            tracing::warn!(?fault, "typing on Wayland is off");
        }
    };
    thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(run)
        .ok()?;
    Some(end)
}

/// Asks the portal, keeps its new token, then follows the EIS keyboard until the link ends or `stop`'s other end
/// closes; says why typing stopped.
fn serve(data: &Path, keyboard: &EisKeyboard, stop: &UnixStream, t: &Table) -> Fault {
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
        Ok((context, events)) => eis::run(&context, events, keyboard, stop, &t.eis),
        Err(fault) => fault,
    }
}
