//! Our windows out of every capture while the keyboard is aside (P12, edge 16): the keyboard, its bubble and every other
//! window of ours but Snip's, all or none. One Qt shows later is shielded as it shows, and a refused shield hides ours.

use super::super::lacks::SHIELD;
use super::super::{Hub, Wake};
use super::Aside;
use crate::i18n::keys::{TRAY_WINDOWS, WINDOW_BUBBLE, WINDOW_KEYBOARD, WINDOWS};
use kx_platform::ui::UiError;

/// The aside's own windows, made before their shield, so one not found counts as refused.
const MADE: [&str; 2] = [WINDOW_KEYBOARD, WINDOW_BUBBLE];

impl Hub {
    /// The Qt thread's work at `Wake::Aside`: while aside, `make` makes the keyboard's and bubble's windows and every
    /// window of ours is kept out of captures; the first refusal hides ours, so no other is asked for that aside. Else all
    /// are let back in. True when it shielded.
    #[must_use]
    pub fn shield_aside(&self, make: &dyn Fn(&str)) -> bool {
        let (on, bare) = self.shields();
        if bare {
            return on;
        }
        for (key, title) in self.ours() {
            let own = MADE.contains(&key);
            if on && own {
                make(&title);
            }
            match self.ports.guard.shield(&title, on) {
                Ok(()) => {}
                // A window never made has nothing to let back in, and one Qt shows later is shielded as it shows.
                Err(UiError::NoWindow) if !on || !own => {}
                Err(e) => {
                    if !self.lacks(e, SHIELD) {
                        tracing::warn!(error = %e, on, "a window's capture shield did not change");
                    }
                    if on {
                        self.aside_bare(false);
                        break;
                    }
                }
            }
        }
        on
    }

    /// The Qt thread's work as Qt is about to show our window titled `title`, made but not yet on screen: while the
    /// keyboard is aside, it is kept out of every capture first, and a refused shield hides ours. Others are left alone.
    pub fn aside_window(&self, title: &str) {
        let (on, bare) = self.shields();
        if !on || bare || !self.ours().iter().any(|(_, t)| t == title) {
            return;
        }
        if let Err(e) = self.ports.guard.shield(title, true) {
            if !self.lacks(e, SHIELD) {
                tracing::warn!(error = %e, "a window shown during a capture could not be kept out of it");
            }
            self.aside_bare(true);
        }
    }

    /// Whether the keyboard is aside, and whether a shield was refused since.
    fn shields(&self) -> (bool, bool) {
        let live = self.lock();
        (live.aside.is_some(), live.aside.is_some_and(Aside::bare))
    }

    /// Every title of ours the aside shields, by key, each in the language its window speaks.
    fn ours(&self) -> Vec<(&'static str, String)> {
        let (t, tray) = (self.i18n(), self.tray_i18n());
        let kept = WINDOWS.into_iter().map(|k| (k, t.text(k)));
        kept.chain(TRAY_WINDOWS.into_iter().map(|k| (k, tray.text(k))))
            .collect()
    }

    /// Marks the aside bare, so QML hides ours; `wake` tells QML, which its own wake needs not.
    fn aside_bare(&self, wake: bool) {
        let marked = self.lock().aside.as_mut().map(|a| a.bare = true).is_some();
        if marked && wake {
            self.wake(Wake::Aside);
        }
    }
}
