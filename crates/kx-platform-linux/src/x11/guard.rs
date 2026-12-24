//! The X11 window guard for every Qt window under the `xcb` platform, natively or through Xwayland. It keeps Qt's
//! utility type and changes only states, hints and protocols, for the reasons ADR-0074 gives.

use super::conn::{Link, X, lock};
use super::front;
use super::ops::{self, marks, route, shown, titled};
use super::order::{Seen, each, spared};
use super::place::{self, Place};
use super::watch::{self, Held};
use crate::session::Server;
use kx_module_api::Clock;
use kx_module_api::ports::Rect;
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::{FocusToken, OnScale, UiError, Watched, WindowGuard};
use kx_platform_unix::scroll::Entries;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt as _, EventMask, Window};

/// The X11 window guard: one connection for the UI thread's calls, and a watch on its own connection.
pub struct X11Guard {
    link: Link,
    held: Arc<Mutex<Held>>,
    /// Where the pointer came onto the keyboard, and our windows that page, for the scroll target.
    entries: Arc<Entries>,
    clock: Arc<dyn Clock>,
    /// True while the watch runs.
    watching: Arc<AtomicBool>,
    /// True on X11, where the guard sees every window's focus; on Wayland it guesses none and gives none back.
    sees_all: bool,
}

impl X11Guard {
    /// A guard for a session on `server` that connects at its first call, times its lift-backs on `clock` and notes what
    /// the scroll target needs in `entries`.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>, server: Server, entries: Arc<Entries>) -> Self {
        Self {
            link: Link::default(),
            held: Arc::default(),
            entries,
            clock,
            watching: Arc::default(),
            sees_all: server == Server::X11,
        }
    }

    /// Lays our windows titled `title` at `place`, now and each time one comes on screen; the lock is held so the watch
    /// never lifts one meanwhile.
    fn lay(&self, title: &str, place: Place) -> Result<(), UiError> {
        let x = self.link.get()?;
        let mut held = lock(&self.held);
        let laid = place::lay(&x, title, &place);
        held.places.insert(title.to_owned(), place);
        laid
    }

    /// Starts the watch unless it runs; a refused start is logged and tried again at the next guard run.
    fn watch(&self) {
        if self.watching.swap(true, Ordering::AcqRel) {
            return;
        }
        let running = Arc::clone(&self.watching);
        if let Err(e) = watch::start(&self.held, &self.entries, Arc::clone(&self.clock), running) {
            self.watching.store(false, Ordering::Release);
            tracing::warn!(error = %e, "the guard's watch did not start, so a window that covers ours stays");
        }
    }
}

impl WindowGuard for X11Guard {
    fn guard_own(&self, spare: &[&str], top: Option<&str>) -> Result<usize, UiError> {
        let x = self.link.get()?;
        let seen = shown(&x, spare, top)?;
        let left = spared(&seen);
        let kept: Vec<Seen> = seen
            .into_iter()
            .zip(left)
            .filter(|(_, l)| !l)
            .map(|(s, _)| s)
            .collect();
        let (route, marks) = (route(&x), marks(&x));
        let ids: Vec<Window> = kept.iter().map(|s| s.id).collect();
        let reached = each(&ids, x.table.codes.gone, |w| {
            ops::apply(&x, w, route, &marks)
        })?;
        let kept: Vec<Seen> = kept
            .into_iter()
            .filter(|s| reached.contains(&s.id))
            .collect();
        let count = kept.len();
        let mut held = lock(&self.held);
        place::lift(&x, &kept, &held.places, route)?;
        held.guarded = kept;
        drop(held);
        self.watch();
        Ok(count)
    }

    fn shape(&self, title: &str, rects: &[Rect]) -> Result<(), UiError> {
        let x = self.link.get()?;
        titled(&x, title)?
            .into_iter()
            .try_for_each(|w| ops::shape(&x, w, rects))
    }

    fn lift_alone(&self, title: &str) -> Result<(), UiError> {
        let x = self.link.get()?;
        ops::raise(&x, &titled(&x, title)?, route(&x))
    }

    fn watch_entries(&self, title: &str) -> Result<Watched, UiError> {
        let x = self.link.get()?;
        let win = *titled(&x, title)?.last().ok_or(UiError::NoWindow)?;
        let Some(ear) = lock(&self.held).ear.clone() else {
            return Ok(Watched::Unguarded);
        };
        hear(&ear, win, EventMask::ENTER_WINDOW)?;
        self.entries.watch(win);
        Ok(Watched::Held)
    }

    fn unwatch_entries(&self, _: &str) {
        let (watched, ear) = (self.entries.unwatch(), lock(&self.held).ear.clone());
        if let Some((win, ear)) = watched.zip(ear) {
            // A window gone meanwhile has nothing left to hear.
            let _ = hear(&ear, win, EventMask::NO_EVENT);
        }
    }

    fn lay_under(&self, title: &str, under: &str) -> Result<(), UiError> {
        self.lay(title, Place::Under(under.to_owned()))
    }

    fn lay_low(&self, title: &str) -> Result<(), UiError> {
        self.lay(title, Place::Low)
    }

    fn mark_pages(&self, title: &str) -> Result<(), UiError> {
        let x = self.link.get()?;
        for win in titled(&x, title)? {
            self.entries.mark(win);
        }
        Ok(())
    }

    fn shield(&self, _: &str, on: bool) -> Result<(), UiError> {
        // X11 cannot keep a window out of another client's capture, so the caller steps it aside.
        if on {
            Err(UiError::Refused(NOT_BUILT))
        } else {
            Ok(())
        }
    }

    fn last_front(&self) -> Option<FocusToken> {
        let x = self.link.get().ok()?;
        let noted = lock(&self.held).last;
        front::last(&x, noted, self.sees_all).map(|w| FocusToken::new(u64::from(w)))
    }

    fn give_back(&self, keep: Option<&str>) {
        // On Wayland the window in front may be a native one X11 cannot see, so the guard gives none back (ADR-0074).
        if !self.sees_all {
            return;
        }
        if let Ok(x) = self.link.get() {
            let noted = lock(&self.held).last;
            front::give_back(&x, noted, keep);
        }
    }

    fn cap_lifts(&self, max: u32, window: Duration) {
        lock(&self.held).cap.set(max, window);
    }

    fn on_scale(&self, told: OnScale) {
        lock(&self.held).scaled = Some(told);
    }
}

/// Has the watch's connection `ear` hear `events` of `win`, as each X11 client picks its own.
fn hear(ear: &X, win: Window, events: EventMask) -> Result<(), UiError> {
    let mask = ChangeWindowAttributesAux::new().event_mask(events);
    ear.done(ear.conn.change_window_attributes(win, &mask))
}
