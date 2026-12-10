//! The pointer overlay's state: the mouse modes, the scroll pad's way, the last pointer point, the hold ring and its
//! burst, which QML reads as one JSON under the `[ui]` `hold_ring` and `mode_badge` switches. A bus call only stores
//! and wakes, at most one `Wake::Assist` waits for QML's read, and nothing here logs.

use super::unread::Unread;
use super::{Hub, Wake, json};
use crate::geom::screen_near;
use crate::settings::UiSettings;
use kx_module_api::ports::{AssistChanged, AssistNote, Dir, GrabState, Point, Rect, ScrollChanged};
use kx_platform::ui::SysLook;
use serde::Serialize;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A hold's ring: where the press began, when the ring shows and how long its waves run, in ms.
#[derive(Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Ring {
    x: i32,
    y: i32,
    after_ms: u32,
    wave_ms: u32,
    seq: u64,
}

/// A fired hold's burst, where it right-clicked.
#[derive(Copy, Clone, PartialEq, Eq, Serialize)]
struct Burst {
    x: i32,
    y: i32,
    seq: u64,
}

/// Where Grab stands, as QML reads it.
#[derive(Copy, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Grab {
    #[default]
    Off,
    Armed,
    Carrying,
}

impl From<GrabState> for Grab {
    fn from(g: GrabState) -> Self {
        match g {
            GrabState::Off => Self::Off,
            GrabState::Armed => Self::Armed,
            GrabState::Carrying => Self::Carrying,
        }
    }
}

/// The mode the overlay shows, by its side key's id.
#[derive(Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Active {
    Rclick,
    Grab,
}

/// The badge's scroll part, which QML reads as `scroll`.
#[derive(Copy, Clone, PartialEq, Eq, Serialize)]
struct Scrolling {
    /// The way the pad scrolls: `up`, `down`, `left` or `right`.
    dir: Dir,
    /// It scrolls at the fast speed.
    fast: bool,
}

/// What the overlay shows; `seq` grows on each change.
#[derive(Copy, Clone, Default, PartialEq, Eq, Serialize)]
struct Shown {
    live: bool,
    rclick: bool,
    grab: Grab,
    /// The pad's way while it scrolls, which shows only while the mouse module runs, as it sends the moves.
    #[serde(skip)]
    scrolling: Option<Scrolling>,
    point: Option<Point>,
    ring: Option<Ring>,
    burst: Option<Burst>,
    seq: u64,
}

impl Shown {
    /// The mode the overlay shows: Grab while it is on, else Right-click; none while the mouse module is not running.
    fn active(&self) -> Option<Active> {
        if !self.live {
            None
        } else if self.grab != Grab::Off {
            Some(Active::Grab)
        } else {
            self.rclick.then_some(Active::Rclick)
        }
    }

    /// The scroll part the badge shows: the pad's way while it scrolls and the mouse module runs.
    fn scroll(&self) -> Option<Scrolling> {
        self.scrolling.filter(|_| self.live)
    }

    /// True while no mode or scroll part shows, so nothing does.
    fn idle(&self) -> bool {
        self.active().is_none() && self.scroll().is_none()
    }

    /// Forgets what no longer shows: the ring and burst go with the modes, the point once nothing shows.
    fn settle(&mut self) {
        if self.active().is_none() {
            (self.ring, self.burst) = (None, None);
        }
        if self.idle() {
            self.point = None;
        }
    }
}

/// The state as QML reads it, with the mode and scroll part it shows, whether the badge may show, the pointer's size,
/// Windows' default size, which the badge's offsets suit, and the work area nearest the point, which the badge stays
/// inside.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct View {
    #[serde(flatten)]
    shown: Shown,
    mode: Option<Active>,
    scroll: Option<Scrolling>,
    /// `[ui] mode_badge`: off, the badge never shows, and the ring follows its own switch.
    badge: bool,
    pointer_px: u32,
    pointer_base: u32,
    area: Option<Rect>,
}

/// The overlay's state, and whether a wake waits for QML to read it.
#[derive(Default)]
pub(super) struct Assist {
    shown: Mutex<Shown>,
    unread: Unread,
}

impl Assist {
    fn lock(&self) -> MutexGuard<'_, Shown> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Hub {
    /// The overlay's state as JSON for QML, which lets the next change wake again; it holds points, so never log it.
    /// The one gate of `[ui] hold_ring` and `mode_badge`: with the ring off it carries no ring and no burst.
    #[must_use]
    pub fn assist_json(&self) -> String {
        self.assist.unread.read();
        let mut shown = *self.assist.lock();
        let (pointer_px, ring, badge) = {
            let live = self.lock();
            let s = &live.settings;
            (live.sys.pointer_px, s.hold_ring, s.mode_badge)
        };
        if !ring {
            (shown.ring, shown.burst) = (None, None);
        }
        let area = shown.point.and_then(|at| {
            let screens = self.ports.screens.work_areas();
            screen_near(at, &screens).map(|s| s.rect)
        });
        json(&View {
            shown,
            mode: shown.active(),
            scroll: shown.scroll(),
            badge,
            pointer_px,
            pointer_base: SysLook::POINTER_PX,
            area,
        })
    }

    /// Takes the mouse module's state; with no mode on the ring and burst go, and with nothing shown the point too.
    pub(super) fn assist_changed(&self, now: AssistChanged) {
        self.change(|s, _| {
            (s.live, s.rclick, s.grab) = (now.live, now.rclick, now.grab.into());
            s.settle();
        });
    }

    /// Takes the scroll module's state for the badge's scroll part; once nothing shows, the point goes.
    pub(super) fn badge_scrolled(&self, now: ScrollChanged) {
        let scrolling = match now.dir {
            Some(dir) if now.live => Some(Scrolling {
                dir,
                fast: now.fast,
            }),
            _ => None,
        };
        self.change(|s, _| {
            s.scrolling = scrolling;
            s.settle();
        });
    }

    /// Keeps the pointer's point while a mode or the scroll part shows.
    pub(super) fn pointer_moved(&self, at: Point) {
        self.change(|s, _| {
            if !s.idle() {
                s.point = Some(at);
            }
        });
    }

    /// Follows a hold while a mode is on: its start rings for the time left after the ring shows, its fire bursts in
    /// place of the ring, and its end or a cancelled carry clears the ring.
    pub(super) fn assist_note(&self, note: &AssistNote) {
        self.change(|s, seq| match *note {
            _ if s.active().is_none() => {}
            AssistNote::HoldStart {
                at,
                ring_after_ms,
                hold_ms,
            } => {
                let wave_ms = hold_ms.saturating_sub(ring_after_ms);
                let (x, y, after_ms) = (at.x, at.y, ring_after_ms);
                s.ring = Some(Ring {
                    x,
                    y,
                    after_ms,
                    wave_ms,
                    seq,
                });
            }
            AssistNote::Fired { at } => {
                s.ring = None;
                s.burst = Some(Burst {
                    x: at.x,
                    y: at.y,
                    seq,
                });
            }
            AssistNote::HoldEnd | AssistNote::Cancelled => s.ring = None,
            AssistNote::Picked { .. } | AssistNote::Dropped { .. } => {}
        });
    }

    /// The pointer's size changed: the overlay reads its state again.
    pub(super) fn pointer_sized(&self) {
        self.assist.lock().seq += 1;
        self.nudge();
    }

    /// A new `hold_ring` or `mode_badge` from `before` to `now` wakes the overlay at once; a new ring switch also
    /// forgets the ring and burst, so they show again only from the next hold.
    pub(super) fn effects_changed(&self, before: &UiSettings, now: &UiSettings) {
        let ring = before.hold_ring != now.hold_ring;
        if !ring && before.mode_badge == now.mode_badge {
            return;
        }
        {
            let mut s = self.assist.lock();
            if ring {
                (s.ring, s.burst) = (None, None);
            }
            s.seq += 1;
        }
        self.nudge();
    }

    /// Hands a new waker the overlay wake still waiting for a read, as the last waker's QML may never have read it.
    pub(super) fn rewake_assist(&self) {
        if self.assist.unread.waits() {
            self.wake(Wake::Assist);
        }
    }

    /// Applies `f`, which gets the seq a change takes; a change keeps that seq and wakes QML.
    fn change(&self, f: impl FnOnce(&mut Shown, u64)) {
        let changed = {
            let mut s = self.assist.lock();
            let (before, seq) = (*s, s.seq + 1);
            f(&mut s, seq);
            let changed = *s != before;
            if changed {
                s.seq = seq;
            }
            changed
        };
        if changed {
            self.nudge();
        }
    }

    /// Wakes QML for the overlay unless a wake already waits for its read.
    fn nudge(&self) {
        if self.assist.unread.arm() {
            self.wake(Wake::Assist);
        }
    }
}
