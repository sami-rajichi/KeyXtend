//! Where the pointer came onto the keyboard, and which of our windows pages, as the window guard notes them for the
//! scroll target (ADR-0029). One copy is shared by both, and it forgets the place when the scroll module stops.

use super::TABLE;
use kx_module_api::Redacted;
use kx_module_api::ports::{Point, Rect};
use std::fmt;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// An entry: where the pointer came in, and the keyboard's box then. Its `Debug` hides both.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    pub at: Point,
    pub keyboard: Rect,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("at", &Redacted::new(self.at))
            .field("keyboard", &Redacted::new(self.keyboard))
            .finish()
    }
}

/// What the guard and the scroll target share.
#[derive(Debug, Default)]
pub struct Entries(Mutex<State>);

/// The kept entry, the window watched for it, the place our last trip came back to, and our windows that page.
#[derive(Debug, Default)]
struct State {
    watched: Option<u32>,
    last: Option<Entry>,
    back: Option<Redacted<Point>>,
    pages: Vec<u32>,
}

impl Entries {
    /// Watches window `win` for entries.
    pub(crate) fn watch(&self, win: u32) {
        self.state().watched = Some(win);
    }

    /// Stops the watch and forgets the place; the window it watched, if any.
    pub(crate) fn unwatch(&self) -> Option<u32> {
        let mut s = self.state();
        (s.last, s.back) = (None, None);
        s.watched.take()
    }

    /// Notes that the pointer entered `win`. One of another window counts for nothing, as does one within the table's
    /// `back_px` of the place our own trip came back to.
    pub(crate) fn entered(&self, win: u32, entry: Entry) {
        let near = TABLE.as_ref().map_or(0, |t| t.wheel.back_px);
        let mut s = self.state();
        let close = |b: &Redacted<Point>| {
            let b = b.expose();
            b.x.abs_diff(entry.at.x).max(b.y.abs_diff(entry.at.y)) <= near.unsigned_abs()
        };
        if s.watched == Some(win) && !s.back.as_ref().is_some_and(close) {
            (s.last, s.back) = (Some(entry), None);
        }
    }

    /// Notes where our trip brings the pointer back to, before it goes.
    pub(crate) fn back(&self, at: Point) {
        self.state().back = Some(Redacted::new(at));
    }

    /// The last entry kept.
    pub(crate) fn last(&self) -> Option<Entry> {
        self.state().last
    }

    /// Marks window `win` as one of ours that pages.
    pub(crate) fn mark(&self, win: u32) {
        let mut s = self.state();
        if !s.pages.contains(&win) {
            s.pages.push(win);
        }
    }

    /// The newest of our windows that page for which `shown` holds; the others are forgotten, as each opens marked.
    pub(crate) fn paging(&self, shown: impl Fn(u32) -> bool) -> Option<u32> {
        let mut s = self.state();
        s.pages.retain(|&w| shown(w));
        s.pages.last().copied()
    }

    /// The state, whole even if a holder panicked, as each change is one step.
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(x: i32, y: i32) -> Entry {
        let keyboard = Rect {
            x: 100,
            y: 700,
            w: 900,
            h: 300,
        };
        Entry {
            at: Point { x, y },
            keyboard,
        }
    }

    #[test]
    fn only_the_watched_window_s_entries_are_kept_until_the_watch_ends() {
        let e = Entries::default();
        e.entered(1, entry(300, 700));
        assert_eq!(e.last(), None, "nothing is watched");
        e.watch(1);
        e.entered(2, entry(300, 700));
        assert_eq!(e.last(), None, "another window");
        e.entered(1, entry(300, 700));
        e.entered(1, entry(400, 701));
        assert_eq!(e.last(), Some(entry(400, 701)), "the newest");
        assert_eq!(e.unwatch(), Some(1));
        assert_eq!((e.last(), e.unwatch()), (None, None));
    }

    #[test]
    fn coming_back_from_our_own_trip_is_no_entry() {
        let e = Entries::default();
        e.watch(1);
        e.entered(1, entry(300, 700));
        e.back(Point { x: 500, y: 850 });
        e.entered(1, entry(501, 848));
        assert_eq!(e.last(), Some(entry(300, 700)), "the trip's own way back");
        e.entered(1, entry(503, 850));
        assert_eq!(e.last(), Some(entry(503, 850)), "the user's");
    }

    #[test]
    fn the_newest_marked_window_that_still_shows_pages() {
        let e = Entries::default();
        assert_eq!(e.paging(|_| true), None);
        for w in [5, 6, 5] {
            e.mark(w);
        }
        assert_eq!(e.paging(|_| true), Some(6));
        assert_eq!(e.paging(|w| w == 5), Some(5));
        assert_eq!(e.paging(|_| true), Some(5), "one that went is forgotten");
    }

    #[test]
    fn no_place_shows_in_debug() {
        let e = Entries::default();
        e.watch(1);
        e.entered(1, entry(812, 913));
        e.back(Point { x: 814, y: 915 });
        let shown = format!("{e:?}");
        for number in ["812", "913", "814", "915", "700", "900"] {
            assert!(!shown.contains(number), "{shown}");
        }
    }
}
