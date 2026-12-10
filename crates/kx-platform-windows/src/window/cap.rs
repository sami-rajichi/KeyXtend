//! The guard's lift-back cap (ADR-0064): one count for all our windows, set from any thread and counted on the
//! windows' own, on the performance counter. A window the cap keeps down, and the owner it would lift, each get a timer
//! that lifts them as the pause ends.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use kx_module_api::{Clock, US_PER_MS};
use kx_platform::ui::{LiftCap, Pause};
use windows::Win32::Foundation::{HWND, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer, WM_TIMER};

use super::top::{recheck, recheck_id};
use crate::{QpcClock, lock};

/// The cap the hub sets; no lock on it is held while a window moves or a line is logged.
static CAP: Mutex<LiftCap> = Mutex::new(LiftCap::new());

/// Caps the lift-backs at `max` within any `window`.
pub(super) fn set(max: u32, window: Duration) {
    lock(&CAP).set(max, window);
}

/// True when the guard may lift `root`, the owner our told window `hwnd` would lift, back now, which then counts. Else
/// it logs a pause that starts and sets the timer that checks both again as the pause ends; with no clock it never caps.
pub(super) fn allow(hwnd: HWND, root: HWND) -> bool {
    static CLOCK: OnceLock<Option<QpcClock>> = OnceLock::new();
    let Some(clock) = CLOCK.get_or_init(|| QpcClock::new().ok()) else {
        return true;
    };
    let verdict = lock(&CAP).allow(clock.now());
    let wait = |pause: &Pause| {
        pause.warn();
        wake_in(hwnd, pause.left);
        if root != hwnd {
            wake_in(root, pause.left);
        }
    };
    verdict.inspect_err(wait).is_ok()
}

/// The pause timer's id: the guard's own message id, which no other timer of our windows takes.
fn timer_id() -> Option<usize> {
    recheck_id().and_then(|id| usize::try_from(id).ok())
}

/// Sets `hwnd`'s pause timer to ring once `left` has passed, in whole ms rounded up; a later refusal sets it again.
#[allow(unsafe_code, reason = "Sets a timer on our own window.")]
fn wake_in(hwnd: HWND, left: Duration) {
    let Some(id) = timer_id() else {
        return;
    };
    let ms = left.as_micros().div_ceil(u128::from(US_PER_MS));
    // SAFETY: a timer on our own window with no callback; it posts `WM_TIMER`, which the guard's procedure answers.
    let _ = unsafe { SetTimer(Some(hwnd), id, u32::try_from(ms).unwrap_or(u32::MAX), None) };
}

/// True for the pause timer's message.
pub(super) fn rang(msg: u32, wparam: WPARAM) -> bool {
    msg == WM_TIMER && timer_id() == Some(wparam.0)
}

/// Stops `hwnd`'s pause timer and checks the window again, so one dropped during the pause comes back.
#[allow(unsafe_code, reason = "Stops a timer on our own window.")]
pub(super) fn resume(hwnd: HWND) {
    if let Some(id) = timer_id() {
        // SAFETY: stops our own timer on our own window; one already gone needs nothing more.
        let _ = unsafe { KillTimer(Some(hwnd), id) };
    }
    recheck(hwnd);
}
