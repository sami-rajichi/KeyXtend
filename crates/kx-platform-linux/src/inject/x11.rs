//! The X11 side of typing (P15): `XTest` presses and core keymap changes on the injector's own connection, the board read
//! once per call, and the app and window in front by EWMH. Typed text never reaches a log.

use super::{Op, Route, TABLE, alone, none_sent, press_on, spare, type_on, undo};
use crate::keymap::{Keymap, Now};
use crate::layouts::ports::Keyboard as _;
use crate::layouts::xkb::Xkb;
use crate::x11::X;
use kx_module_api::Redacted;
use kx_module_api::ports::{InjectError, InputInjector, Scan, TextRoute};
use kx_platform::ui::UiError;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use x11rb::CURRENT_TIME;
use x11rb::connection::Connection;
use x11rb::cookie::VoidCookie;
use x11rb::errors::ConnectionError;
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;
use xkbcommon::xkb;

/// No keysym, which gives a borrowed keycode back.
const NO_SYMBOL: u32 = 0;
/// `XTest`'s device for the core keyboard.
const CORE: u8 = 0;
/// The levels a borrowed keycode holds its keysym on: two, so neither Shift nor Caps Lock changes it.
const LEVELS: u8 = 2;

/// A request sent with no reply to wait for.
type Sent<'a> = Result<VoidCookie<'a, RustConnection>, ConnectionError>;

/// The injector on X11: `XTest`, with a spare keycode borrowed for a character outside the keymap.
#[derive(Default)]
pub struct X11Injector {
    keyboard: Arc<Xkb>,
}

impl X11Injector {
    /// An injector that connects at its first call.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The X server as a route: its XKB names' keymap and state, its empty keycodes, and `XTest`.
impl Route for Xkb {
    fn read(&self) -> Option<(Arc<Keymap>, Now)> {
        let names = self.names_or_default()?;
        let map = self.keymap(&names)?;
        let now = self.now(&map)?;
        Some((map, now))
    }

    fn spare(&self) -> Option<u8> {
        let x = self.x().ok()?;
        spare_code(&x)
    }

    fn send(&self, plan: &[Op]) -> Result<(), InjectError> {
        if plan
            .iter()
            .any(|op| matches!(op, Op::Bind(_, c) if keysym(*c) == NO_SYMBOL))
        {
            return Err(InjectError::Unmappable);
        }
        let x = self.x().map_err(|_| none_sent(plan.len()))?;
        send(&x, plan)
    }
}

/// Sends `plan` on `x` and waits until the server took it; after a cut it sets right what went, and says how much went.
fn send(x: &X, plan: &[Op]) -> Result<(), InjectError> {
    let total = plan.len();
    let sent = plan.iter().take_while(|&&op| step(x, op).is_ok()).count();
    if sent == total && x.reply(x.conn.get_input_focus()).is_ok() {
        return Ok(());
    }
    for &op in &undo(&plan[..sent]) {
        // Best effort: the connection may already be gone.
        let _ = step(x, op);
    }
    let _ = x.conn.flush();
    Err(InjectError::Refused { sent, total })
}

/// Sends one step; only a settle waits.
fn step(x: &X, op: Op) -> Result<(), UiError> {
    let sent = match op {
        Op::Down(code) => press(x, KEY_PRESS_EVENT, code),
        Op::Up(code) => press(x, KEY_RELEASE_EVENT, code),
        Op::Bind(code, c) => bind(x, code, keysym(c)),
        Op::Unbind(code) => bind(x, code, NO_SYMBOL),
        Op::Settle => return settle(x),
    };
    sent.map(VoidCookie::ignore_error).map_err(|e| x.refused(e))
}

/// A fake key event of `kind` for keycode `code`.
fn press(x: &X, kind: u8, code: u8) -> Sent<'_> {
    x.conn
        .xtest_fake_input(kind, code, CURRENT_TIME, x.root, 0, 0, CORE)
}

/// Keycode `code` bound to keysym `sym` on both levels, as xdotool binds it: one keysym alone would let the server make
/// a letter lower and upper case, so Shift or the bare key would change its case.
fn bind(x: &X, code: u8, sym: u32) -> Sent<'_> {
    let syms = vec![sym; usize::from(LEVELS)];
    x.conn.change_keyboard_mapping(1, code, LEVELS, &syms)
}

/// Waits until the server took every step so far, then the table's settle time, so the app reads the new keymap.
fn settle(x: &X) -> Result<(), UiError> {
    x.reply(x.conn.get_input_focus())?;
    let wait = TABLE.as_ref().map_or(0, |t| t.borrow.settle_ms);
    thread::sleep(Duration::from_millis(wait));
    Ok(())
}

/// The keysym of `c`, by xkbcommon's table; `NO_SYMBOL` when it has none.
fn keysym(c: char) -> u32 {
    xkb::utf32_to_keysym(u32::from(c)).raw()
}

/// The server's highest keycode with no keysym, from its core keyboard mapping.
fn spare_code(x: &X) -> Option<u8> {
    let setup = x.conn.setup();
    let (first, last) = (setup.min_keycode, setup.max_keycode);
    let count = last.checked_sub(first)?.checked_add(1)?;
    let got = x.reply(x.conn.get_keyboard_mapping(first, count)).ok()?;
    spare(first, got.keysyms_per_keycode, &got.keysyms)
}

/// The window the window manager names active; `None` without one.
fn front(x: &X) -> Option<u32> {
    let active = x.longs(x.root, x.atoms.active).ok()?;
    active.first().copied().filter(|&w| w != 0)
}

impl InputInjector for X11Injector {
    fn tap(&self, key: Scan) -> Result<(), InjectError> {
        alone::tap(&self.keyboard, || self.keyboard.x().ok(), key)
    }

    fn chord(&self, held: &[Scan], key: Scan) -> Result<(), InjectError> {
        press_on(&*self.keyboard, held, key)
    }

    fn text(&self, typed: &Redacted<String>, route: TextRoute) -> Result<(), InjectError> {
        type_on(&*self.keyboard, typed.expose(), route)
    }

    fn target_app(&self) -> Option<String> {
        let x = self.keyboard.x().ok()?;
        let pid = *x.longs(front(&x)?, x.atoms.pid).ok()?.first()?;
        let t = &TABLE.as_ref()?.proc;
        let exe =
            std::fs::read_link(PathBuf::from(&t.root).join(pid.to_string()).join(&t.exe)).ok()?;
        Some(exe.file_name()?.to_string_lossy().into_owned())
    }

    fn front_window(&self) -> Option<u64> {
        let x = self.keyboard.x().ok()?;
        front(&x).map(u64::from)
    }
}
