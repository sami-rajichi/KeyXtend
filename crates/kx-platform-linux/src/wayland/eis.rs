//! The EIS client (P15, ADR-0075): the handshake as a sender, the keyboard bound on each seat, its keymap compiled by
//! xkbcommon, and the device followed on the `kx-wayland` thread until the link ends or the last handle goes. reis keeps
//! the socket's reads and writes under its own locks, so keys go out on the sender's thread through `EisWire`.

use super::device::{Held, Wire, keymap_len, keymap_text};
use super::keyboard::Live;
use super::{Eis, EisKeyboard, Fault};
use crate::keymap::from_text;
use reis::PendingRequestResult;
use reis::ei::{self, handshake::ContextType, keyboard::KeyState, keyboard::KeymapType};
use reis::event::{Connection, Device, DeviceCapability, EiEvent, EiEventConverter};
use reis::handshake::EiHandshaker;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use rustix::net::{Shutdown, shutdown};
use rustix::time::{ClockId, clock_gettime};
use std::fs::File;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Microseconds in a second, and nanoseconds in a microsecond: EIS frames carry `CLOCK_MONOTONIC` in microseconds.
const MICROS: u64 = 1_000_000;
const NANOS: u64 = 1_000;

/// The EIS link over `socket`, its handshake done as a sender within the table's wait.
///
/// # Errors
/// `Eis` when the socket fails or the compositor does not finish the handshake in time.
pub(super) fn open(socket: OwnedFd, t: &Eis) -> Result<(ei::Context, EiEventConverter), Fault> {
    let context = ei::Context::new(UnixStream::from(socket)).map_err(|_| Fault::Eis)?;
    let mut shake = EiHandshaker::new(&t.name, ContextType::Sender);
    let until = Instant::now() + t.wait();
    loop {
        if !ready(&context, PollFlags::IN, until) || context.read().is_err() {
            return Err(Fault::Eis);
        }
        while let Some(pending) = context.pending_event() {
            let PendingRequestResult::Request(event) = pending else {
                return Err(Fault::Eis);
            };
            if let Some(done) = shake.handle_event(event).map_err(|_| Fault::Eis)? {
                let converter = EiEventConverter::new(&context, done);
                return Ok((context, converter));
            }
        }
    }
}

/// Follows the link until it ends or `stop`'s other end closes, keeping `keyboard`'s device and state; says why it
/// ended.
pub(super) fn run(
    context: &ei::Context,
    mut events: EiEventConverter,
    keyboard: &EisKeyboard,
    stop: &UnixStream,
    t: &Eis,
) -> Fault {
    loop {
        while let Some(pending) = context.pending_event() {
            match pending {
                PendingRequestResult::Request(event) => {
                    if events.handle_event(event).is_err() {
                        return Fault::Eis;
                    }
                }
                // An object already let go of, as libei skips them too.
                PendingRequestResult::InvalidObject(_) => {}
                PendingRequestResult::ParseError(_) => return Fault::Eis,
            }
        }
        while let Some(event) = events.next_event() {
            if let Some(fault) = apply(event, context, events.connection(), keyboard, t) {
                return fault;
            }
        }
        let fault = match woke(context, stop) {
            Woke::Socket => context.read().err().map(|_| Fault::Eis),
            Woke::Closed => Some(Fault::Closed),
            Woke::Failed => Some(Fault::Eis),
        };
        if let Some(fault) = fault {
            return fault;
        }
    }
}

/// What woke the EIS thread.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Woke {
    /// The compositor wrote, or its socket closed.
    Socket,
    /// The last handle went.
    Closed,
    /// The wait itself failed.
    Failed,
}

/// Waits with no end until `socket` has something to read or `stop`'s other end closes, which wins.
pub(super) fn woke(socket: impl AsFd, stop: impl AsFd) -> Woke {
    loop {
        let mut fds = [
            PollFd::new(&socket, PollFlags::IN),
            PollFd::new(&stop, PollFlags::IN),
        ];
        match poll(&mut fds, None) {
            Ok(_) if !fds[1].revents().is_empty() => return Woke::Closed,
            Ok(_) => return Woke::Socket,
            Err(Errno::INTR) => {}
            Err(_) => return Woke::Failed,
        }
    }
}

/// Follows one event: binds the keyboard on a new seat, takes a new keyboard, and keeps its state; `Some` at the end.
fn apply(
    event: EiEvent,
    context: &ei::Context,
    conn: &Connection,
    keyboard: &EisKeyboard,
    t: &Eis,
) -> Option<Fault> {
    match event {
        EiEvent::SeatAdded(added) => {
            added
                .seat
                .bind_capabilities(DeviceCapability::Keyboard.into());
            if !flush(context, t.wait()) {
                return Some(Fault::Eis);
            }
        }
        EiEvent::DeviceAdded(added) => {
            if let Some(live) = live(&added.device, context, conn, t) {
                keyboard.set(live);
                tracing::debug!("typing on Wayland is ready");
            }
        }
        EiEvent::DeviceRemoved(removed) => keyboard.gone(&removed.device),
        EiEvent::DevicePaused(paused) => keyboard.update(&paused.device, |h| h.resumed = false),
        EiEvent::DeviceResumed(resumed) => keyboard.update(&resumed.device, |h| h.resumed = true),
        EiEvent::KeyboardModifiers(m) => {
            let state = |h: &mut Held| h.modifiers(m.depressed, m.latched, m.locked, m.group);
            keyboard.update(&m.device, state);
        }
        EiEvent::Disconnected(_) => return Some(Fault::Eis),
        _ => {}
    }
    None
}

/// The keyboard `device` as one to type through: its XKB keymap read within the table's size and compiled; `None` for
/// a device with no keyboard or no keymap.
fn live(
    device: &Device,
    context: &ei::Context,
    conn: &Connection,
    t: &Eis,
) -> Option<Live<EisWire>> {
    let keyboard = device.interface::<ei::Keyboard>()?;
    let keymap = device.keymap().filter(|k| k.type_ == KeymapType::Xkb)?;
    let mut bytes = vec![0; keymap_len(keymap.size, t.max_keymap)?];
    // The compositor's file is read at its start whatever its offset; it is never mapped.
    File::from(keymap.fd.try_clone().ok()?)
        .read_exact_at(&mut bytes, 0)
        .ok()?;
    let map = from_text(keymap_text(bytes)?)?;
    let wire = EisWire {
        context: context.clone(),
        device: device.device().clone(),
        keyboard,
        conn: conn.clone(),
        sequence: 0,
        wait: t.wait(),
    };
    Some(Live {
        id: device.clone(),
        held: Held::new(Arc::new(map)),
        wire,
    })
}

/// One keyboard device's wire: requests buffered by reis, then written within the table's wait.
pub(crate) struct EisWire {
    context: ei::Context,
    device: ei::Device,
    keyboard: ei::Keyboard,
    conn: Connection,
    sequence: u32,
    wait: Duration,
}

impl Wire for EisWire {
    type Id = Device;

    fn start(&mut self) {
        self.device
            .start_emulating(self.conn.serial(), self.sequence);
        self.sequence = self.sequence.wrapping_add(1);
    }

    fn key(&mut self, code: u32, down: bool) {
        let state = if down {
            KeyState::Press
        } else {
            KeyState::Released
        };
        self.keyboard.key(code, state);
        self.device.frame(self.conn.serial(), micros());
    }

    fn stop(&mut self) {
        self.device.stop_emulating(self.conn.serial());
    }

    fn flush(&mut self) -> bool {
        flush(&self.context, self.wait)
    }

    fn close(&mut self) {
        // Both ends shut wake the EIS thread, which ends; a socket already shut is the end sought.
        let _ = shutdown(&self.context, Shutdown::Both);
    }
}

/// Writes what reis holds for `context` within `wait`; false when the compositor did not take it in time.
fn flush(context: &ei::Context, wait: Duration) -> bool {
    let until = Instant::now() + wait;
    loop {
        match context.flush() {
            Ok(()) => return true,
            Err(e) if e == Errno::AGAIN => {
                if !ready(context, PollFlags::OUT, until) {
                    return false;
                }
            }
            Err(_) => return false,
        }
    }
}

/// Waits until `context`'s socket is ready for `flags`, until `until` at most; false when time ran out or it failed.
fn ready(context: &ei::Context, flags: PollFlags, until: Instant) -> bool {
    loop {
        let left = timespec(until.saturating_duration_since(Instant::now()));
        let mut fds = [PollFd::new(context, flags)];
        match poll(&mut fds, Some(&left)) {
            Ok(n) => return n > 0,
            Err(Errno::INTR) => {}
            Err(_) => return false,
        }
    }
}

/// `wait` as poll's timeout, saturating.
fn timespec(wait: Duration) -> Timespec {
    Timespec {
        tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(wait.subsec_nanos()),
    }
}

/// `CLOCK_MONOTONIC` now in microseconds, as EIS frames carry it.
fn micros() -> u64 {
    let now = clock_gettime(ClockId::Monotonic);
    let secs = u64::try_from(now.tv_sec).unwrap_or(0);
    let nanos = u64::try_from(now.tv_nsec).unwrap_or(0);
    secs.saturating_mul(MICROS).saturating_add(nanos / NANOS)
}
