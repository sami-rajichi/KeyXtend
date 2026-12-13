//! The X11 window guard for every Qt window under the `xcb` platform, natively or through Xwayland. It keeps Qt's
//! utility type and changes only states, hints and protocols, for the reasons ADR-0074 gives.

use super::conn::{Link, lock};
use super::front;
use super::ops::{self, marks, route, shown, titled};
use super::order::{Seen, each, raise_order, spared};
use super::watch::{self, Held};
use crate::session::Server;
use kx_module_api::Clock;
use kx_module_api::ports::Rect;
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::{FocusToken, UiError, Watched, WindowGuard};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use x11rb::protocol::xproto::{StackMode, Window};

/// The X11 window guard: one connection for the UI thread's calls, and a watch on its own connection.
pub struct X11Guard {
    link: Link,
    held: Arc<Mutex<Held>>,
    clock: Arc<dyn Clock>,
    /// True while the watch runs.
    watching: Arc<AtomicBool>,
    /// True on X11, where the guard sees every window's focus; on Wayland it guesses none and gives none back.
    sees_all: bool,
}

impl X11Guard {
    /// A guard for a session on `server` that connects at its first call and times its lift-backs on `clock`.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>, server: Server) -> Self {
        Self {
            link: Link::default(),
            held: Arc::default(),
            clock,
            watching: Arc::default(),
            sees_all: server == Server::X11,
        }
    }

    /// Starts the watch unless it runs; a refused start is logged and tried again at the next guard run.
    fn watch(&self) {
        if self.watching.swap(true, Ordering::AcqRel) {
            return;
        }
        let running = Arc::clone(&self.watching);
        if let Err(e) = watch::start(&self.held, Arc::clone(&self.clock), running) {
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
        ops::raise(&x, &raise_order(&kept), route)?;
        let count = kept.len();
        lock(&self.held).guarded = kept;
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

    fn watch_entries(&self, _: &str) -> Result<Watched, UiError> {
        Err(UiError::Refused(NOT_BUILT))
    }

    fn unwatch_entries(&self, _: &str) {}

    fn lay_under(&self, title: &str, under: &str) -> Result<(), UiError> {
        let x = self.link.get()?;
        let above = *titled(&x, under)?.last().ok_or(UiError::NoWindow)?;
        let route = route(&x);
        let below = |w| ops::restack(&x, w, Some(above), StackMode::BELOW, route);
        titled(&x, title)?.into_iter().try_for_each(below)
    }

    fn lay_low(&self, _: &str) -> Result<(), UiError> {
        Err(UiError::Refused(NOT_BUILT))
    }

    fn mark_pages(&self, _: &str) -> Result<(), UiError> {
        Err(UiError::Refused(NOT_BUILT))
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
}
