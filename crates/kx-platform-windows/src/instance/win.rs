//! The Windows side of the one running copy: the session mutex and the message-only command window.
//! Windows keeps window messages inside one desktop, so only programs in this user session can reach the window.

use std::cell::OnceCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use kx_platform::ui::{Asked, Claim, Command, Handed, Instance, Running, UiError};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, FindWindowExW, HWND_MESSAGE, PostMessageW, WM_APP, WM_NCCREATE,
    WM_NCDESTROY,
};
use windows::core::PCWSTR;

use super::{Hold, class_name, code, ending_name, from_code, hold_of, mutex_name};
use crate::hidden::{Hidden, Kind, answer};
use crate::{lock, refused, wide};

mod end;
mod handed;

use handed::WinHanded;

/// The message a later copy posts, with the command's code as its first value and its process id as the second.
const COMMAND_MSG: u32 = WM_APP;

/// Called with each command a later copy hands over.
type OnCommand = Box<dyn Fn(Asked) + Send>;
/// Where the running copy keeps its listener, shared with the command window's thread.
type Slot = Arc<Mutex<Option<OnCommand>>>;

thread_local! {
    /// The listener slot, on the command window's thread only.
    static SLOT: OnceCell<Slot> = const { OnceCell::new() };
}

/// One running copy per user session, named after the app.
#[derive(Clone, Debug)]
pub struct WinInstance {
    mutex: Vec<u16>,
    class: Vec<u16>,
    ending: Vec<u16>,
}

impl WinInstance {
    /// The instance of app `app`, whose name makes the mutex and the command and ending windows' classes.
    #[must_use]
    pub fn new(app: &str) -> Self {
        Self {
            mutex: wide(&mutex_name(app)),
            class: wide(&class_name(app)),
            ending: wide(&ending_name(app)),
        }
    }
}

impl Instance for WinInstance {
    fn claim(&self) -> Result<Box<dyn Claim>, Running> {
        let mutex = hold(&self.mutex)?;
        Ok(Box::new(WinClaim {
            mutex,
            class: self.class.clone(),
            ending: self.ending.clone(),
            slot: Slot::default(),
            listener: None,
            marker: None,
        }))
    }

    #[allow(
        unsafe_code,
        reason = "Finds the command window and posts it a number."
    )]
    fn hand(&self, command: Command) -> Result<Box<dyn Handed>, UiError> {
        let class = PCWSTR(self.class.as_ptr());
        // SAFETY: the class name ends with a null; only message-only windows are searched.
        let window = unsafe { FindWindowExW(Some(HWND_MESSAGE), None, class, PCWSTR::null()) }
            .map_err(|_| UiError::NoWindow)?;
        if command == Command::Settings {
            let_front(window);
        }
        let handed = WinHanded::to(window);
        let (wparam, lparam) = (WPARAM(code(command)), WinHanded::asker());
        // SAFETY: posts plain numbers; nothing points into our memory.
        unsafe { PostMessageW(Some(window), COMMAND_MSG, wparam, lparam) }
            .map_err(|e| refused(&e))?;
        Ok(Box::new(handed))
    }

    fn end_stuck(&self, wait: std::time::Duration) -> Result<(), UiError> {
        end::end_stuck(&self.ending, wait)
    }
}

/// Lets the copy that owns `window` come in front, as Settings takes the focus when it opens (ADR-0064). Microsoft says
/// a uiAccess copy may do so anyway; a plain build needs this right, which a program the person just started passes on.
#[allow(unsafe_code, reason = "Passes on the right to come in front.")]
fn let_front(window: HWND) {
    if let Some(pid) = end::owner_of(window) {
        // SAFETY: a plain call that takes a number; refused, Settings opens behind.
        let _ = unsafe { AllowSetForegroundWindow(pid) };
    }
}

/// Makes the session mutex `name`: `Some` when this copy made it, `None` when Windows could not check.
#[allow(unsafe_code, reason = "Makes a named mutex that `Owned` closes.")]
fn hold(name: &[u16]) -> Result<Option<Owned>, Running> {
    // SAFETY: `name` ends with a null and outlives the call.
    let made = unsafe { CreateMutexW(None, false, PCWSTR(name.as_ptr())) };
    // SAFETY: a plain query, read right after the call it describes.
    let error = unsafe { GetLastError() }.0;
    let handle = made.ok().map(Owned);
    match hold_of(handle.is_some(), error) {
        Hold::Ours => Ok(handle),
        Hold::Taken => Err(Running),
        Hold::Unknown => Ok(None),
    }
}

/// A kernel handle we own, closed once when dropped.
#[derive(Debug)]
struct Owned(HANDLE);

// SAFETY: a kernel handle is a process-wide index; any thread may use or close it.
#[allow(unsafe_code, reason = "A kernel handle may move between threads.")]
unsafe impl Send for Owned {}

impl Drop for Owned {
    #[allow(unsafe_code, reason = "Closes the handle we own.")]
    fn drop(&mut self) {
        // SAFETY: closes a handle Windows gave us, once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// The running copy's claim: the session mutex, the command window once it listens, and the ending window once deaf.
struct WinClaim {
    mutex: Option<Owned>,
    class: Vec<u16>,
    ending: Vec<u16>,
    slot: Slot,
    listener: Option<Hidden>,
    marker: Option<Hidden>,
}

impl Claim for WinClaim {
    /// The first call opens the command window on its own thread, where `on` runs; a later call replaces `on`.
    fn listen(&mut self, on: OnCommand) -> Result<(), UiError> {
        let earlier = lock(&self.slot).replace(on);
        if self.listener.is_some() {
            return Ok(());
        }
        let slot = Arc::clone(&self.slot);
        let setup = move || drop(SLOT.with(|s| s.set(slot)));
        match Hidden::start(self.class.clone(), Kind::MessageOnly, Some(proc), setup) {
            Ok(listener) => self.listener = Some(listener),
            Err(e) => {
                *lock(&self.slot) = earlier;
                return Err(e);
            }
        }
        Ok(())
    }

    /// Closes the command window as a drop does and lets go of the listener, keeping the session mutex. It then shows
    /// the ending window, which hears nothing; without it a later copy can only wait, never end this one.
    fn deafen(&mut self) {
        if let Some(listener) = self.listener.take() {
            listener.stop();
        }
        let gone = lock(&self.slot).take();
        drop(gone);
        if self.marker.is_none() {
            let shown = Hidden::start(self.ending.clone(), Kind::MessageOnly, Some(answer), || {});
            if let Err(e) = &shown {
                tracing::warn!(error = %e, "no ending window, so a later copy cannot end this one if it sticks");
            }
            self.marker = shown.ok();
        }
    }
}

impl Drop for WinClaim {
    fn drop(&mut self) {
        let windows = [self.listener.take(), self.marker.take()];
        for window in windows.into_iter().flatten() {
            window.stop();
        }
        drop(self.mutex.take());
    }
}

/// Hands each known command to the listener and marks the window as one that answers; any other message gets Windows'
/// default handling.
#[allow(unsafe_code, reason = "The window procedure of our command window.")]
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_NCCREATE => handed::mark(hwnd),
        WM_NCDESTROY => handed::unmark(hwnd),
        _ => {}
    }
    if msg != COMMAND_MSG {
        // SAFETY: our own window's message, with its own values.
        return unsafe { answer(hwnd, msg, wparam, lparam) };
    }
    let answer = handed::answer(hwnd, lparam);
    match from_code(wparam.0) {
        Some(command) => {
            SLOT.with(|s| s.get().map(|slot| heard(slot, Asked { command, answer })));
        }
        // A newer version's command: this copy knows none such, but it works, so it says so.
        None => answer.give(),
    }
    LRESULT::default()
}

/// Calls the listener with what a later copy `asked` outside the lock, so it may wait for a thread that calls `listen`.
/// A panic must not cross into Windows, which would end the program; a listener set during the call wins.
fn heard(slot: &Slot, asked: Asked) {
    let Some(on) = lock(slot).take() else {
        return;
    };
    let _ = catch_unwind(AssertUnwindSafe(|| on(asked)));
    let mut now = lock(slot);
    if now.is_none() {
        *now = Some(on);
    }
}

#[cfg(test)]
mod tests;
