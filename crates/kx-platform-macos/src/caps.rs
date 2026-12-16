//! Caps Lock (P15): a lock the keyboard driver holds, which no posted key changes, so it is read and turned through
//! IOKit's HID system, as no permission guards it.
#![allow(
    unsafe_code,
    reason = "IOKit has no safe binding here; each call says why it is sound."
)]

use std::ffi::{CStr, c_char, c_void};

/// The driver's service, and how a client that reads and sets parameters opens it (`IOHIDLib.h`, `IOHIDShared.h`).
const SERVICE: &CStr = c"IOHIDSystem";
const PARAMETERS: u32 = 1;
/// The lock that is Caps Lock (`IOHIDShared.h`, `kIOHIDCapsLockState`).
const CAPS: i32 = 1;
/// The kernel's status for a call that worked.
const DONE: i32 = 0;
/// No port: the default main port, and what a failed lookup gives.
const NO_PORT: u32 = 0;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    static mach_task_self_: u32;
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(port: u32, matching: *mut c_void) -> u32;
    fn IOServiceOpen(service: u32, task: u32, kind: u32, connection: *mut u32) -> i32;
    fn IOServiceClose(connection: u32) -> i32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IOHIDGetModifierLockState(connection: u32, lock: i32, on: *mut bool) -> i32;
    fn IOHIDSetModifierLockState(connection: u32, lock: i32, on: bool) -> i32;
}

/// An open connection to the HID system, closed when it drops.
struct Connection(u32);

impl Connection {
    /// Opens the HID system's parameters.
    fn open() -> Option<Self> {
        // SAFETY: the name is a constant C string; a null dictionary would only find no service.
        let service =
            unsafe { IOServiceGetMatchingService(NO_PORT, IOServiceMatching(SERVICE.as_ptr())) };
        if service == NO_PORT {
            return None;
        }
        let mut connection = NO_PORT;
        // SAFETY: the service is open, the out pointer names a live local, and the service is let go once, after it.
        let opened = unsafe {
            let opened = IOServiceOpen(service, mach_task_self_, PARAMETERS, &raw mut connection);
            IOObjectRelease(service);
            opened
        };
        (opened == DONE).then_some(Self(connection))
    }

    /// Whether Caps Lock is on.
    fn on(&self) -> Option<bool> {
        let mut on = false;
        // SAFETY: the connection is open and the out pointer names a live local.
        let read = unsafe { IOHIDGetModifierLockState(self.0, CAPS, &raw mut on) };
        (read == DONE).then_some(on)
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: the connection is open, and closed only here.
        unsafe { IOServiceClose(self.0) };
    }
}

/// Turns Caps Lock the other way; `None` when the system would not.
pub(crate) fn toggle() -> Option<()> {
    let hid = Connection::open()?;
    let on = !hid.on()?;
    // SAFETY: the connection is open; the lock and its state are plain values.
    let set = unsafe { IOHIDSetModifierLockState(hid.0, CAPS, on) };
    (set == DONE).then_some(())
}

/// True while Caps Lock is on.
pub(crate) fn on() -> bool {
    Connection::open()
        .and_then(|hid| hid.on())
        .unwrap_or_default()
}
