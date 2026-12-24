//! The guard's watch on the root window, on its own connection and thread: when another window comes over our guarded
//! ones in `_NET_CLIENT_LIST_STACKING`, it raises them again within the lift cap (ADR-0064), it puts each of our windows
//! that comes on screen in its place and nudges them after a new scale, which it tells when our windows cannot follow
//! it, and it notes each window that comes to the front and where the pointer comes onto the keyboard (ADR-0029). It
//! ends once the guard is gone and the next change arrives, or the server goes.

use super::conn::{X, lock};
use super::front::{active, typable};
use super::nudge::nudge;
use super::ops::{higher, route};
use super::order::{Seen, covered, front_after};
use super::place::{Places, lift, risen};
use super::scale::Scale;
use super::screens::{dpi, followed};
use crate::scroll::TABLE;
use kx_module_api::Clock;
use kx_module_api::ports::{Point, Rect};
use kx_platform::ui::{LiftCap, OnScale, UiError};
use kx_platform_unix::scroll::{Entries, Entry};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    ChangeWindowAttributesAux, ConnectionExt as _, EnterNotifyEvent, EventMask, NotifyDetail,
    NotifyMode, Window,
};

/// The watch thread's name.
const THREAD: &str = "kx-x11-guard";
/// The thread that lifts our windows back as a pause ends, and the one that nudges them after a new scale.
const RESUME: &str = "kx-x11-resume";
const NUDGE: &str = "kx-x11-nudge";

/// What the guard and its watch share.
#[derive(Default)]
pub(super) struct Held {
    /// The windows the last guard run kept, bottom to top.
    pub guarded: Vec<Seen>,
    /// The cap on lift-backs.
    pub cap: LiftCap,
    /// The last window in front the focus may go back to.
    pub last: Option<Window>,
    /// The watch's connection while it runs, which hears the entries.
    pub ear: Option<Arc<X>>,
    /// Where the app laid our windows.
    pub places: Places,
    /// Hears each new scale our windows cannot follow.
    pub scaled: Option<OnScale>,
}

/// Starts the watch over `held`, noting entries in `entries` and timing lift-backs on `clock`; `running` goes false
/// again when the server goes.
///
/// # Errors
/// `Refused` when the X server or the system refuses the connection or the thread.
pub(super) fn start(
    held: &Arc<Mutex<Held>>,
    entries: &Arc<Entries>,
    clock: Arc<dyn Clock>,
    running: Arc<AtomicBool>,
) -> Result<(), UiError> {
    let x = Arc::new(X::open()?);
    let mask = EventMask::PROPERTY_CHANGE | EventMask::SUBSTRUCTURE_NOTIFY;
    let aux = ChangeWindowAttributesAux::new().event_mask(mask);
    x.done(x.conn.change_window_attributes(x.root, &aux))?;
    let (weak, lost) = (Arc::downgrade(held), UiError::Refused(x.table.codes.lost));
    lock(held).ear = Some(Arc::clone(&x));
    let entries = Arc::clone(entries);
    let run = move || {
        if hear(&x, &weak, &entries, &clock) {
            if let Some(held) = weak.upgrade() {
                lock(&held).ear = None;
            }
            running.store(false, Ordering::Release);
            tracing::warn!(
                "the guard's watch lost the X server, so the next guard run starts it again"
            );
        }
    };
    thread::Builder::new()
        .name(THREAD.into())
        .spawn(run)
        .map(drop)
        .map_err(|_| lost)
}

/// Answers each change of the root's stacking list, front window or DPI, each window of ours that comes on screen and
/// each entry on the keyboard, until the guard is gone, then false, or the server goes, then true.
fn hear(x: &Arc<X>, held: &Weak<Mutex<Held>>, entries: &Entries, clock: &Arc<dyn Clock>) -> bool {
    let mut scale = Scale::new(dpi(x));
    while let Ok(event) = x.conn.wait_for_event() {
        let Some(strong) = held.upgrade() else {
            return false;
        };
        let e = match event {
            Event::PropertyNotify(e) if e.window == x.root => e,
            Event::EnterNotify(e) => {
                note(x, entries, &e);
                continue;
            }
            Event::MapNotify(e) if e.override_redirect && x.ours(e.window) => {
                // One that hid again meanwhile needs no place.
                let _ = risen(x, &lock(&strong).places, e.window);
                continue;
            }
            _ => continue,
        };
        if e.atom == x.atoms.stacking {
            lift_back(x, &strong, clock);
        } else if e.atom == x.atoms.active {
            let front = active(x);
            let reach = front.is_some_and(|w| typable(x, w));
            let mut held = lock(&strong);
            held.last = front_after(front, reach, held.last);
        } else if e.atom == x.atoms.resources {
            rescale(x, &strong, &mut scale);
        }
    }
    true
}

/// Nudges our windows a moment after the desktop's DPI is no longer `scale`, which follows it, and tells of one that
/// waits for the next start, outside the lock.
fn rescale(x: &Arc<X>, held: &Arc<Mutex<Held>>, scale: &mut Scale) {
    if !scale.moved(dpi(x)) {
        return;
    }
    let told = lock(held).scaled.clone();
    if let Some(told) = told.filter(|_| scale.waits() && !followed(x)) {
        told();
    }
    let wait = Duration::from_millis(x.table.resources.nudge_ms);
    // A refused nudge leaves the windows where the desktop has them.
    later(NUDGE, x, held, wait, |x, _| {
        let _ = nudge(x);
    });
}

/// Notes entry `e` on one of our windows, with the window's box then; a grab's end or a move out of a window inside
/// ours is none.
fn note(x: &X, entries: &Entries, e: &EnterNotifyEvent) {
    if e.mode != NotifyMode::NORMAL || e.detail == NotifyDetail::INFERIOR {
        return;
    }
    let Ok(size) = x.reply(x.conn.get_geometry(e.event)) else {
        return;
    };
    let [x_in, y_in, x, y] = [e.event_x, e.event_y, e.root_x, e.root_y].map(i32::from);
    let keyboard = Rect {
        x: x - x_in,
        y: y - y_in,
        w: size.width.into(),
        h: size.height.into(),
    };
    let at = Point { x, y };
    let near = TABLE.as_ref().map_or(0, |t| t.wheel.back_px);
    entries.entered(e.event, Entry { at, keyboard }, near);
}

/// Raises our guarded windows again, in their order, when another window of our layer lies over one of them and the
/// cap allows. Past the cap it logs once, waits out the pause, then looks again.
pub(super) fn lift_back(x: &Arc<X>, held: &Arc<Mutex<Held>>, clock: &Arc<dyn Clock>) {
    let Ok(stack) = x.stack() else {
        return;
    };
    let guarded = lock(held).guarded.clone();
    let shown: Vec<Seen> = guarded
        .into_iter()
        .filter(|s| stack.contains(&s.id))
        .collect();
    let ids: Vec<Window> = shown.iter().map(|s| s.id).collect();
    if !covered(&stack, &ids, |w| x.ours(w), |w| higher(x, w)) {
        return;
    }
    let allowed = lock(held).cap.allow(clock.now());
    match allowed {
        // A refused raise leaves the window where it is; the next stacking change tries again.
        Ok(()) => drop(lift(x, &shown, &lock(held).places, route(x))),
        Err(pause) => {
            pause.warn();
            if pause.reached.is_some() {
                resume(x, held, clock, pause.left);
            }
        }
    }
}

/// Looks again once `left` has passed, as the pause that started now ends.
fn resume(x: &Arc<X>, held: &Arc<Mutex<Held>>, clock: &Arc<dyn Clock>, left: Duration) {
    let clock = Arc::clone(clock);
    later(RESUME, x, held, left, move |x, held| {
        lift_back(x, held, &clock);
    });
}

/// Runs `act` on a thread named `name` once `wait` has passed, while the guard lives.
fn later<F>(name: &str, x: &Arc<X>, held: &Arc<Mutex<Held>>, wait: Duration, act: F)
where
    F: FnOnce(&Arc<X>, &Arc<Mutex<Held>>) + Send + 'static,
{
    let (x, weak) = (Arc::clone(x), Arc::downgrade(held));
    let body = move || {
        thread::sleep(wait);
        if let Some(held) = weak.upgrade() {
            act(&x, &held);
        }
    };
    if thread::Builder::new()
        .name(name.into())
        .spawn(body)
        .is_err()
    {
        tracing::warn!("the guard could not wait, so the next change puts our windows right");
    }
}

#[cfg(test)]
mod tests;
