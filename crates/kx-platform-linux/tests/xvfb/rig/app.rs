//! A pretend app that copies: it owns the clipboard on its own connection and answers for it until it is dropped.

use super::NEEDS_X;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, PropMode,
    SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, SelectionRequestEvent, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{COPY_FROM_PARENT, CURRENT_TIME, NONE};

/// How long the watch may take to read a copy.
const READ: Duration = Duration::from_secs(10);

/// The app; dropping it closes its connection, as a closed app's.
pub struct App {
    conn: Arc<RustConnection>,
    win: Window,
    stop: Arc<AtomicBool>,
    read: Receiver<()>,
    thread: Option<JoinHandle<()>>,
}

impl App {
    /// Waits until what it copied was read once.
    pub fn was_read(&self) {
        self.read.recv_timeout(READ).expect("a read of the copy");
    }

    /// An app that copied `targets`, each with its bytes.
    pub fn copies(targets: &[(&str, &[u8])]) -> Self {
        Self::start(targets, true)
    }

    /// One that owns the clipboard but never answers.
    pub fn silent() -> Self {
        Self::start(&[], false)
    }

    fn start(targets: &[(&str, &[u8])], answers: bool) -> Self {
        let (conn, screen) = RustConnection::connect(None).expect(NEEDS_X);
        let win = hidden(&conn, conn.setup().roots[screen].root);
        let atom = |name: &str| {
            let ask = conn.intern_atom(false, name.as_bytes()).unwrap();
            ask.reply().unwrap().atom
        };
        let held: Vec<(Atom, Vec<u8>)> =
            targets.iter().map(|(n, b)| (atom(n), b.to_vec())).collect();
        let (list, clipboard) = (atom("TARGETS"), atom("CLIPBOARD"));
        let taken = conn.set_selection_owner(win, clipboard, CURRENT_TIME);
        taken.unwrap().check().unwrap();
        let (conn, stop) = (Arc::new(conn), Arc::new(AtomicBool::new(false)));
        let (c, s) = (Arc::clone(&conn), Arc::clone(&stop));
        let (gave, read) = mpsc::channel();
        let thread = thread::spawn(move || {
            while let Ok(event) = c.wait_for_event() {
                if s.load(Ordering::Relaxed) {
                    return;
                }
                if let Event::SelectionRequest(r) = event
                    && answers
                {
                    answer(&c, &r, list, &held);
                    if r.target != list {
                        let _ = gave.send(());
                    }
                }
            }
        });
        Self {
            conn,
            win,
            stop,
            read,
            thread: Some(thread),
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let wake = ClientMessageEvent::new(32, self.win, AtomEnum::NOTICE, [0; 5]);
        let sent = self
            .conn
            .send_event(false, self.win, EventMask::NO_EVENT, wake);
        sent.unwrap().check().unwrap();
        self.thread.take().unwrap().join().unwrap();
    }
}

/// A window under `root` that never shows, to own the clipboard with.
fn hidden(conn: &RustConnection, root: Window) -> Window {
    let win = conn.generate_id().unwrap();
    let aux = CreateWindowAux::new();
    let class = WindowClass::INPUT_ONLY;
    let made = conn.create_window(0, win, root, 0, 0, 1, 1, 0, class, COPY_FROM_PARENT, &aux);
    made.unwrap().check().unwrap();
    win
}

/// Answers `r` from `held`, whose targets `list` names.
fn answer(c: &RustConnection, r: &SelectionRequestEvent, list: Atom, held: &[(Atom, Vec<u8>)]) {
    let found = held.iter().find(|(a, _)| *a == r.target);
    let (to, place) = (r.requestor, r.property);
    if r.target == list {
        let all: Vec<Atom> = held.iter().map(|(a, _)| *a).collect();
        c.change_property32(PropMode::REPLACE, to, place, AtomEnum::ATOM, &all)
            .unwrap();
    } else if let Some((kind, bytes)) = found {
        c.change_property8(PropMode::REPLACE, to, place, *kind, bytes)
            .unwrap();
    }
    let given = r.target == list || found.is_some();
    let told = SelectionNotifyEvent {
        response_type: SELECTION_NOTIFY_EVENT,
        sequence: 0,
        time: r.time,
        requestor: to,
        selection: r.selection,
        target: r.target,
        property: if given { place } else { NONE },
    };
    c.send_event(false, to, EventMask::NO_EVENT, told).unwrap();
    c.flush().unwrap();
}
