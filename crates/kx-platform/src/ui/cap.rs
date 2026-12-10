//! The cap on the guard's lift-backs (ADR-0064): past `max` lifts within one window of time the guard pauses for one
//! window and logs once, so a program that keeps dropping our window cannot hold the guard in a loop.

use kx_module_api::Mono;
use std::collections::VecDeque;
use std::time::Duration;

/// The guard's lift-backs, counted on the time each caller passes; every lift passes until a limit is set.
#[derive(Clone, Debug, Default)]
pub struct LiftCap {
    /// The most lifts within one window, at least one, and that window.
    limit: Option<(u32, Duration)>,
    /// The lifts since the last pause, oldest first.
    lifts: VecDeque<Mono>,
    /// When the running pause began.
    paused: Option<Mono>,
}

/// Why a lift-back waits: the time left in the pause, so the guard can lift the window back as it ends.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Pause {
    /// How long until the guard lifts again.
    pub left: Duration,
    /// The cap as (lifts, window) when this refusal started the pause; `None` inside one already running.
    pub reached: Option<(u32, Duration)>,
}

impl Pause {
    /// Logs one warning, naming only the cap, when this refusal started the pause; call it with no lock held.
    pub fn warn(&self) {
        if let Some((max, window)) = self.reached {
            let window_s = window.as_secs();
            tracing::warn!(
                max,
                window_s,
                "the guard reached its lift-back cap and pauses"
            );
        }
    }
}

impl LiftCap {
    /// A cap with no limit yet, as a static starts.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            limit: None,
            lifts: VecDeque::new(),
            paused: None,
        }
    }

    /// Allows at most `max` lifts, and never fewer than one, within any `window` from the next lift on; the lifts and
    /// a pause so far still count.
    pub fn set(&mut self, max: u32, window: Duration) {
        self.limit = Some((max.max(1), window));
    }

    /// Lets the guard lift a window back at `now`, which then counts. The lift past the limit starts a pause of one
    /// window, and a lift in it waits.
    ///
    /// # Errors
    /// `Pause`, with the time left, while the guard waits.
    pub fn allow(&mut self, now: Mono) -> Result<(), Pause> {
        let Some((max, window)) = self.limit else {
            return Ok(());
        };
        let left = |at: Mono| window.saturating_sub(now.saturating_since(at));
        if let Some(left) = self.paused.map(left).filter(|l| !l.is_zero()) {
            return Err(Pause {
                left,
                reached: None,
            });
        }
        self.paused = None;
        self.lifts.retain(|&at| !left(at).is_zero());
        if self.lifts.len() < usize::try_from(max).unwrap_or(usize::MAX) {
            self.lifts.push_back(now);
            return Ok(());
        }
        self.lifts.clear();
        self.paused = Some(now);
        let reached = Some((max, window));
        Err(Pause {
            left: window,
            reached,
        })
    }
}
