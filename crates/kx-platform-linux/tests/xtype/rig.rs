//! The typing tests' own X11 client: a focused window that hears keys, the layout `setxkbmap` sets, and what the client
//! heard while the injector typed, with the keysyms a changed keycode held at once.

use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::cookie::VoidCookie;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, InputFocus,
    KEY_PRESS_EVENT, KEY_RELEASE_EVENT, Mapping, Window, WindowClass,
};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;
use x11rb::{COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT};

/// Why a test cannot run without a display.
const NEEDS_X: &str = "needs an X server: run under xvfb-run -a with --ignored";
/// How long a test waits for the keys before it fails.
const DEADLINE: Duration = Duration::from_secs(10);
/// The tool that sets the server's layout, and its rules and model.
const SETXKBMAP: &str = "setxkbmap";
const NAMES: [&str; 4] = ["-rules", "evdev", "-model", "pc105"];
/// The test window's size.
const SIDE: u16 = 100;
/// The tests take turns on the one keyboard.
static TURN: Mutex<()> = Mutex::new(());
/// One connection held for the whole run: Xvfb resets when its last client leaves.
static KEEP: OnceLock<RustConnection> = OnceLock::new();

/// What the test client heard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// A key went down at this keycode, with this modifier state.
    Down(u8, u16),
    /// A key went up at this keycode.
    Up(u8),
    /// This keycode's keysyms changed to these, read as the change was heard.
    Bound(u8, Vec<u32>),
}

/// The test's own connection and its focused window.
pub struct Desk {
    pub conn: RustConnection,
    pub win: Window,
}

impl Desk {
    /// Sets the server's layout to `layout`, then opens a focused window that hears keys, after the test before.
    pub fn open(layout: &str) -> (Self, MutexGuard<'static, ()>) {
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        KEEP.get_or_init(|| RustConnection::connect(None).expect(NEEDS_X).0);
        let set = Command::new(SETXKBMAP)
            .args(NAMES)
            .args(["-layout", layout])
            .status();
        assert!(set.expect(SETXKBMAP).success(), "{SETXKBMAP} {layout}");
        let (conn, screen) = RustConnection::connect(None).expect(NEEDS_X);
        let root = conn.setup().roots[screen].root;
        let win = conn.generate_id().unwrap();
        let keys = EventMask::KEY_PRESS | EventMask::KEY_RELEASE;
        let aux = CreateWindowAux::new().event_mask(keys);
        let class = WindowClass::INPUT_OUTPUT;
        let made = conn.create_window(
            COPY_DEPTH_FROM_PARENT,
            win,
            root,
            0,
            0,
            SIDE,
            SIDE,
            0,
            class,
            COPY_FROM_PARENT,
            &aux,
        );
        made.unwrap().check().unwrap();
        conn.map_window(win).unwrap().check().unwrap();
        let focus = conn.set_input_focus(InputFocus::PARENT, win, x11rb::CURRENT_TIME);
        focus.unwrap().check().unwrap();
        (Self { conn, win }, turn)
    }

    /// The keysyms keycode `code` holds now.
    pub fn syms(&self, code: u8) -> Vec<u32> {
        let reply = self
            .conn
            .get_keyboard_mapping(code, 1)
            .unwrap()
            .reply()
            .unwrap();
        reply.keysyms
    }

    /// Runs `typing` on a helper thread while this client hears, until `enough` accepts what it heard or the deadline.
    pub fn hear<T: Send>(
        &self,
        typing: impl FnOnce() -> T + Send,
        enough: impl Fn(&[Heard]) -> bool,
    ) -> (T, Vec<Heard>) {
        let (stop, (tell, heard)) = (AtomicBool::new(false), mpsc::channel());
        thread::scope(|s| {
            s.spawn(|| self.listen(&stop, &tell));
            let typed = s.spawn(typing);
            let mut got = Vec::new();
            while !enough(&got) {
                let Ok(h) = heard.recv_timeout(DEADLINE) else {
                    break;
                };
                got.push(h);
            }
            stop.store(true, Ordering::SeqCst);
            self.wake();
            (typed.join().unwrap(), got)
        })
    }

    /// Hands each key and keyboard-mapping event to `tell` until `stop`.
    fn listen(&self, stop: &AtomicBool, tell: &mpsc::Sender<Heard>) {
        while let Ok(event) = self.conn.wait_for_event() {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            let heard = match event {
                Event::KeyPress(k) => Heard::Down(k.detail, k.state.into()),
                Event::KeyRelease(k) => Heard::Up(k.detail),
                Event::MappingNotify(m) if m.request == Mapping::KEYBOARD => {
                    Heard::Bound(m.first_keycode, self.syms(m.first_keycode))
                }
                _ => continue,
            };
            let _ = tell.send(heard);
        }
    }

    /// Holds key `code` down from this client, as a user would, until the guard drops.
    pub fn hold(&self, code: u8) -> Held<'_> {
        self.fake(KEY_PRESS_EVENT, code);
        Held { desk: self, code }
    }

    /// A fake key event of `kind` for keycode `code`, taken before this returns.
    fn fake(&self, kind: u8, code: u8) {
        let sent =
            self.conn
                .xtest_fake_input(kind, code, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0);
        sent.unwrap().check().unwrap();
    }
    /// Wakes the listening thread with a message to the window.
    fn wake(&self) {
        let wake = ClientMessageEvent::new(32, self.win, x11rb::NONE, [0; 5]);
        let sent = self
            .conn
            .send_event(false, self.win, EventMask::NO_EVENT, wake);
        let _ = sent.map(VoidCookie::ignore_error);
        let _ = self.conn.flush();
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = self
            .conn
            .destroy_window(self.win)
            .map(VoidCookie::ignore_error);
        let _ = self.conn.flush();
    }
}

/// A key this client holds down; it goes up when the guard drops, even after a failed check.
pub struct Held<'a> {
    desk: &'a Desk,
    code: u8,
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        self.desk.fake(KEY_RELEASE_EVENT, self.code);
    }
}
