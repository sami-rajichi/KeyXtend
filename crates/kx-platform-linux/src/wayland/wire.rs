//! One EIS device's wire (P15, ADR-0075): requests buffered by reis in one emulation sequence, then written within the
//! table's wait. The keyboard sends keys and the pointer trips of the wheel, each on its device's own interfaces.

use super::device::{Keys, Wheel, Wire};
use reis::ei::{self, keyboard::KeyState};
use reis::event::{Connection, Device};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use rustix::net::{Shutdown, shutdown};
use rustix::time::{ClockId, clock_gettime};
use std::time::{Duration, Instant};

/// Microseconds in a second, and nanoseconds in a microsecond: EIS frames carry `CLOCK_MONOTONIC` in microseconds.
const MICROS: u64 = 1_000_000;
const NANOS: u64 = 1_000;

/// The interfaces a pointer that turns the wheel needs.
pub(crate) struct Mouse {
    pointer: ei::Pointer,
    scroll: ei::Scroll,
}

impl Mouse {
    /// The pointer and the wheel of `device`; `None` when it lacks either.
    pub(super) fn of(device: &Device) -> Option<Self> {
        Some(Self {
            pointer: device.interface::<ei::Pointer>()?,
            scroll: device.interface::<ei::Scroll>()?,
        })
    }
}

/// One device's wire over its interfaces `P`.
pub(crate) struct EisWire<P> {
    context: ei::Context,
    device: ei::Device,
    part: P,
    conn: Connection,
    sequence: u32,
    wait: Duration,
}

impl<P> EisWire<P> {
    /// The wire of `device` on `context`, its requests on `part` and each write waiting `wait` at most.
    pub(super) fn new(
        context: &ei::Context,
        conn: &Connection,
        device: &Device,
        part: P,
        wait: Duration,
    ) -> Self {
        Self {
            context: context.clone(),
            device: device.device().clone(),
            part,
            conn: conn.clone(),
            sequence: 0,
            wait,
        }
    }

    /// Ends what was written as one frame, as it happened now.
    fn frame(&self) {
        self.device.frame(self.conn.serial(), micros());
    }
}

impl<P> Wire for EisWire<P> {
    type Id = Device;

    fn start(&mut self) {
        self.device
            .start_emulating(self.conn.serial(), self.sequence);
        self.sequence = self.sequence.wrapping_add(1);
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

impl Keys for EisWire<ei::Keyboard> {
    fn key(&mut self, code: u32, down: bool) {
        let state = if down {
            KeyState::Press
        } else {
            KeyState::Released
        };
        self.part.key(code, state);
        self.frame();
    }
}

impl Wheel for EisWire<Mouse> {
    fn go(&mut self, away: [f64; 2]) {
        let [x, y] = away.map(narrow);
        self.part.pointer.motion_relative(x, y);
        self.frame();
    }

    fn nudge(&mut self, by: [f64; 2]) {
        let [x, y] = by.map(narrow);
        self.part.scroll.scroll(x, y);
        self.frame();
    }

    fn notch(&mut self, [x, y]: [i32; 2]) {
        self.part.scroll.scroll_discrete(x, y);
        self.frame();
    }
}

/// `far` as EIS carries it.
#[allow(
    clippy::cast_possible_truncation,
    reason = "A distance on a screen fits an f32, which is what EIS carries."
)]
const fn narrow(far: f64) -> f32 {
    far as f32
}

/// Writes what reis holds for `context` within `wait`; false when the compositor did not take it in time.
pub(super) fn flush(context: &ei::Context, wait: Duration) -> bool {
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
pub(super) fn ready(context: &ei::Context, flags: PollFlags, until: Instant) -> bool {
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
