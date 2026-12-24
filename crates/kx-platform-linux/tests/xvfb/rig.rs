//! The tests' own X11 client: windows like Qt's, properties, the stack, and waiting for an event with a deadline.

mod app;

pub use app::App;

use kx_platform::SteadyClock;
use kx_platform_linux::Server;
use kx_platform_linux::x11::X11Guard;
use kx_platform_unix::scroll::Entries;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;
use x11rb::COPY_FROM_PARENT;
use x11rb::connection::Connection;
use x11rb::cookie::VoidCookie;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConnectionExt as _,
    CreateWindowAux, EventMask, PropMode, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// Why a test cannot run without a display.
const NEEDS_X: &str = "needs an X server: run under xvfb-run -a with --ignored";
/// How long a test waits for the guard's watch to answer before it fails.
const DEADLINE: Duration = Duration::from_secs(10);
/// Where the kernel gives this machine's name.
const HOSTNAME: &str = "/proc/sys/kernel/hostname";
/// The longest property the tests read, in 32-bit values.
const LONGS: u32 = 1024;
/// The tests take turns on the one root window.
static TURN: Mutex<()> = Mutex::new(());
/// One connection held for the whole run: Xvfb resets when its last client leaves and drops a client that comes then.
static KEEP: OnceLock<RustConnection> = OnceLock::new();

/// The test's own connection to the display in `DISPLAY`.
pub struct Display {
    pub conn: RustConnection,
    pub root: Window,
}

impl Display {
    /// Connects, after the test before has let go of the root window.
    pub fn open() -> (Self, MutexGuard<'static, ()>) {
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        KEEP.get_or_init(|| RustConnection::connect(None).expect(NEEDS_X).0);
        let (conn, screen) = RustConnection::connect(None).expect(NEEDS_X);
        let root = conn.setup().roots[screen].root;
        (Self { conn, root }, turn)
    }

    pub fn atom(&self, name: &str) -> Atom {
        let ask = self.conn.intern_atom(false, name.as_bytes());
        ask.unwrap().reply().unwrap().atom
    }

    pub fn longs(&self, win: Window, prop: impl Into<Atom>) -> Vec<u32> {
        let ask = self
            .conn
            .get_property(false, win, prop, AtomEnum::ANY, 0, LONGS);
        let reply = ask.unwrap().reply().unwrap();
        reply.value32().map_or_default(Iterator::collect)
    }

    pub fn bytes(&self, win: Window, prop: impl Into<Atom>) -> Vec<u8> {
        let ask = self
            .conn
            .get_property(false, win, prop, AtomEnum::ANY, 0, LONGS);
        ask.unwrap().reply().unwrap().value
    }

    pub fn put(&self, win: Window, prop: impl Into<Atom>, kind: impl Into<Atom>, values: &[u32]) {
        let c = self
            .conn
            .change_property32(PropMode::REPLACE, win, prop, kind, values);
        c.unwrap().check().unwrap();
    }

    pub fn put_text(&self, win: Window, prop: Atom, kind: impl Into<Atom>, text: &[u8]) {
        let c = self
            .conn
            .change_property8(PropMode::REPLACE, win, prop, kind, text);
        c.unwrap().check().unwrap();
    }

    pub fn drop_prop(&self, prop: Atom) {
        let c = self.conn.delete_property(self.root, prop);
        c.unwrap().check().unwrap();
    }

    /// Selects `mask` on the root window for this connection.
    pub fn hear(&self, mask: EventMask) {
        let aux = ChangeWindowAttributesAux::new().event_mask(mask);
        let c = self.conn.change_window_attributes(self.root, &aux);
        c.unwrap().check().unwrap();
    }

    /// A shown top-level window titled `title`, made by process `pid` on this machine, that asks for the focus as Qt's
    /// do.
    pub fn window(&self, title: &str, pid: u32) -> Window {
        self.window_on(title, pid, &host())
    }

    /// As `window`, made on the machine named `machine`.
    pub fn window_on(&self, title: &str, pid: u32, machine: &[u8]) -> Window {
        self.made(title, pid, machine, &CreateWindowAux::new())
    }

    /// As `window`, left alone by any window manager, as Qt makes our windows that float over apps (ADR-0080).
    pub fn free_window(&self, title: &str, pid: u32) -> Window {
        let free = CreateWindowAux::new().override_redirect(1);
        self.made(title, pid, &host(), &free)
    }

    /// As `window`, made but not shown, as Qt makes one before its first show.
    pub fn unshown(&self, title: &str, pid: u32) -> Window {
        let win = self.window(title, pid);
        self.conn.unmap_window(win).unwrap().check().unwrap();
        win
    }

    /// A shown window that takes clicks and draws nothing, as GNOME keeps one under every app.
    pub fn unseen_window(&self) -> Window {
        let win = self.conn.generate_id().unwrap();
        let (class, aux) = (WindowClass::INPUT_ONLY, CreateWindowAux::new());
        let made = self
            .conn
            .create_window(0, win, self.root, 0, 0, 100, 50, 0, class, 0, &aux);
        made.unwrap().check().unwrap();
        self.conn.map_window(win).unwrap().check().unwrap();
        win
    }

    /// A shown window made with `aux`.
    fn made(&self, title: &str, pid: u32, machine: &[u8], aux: &CreateWindowAux) -> Window {
        let win = self.conn.generate_id().unwrap();
        let class = WindowClass::INPUT_OUTPUT;
        let made = self.conn.create_window(
            0,
            win,
            self.root,
            0,
            0,
            100,
            50,
            0,
            class,
            COPY_FROM_PARENT,
            aux,
        );
        made.unwrap().check().unwrap();
        let utf8 = self.atom("UTF8_STRING");
        self.put_text(win, self.atom("_NET_WM_NAME"), utf8, title.as_bytes());
        self.put(win, self.atom("_NET_WM_PID"), AtomEnum::CARDINAL, &[pid]);
        self.put_text(
            win,
            AtomEnum::WM_CLIENT_MACHINE.into(),
            AtomEnum::STRING,
            machine,
        );
        let protocols = [self.atom("WM_DELETE_WINDOW"), self.atom("WM_TAKE_FOCUS")];
        self.put(win, self.atom("WM_PROTOCOLS"), AtomEnum::ATOM, &protocols);
        let hints = [1, 1, 0, 0, 0, 0, 0, 0, 0];
        self.put(win, AtomEnum::WM_HINTS, AtomEnum::WM_HINTS, &hints);
        self.conn.map_window(win).unwrap().check().unwrap();
        win
    }

    pub fn gone(&self, wins: &[Window]) {
        for &w in wins {
            self.conn.destroy_window(w).unwrap().check().unwrap();
        }
    }

    /// The root's children, bottom to top.
    pub fn stack(&self) -> Vec<Window> {
        let ask = self.conn.query_tree(self.root);
        ask.unwrap().reply().unwrap().children
    }

    /// The window that has the input focus.
    pub fn focus(&self) -> Window {
        self.conn.get_input_focus().unwrap().reply().unwrap().focus
    }

    /// Every client message queued so far, as (window, type, data), after one round trip.
    pub fn messages(&self) -> Vec<(Window, Atom, [u32; 5])> {
        self.conn.sync().unwrap();
        let mut got = Vec::new();
        while let Some(event) = self.conn.poll_for_event().unwrap() {
            if let Event::ClientMessage(m) = event {
                got.push((m.window, m.type_, m.data.as_data32()));
            }
        }
        got
    }

    /// The first event this connection hears that `want` accepts within the deadline; the wait runs on a helper
    /// thread, which a message of our own wakes when the deadline passes first.
    pub fn wait_for(&self, want: impl Fn(&Event) -> bool + Sync) -> Option<Event> {
        let (stop, (tell, heard)) = (AtomicBool::new(false), mpsc::channel());
        thread::scope(|s| {
            s.spawn(|| {
                while let Ok(event) = self.conn.wait_for_event() {
                    if want(&event) {
                        let _ = tell.send(event);
                        return;
                    }
                    if stop.load(Ordering::SeqCst) {
                        return;
                    }
                }
            });
            let got = heard.recv_timeout(DEADLINE).ok();
            stop.store(true, Ordering::SeqCst);
            let wake = ClientMessageEvent::new(32, self.root, AtomEnum::NOTICE, [0; 5]);
            let mask = EventMask::SUBSTRUCTURE_NOTIFY;
            let sent = self.conn.send_event(false, self.root, mask, wake);
            let _ = sent.map(VoidCookie::ignore_error);
            let _ = self.conn.flush();
            got
        })
    }
}

/// This test process, which owns the guard: its windows are "ours".
pub fn me() -> u32 {
    std::process::id()
}

/// Another process.
pub fn other() -> u32 {
    me() + 1
}

/// This machine's name, as the kernel gives it and Qt writes it in `WM_CLIENT_MACHINE`.
pub fn host() -> Vec<u8> {
    let name = std::fs::read(HOSTNAME).unwrap();
    name.trim_ascii_end().to_vec()
}

/// A guard on the steady clock, in an X11 session.
pub fn guard() -> X11Guard {
    guard_on(Server::X11)
}

/// A guard on the steady clock, in a session on `server`.
pub fn guard_on(server: Server) -> X11Guard {
    X11Guard::new(Arc::new(SteadyClock::new()), server, Arc::default())
}

/// A guard in an X11 session, and what it notes for the scroll target.
pub struct Guarded {
    pub guard: X11Guard,
    pub entries: Arc<Entries>,
}

/// A guard whose notes the test hands to a scroll target.
pub fn guarded() -> Guarded {
    let entries = Arc::new(Entries::default());
    let clock = Arc::new(SteadyClock::new());
    Guarded {
        guard: X11Guard::new(clock, Server::X11, Arc::clone(&entries)),
        entries,
    }
}
