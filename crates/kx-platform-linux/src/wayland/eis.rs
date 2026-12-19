//! The EIS client (P15, ADR-0075, ADR-0083): the handshake as a sender, the keyboard and the pointer bound on each seat,
//! the keymap compiled by xkbcommon, and the devices followed on the `kx-wayland` thread until the link ends or the last
//! handle goes. reis keeps the socket's reads and writes under its own locks, so each sender writes on its own thread.

use super::device::{Held, keymap_len, keymap_text};
use super::wire::{EisWire, Mouse, flush, ready};
use super::{Eis, EisDevices, Fault, keyboard, pointer};
use crate::keymap::from_text;
use reis::PendingRequestResult;
use reis::ei::{self, handshake::ContextType, keyboard::KeymapType};
use reis::event::{Connection, Device, DeviceCapability, EiEvent, EiEventConverter};
use reis::handshake::EiHandshaker;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;
use std::fs::File;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Instant;

/// What we ask of each seat: keys, and a pointer with its wheel.
const WANTED: [DeviceCapability; 3] = [
    DeviceCapability::Keyboard,
    DeviceCapability::Pointer,
    DeviceCapability::Scroll,
];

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

/// Follows the link until it ends or `stop`'s other end closes, keeping the devices and their state in `kept`; says why
/// it ended.
pub(super) fn run(
    context: &ei::Context,
    mut events: EiEventConverter,
    kept: &EisDevices,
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
            if let Some(fault) = apply(event, context, events.connection(), kept, t) {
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

/// Follows one event: binds what we want on a new seat, takes a new device, and keeps its state; `Some` at the end.
fn apply(
    event: EiEvent,
    context: &ei::Context,
    conn: &Connection,
    kept: &EisDevices,
    t: &Eis,
) -> Option<Fault> {
    match event {
        EiEvent::SeatAdded(added) => {
            let wanted = WANTED.into_iter().collect();
            added.seat.bind_capabilities(wanted);
            if !flush(context, t.wait()) {
                return Some(Fault::Eis);
            }
        }
        EiEvent::DeviceAdded(added) => {
            if let Some(live) = keys(&added.device, context, conn, t) {
                kept.keyboard.set(live);
                tracing::debug!("typing on Wayland is ready");
            }
            if let Some(part) = Mouse::of(&added.device) {
                kept.pointer.set(pointer::Live {
                    id: added.device.clone(),
                    resumed: false,
                    wire: EisWire::new(context, conn, &added.device, part, t.wait()),
                });
            }
        }
        EiEvent::DeviceRemoved(removed) => {
            kept.keyboard.gone(&removed.device);
            kept.pointer.gone(&removed.device);
        }
        EiEvent::DevicePaused(paused) => kept.resume(&paused.device, false),
        EiEvent::DeviceResumed(resumed) => kept.resume(&resumed.device, true),
        EiEvent::KeyboardModifiers(m) => {
            let state = |h: &mut Held| h.modifiers(m.depressed, m.latched, m.locked, m.group);
            kept.keyboard.update(&m.device, state);
        }
        EiEvent::Disconnected(_) => return Some(Fault::Eis),
        _ => {}
    }
    None
}

/// The keyboard `device` as one to type through: its XKB keymap read within the table's size and compiled; `None` for
/// a device with no keyboard or no keymap.
fn keys(
    device: &Device,
    context: &ei::Context,
    conn: &Connection,
    t: &Eis,
) -> Option<keyboard::Live<EisWire<ei::Keyboard>>> {
    let part = device.interface::<ei::Keyboard>()?;
    let keymap = device.keymap().filter(|k| k.type_ == KeymapType::Xkb)?;
    let mut bytes = vec![0; keymap_len(keymap.size, t.max_keymap)?];
    // The compositor's file is read at its start whatever its offset; it is never mapped.
    File::from(keymap.fd.try_clone().ok()?)
        .read_exact_at(&mut bytes, 0)
        .ok()?;
    let map = from_text(keymap_text(bytes)?)?;
    let wire = EisWire::new(context, conn, device, part, t.wait());
    Some(keyboard::Live {
        id: device.clone(),
        held: Held::new(Arc::new(map)),
        wire,
    })
}
