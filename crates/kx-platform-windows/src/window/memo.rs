//! The last front window's memory (ADR-0064): the noted window, and the walk that found none so the layout reader's
//! frequent asks do not walk every window again. Pure over raw handles, so it is tested everywhere.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::last::pick;

/// The windows a walk ran under, as raw handles; 0 for none.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    /// The window in front.
    pub(crate) front: usize,
    /// The noted window.
    pub(crate) noted: usize,
}

/// The noted window and the last walk that found none, shared by every ask.
#[derive(Debug)]
pub(crate) struct Memo {
    /// The last front window the user could type in that is not ours; 0 for none.
    noted: AtomicUsize,
    /// What the last walk that found none ran under; `None` once a walk found one.
    empty: Mutex<Option<Seen>>,
}

impl Memo {
    /// A memory with nothing noted.
    pub(crate) const fn new() -> Self {
        Self {
            noted: AtomicUsize::new(0),
            empty: Mutex::new(None),
        }
    }

    /// Notes `window`, another app's window the user can type in that came to the front.
    pub(crate) fn note(&self, window: usize) {
        self.noted.store(window, Ordering::Release);
    }

    /// The last front window that is not ours: `front` while the user can type in it, else the noted one, else the
    /// first such window of `windows`, front first. That walk is skipped when one found none under the same windows.
    pub(crate) fn last(
        &self,
        front: usize,
        typable: impl Fn(usize) -> bool,
        windows: impl FnOnce() -> Vec<usize>,
    ) -> Option<usize> {
        self.look(front, typable, windows, false)
    }

    /// The same, but it walks even when the last walk found none, as a give-back asks once per click and a window may
    /// have come up behind without coming to the front.
    pub(crate) fn fresh(
        &self,
        front: usize,
        typable: impl Fn(usize) -> bool,
        windows: impl FnOnce() -> Vec<usize>,
    ) -> Option<usize> {
        self.look(front, typable, windows, true)
    }

    fn look(
        &self,
        front: usize,
        typable: impl Fn(usize) -> bool,
        windows: impl FnOnce() -> Vec<usize>,
        fresh: bool,
    ) -> Option<usize> {
        let now = Seen {
            front,
            noted: self.noted.load(Ordering::Acquire),
        };
        let walked = Cell::new(false);
        let next = || {
            walked.set(fresh || walks(now, *self.empty()));
            if walked.get() { windows() } else { Vec::new() }
        };
        let found = pick(given(now.front), given(now.noted), typable, next);
        if walked.get() {
            let empty = settle(&self.noted, now, found);
            *self.empty() = empty;
        }
        found
    }

    /// The last walk that found none; a panic elsewhere never loses it.
    fn empty(&self) -> MutexGuard<'_, Option<Seen>> {
        self.empty.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `window` when it is one; `None` for 0.
fn given(window: usize) -> Option<usize> {
    (window != 0).then_some(window)
}

/// True when a walk may find a window: none is in front to tell by, or no walk found none under the same front and
/// noted windows (`empty`). A new note or another front window may bring a window the last walk did not see.
pub(crate) fn walks(now: Seen, empty: Option<Seen>) -> bool {
    now.front == 0 || empty != Some(now)
}

/// After a walk under `now`: notes the `found` window unless another was noted meanwhile, which wins. Gives the memo
/// to keep: `now` when none was found, else none.
pub(crate) fn settle(noted: &AtomicUsize, now: Seen, found: Option<usize>) -> Option<Seen> {
    let Some(found) = found else {
        return Some(now);
    };
    let _ = noted.compare_exchange(now.noted, found, Ordering::AcqRel, Ordering::Relaxed);
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// Our Settings window and two apps, as raw handles.
    const SETTINGS: usize = 1;
    const MAIL: usize = 2;
    const NOTES: usize = 3;

    /// A desk of `open` app windows the user can type in, behind Settings, that counts its walks.
    #[derive(Default)]
    struct Desk {
        open: RefCell<Vec<usize>>,
        walks: Cell<u32>,
    }

    impl Desk {
        /// The last front window `memo` answers with `front` in front.
        fn ask(&self, memo: &Memo, front: usize) -> Option<usize> {
            self.asked(memo, front, false)
        }

        /// The same, asked afresh as a give-back asks.
        fn fresh(&self, memo: &Memo, front: usize) -> Option<usize> {
            self.asked(memo, front, true)
        }

        fn asked(&self, memo: &Memo, front: usize, fresh: bool) -> Option<usize> {
            let open = self.open.borrow().clone();
            let windows = || {
                self.walks.set(self.walks.get() + 1);
                [vec![SETTINGS], open.clone()].concat()
            };
            let typable = |w| open.contains(&w);
            if fresh {
                memo.fresh(front, typable, windows)
            } else {
                memo.last(front, typable, windows)
            }
        }
    }

    #[test]
    fn a_fresh_ask_walks_even_after_a_walk_found_none_under_the_same_windows() {
        let (memo, desk) = (Memo::new(), Desk::default());
        assert_eq!(desk.ask(&memo, SETTINGS), None, "Settings opened, no app");
        desk.open.replace(vec![NOTES]);
        assert_eq!(
            desk.ask(&memo, SETTINGS),
            None,
            "an app that came up behind is not seen"
        );
        assert_eq!(desk.fresh(&memo, SETTINGS), Some(NOTES), "Close walks");
        assert_eq!(desk.walks.get(), 2);
        assert_eq!(desk.ask(&memo, SETTINGS), Some(NOTES), "and noted it");
    }

    #[test]
    fn a_walk_that_found_none_is_done_again_once_another_window_was_noted() {
        let (memo, desk) = (Memo::new(), Desk::default());
        assert_eq!(desk.ask(&memo, SETTINGS), None, "Settings opened, no app");
        assert_eq!(desk.ask(&memo, SETTINGS), None);
        assert_eq!(desk.walks.get(), 1, "the poll does not walk again");
        desk.open.replace(vec![MAIL, NOTES]);
        memo.note(NOTES);
        memo.note(MAIL);
        assert_eq!(desk.ask(&memo, MAIL), Some(MAIL));
        assert_eq!(desk.ask(&memo, SETTINGS), Some(MAIL), "back to Settings");
        desk.open.replace(vec![NOTES]);
        assert_eq!(desk.ask(&memo, SETTINGS), Some(NOTES), "Mail closed");
        assert_eq!(desk.walks.get(), 2);
        assert_eq!(memo.noted.load(Ordering::Relaxed), NOTES, "and noted");
    }

    #[test]
    fn a_walk_runs_unless_one_found_none_under_the_same_front_and_noted_windows() {
        let empty = Seen {
            front: SETTINGS,
            noted: MAIL,
        };
        assert!(walks(empty, None), "no walk found none yet");
        assert!(!walks(empty, Some(empty)), "the same windows");
        let front = Seen {
            front: NOTES,
            ..empty
        };
        assert!(walks(front, Some(empty)), "another front window");
        let noted = Seen {
            noted: NOTES,
            ..empty
        };
        assert!(walks(noted, Some(empty)), "another noted window");
        let none = Seen { front: 0, ..empty };
        assert!(walks(none, Some(none)), "no front window to tell by");
    }

    /// What a walk saw with Settings in front and `noted` noted.
    fn saw(noted: usize) -> Seen {
        Seen {
            front: SETTINGS,
            noted,
        }
    }

    #[test]
    fn a_found_window_is_noted_and_clears_the_memo() {
        let noted = AtomicUsize::new(MAIL);
        assert_eq!(settle(&noted, saw(MAIL), Some(NOTES)), None);
        assert_eq!(noted.load(Ordering::Relaxed), NOTES);
    }

    #[test]
    fn a_window_noted_during_the_walk_wins_over_the_one_it_found() {
        let noted = AtomicUsize::new(MAIL);
        assert_eq!(settle(&noted, saw(0), Some(NOTES)), None);
        assert_eq!(noted.load(Ordering::Relaxed), MAIL);
    }

    #[test]
    fn a_walk_that_found_none_keeps_what_it_saw_and_notes_nothing() {
        let noted = AtomicUsize::new(MAIL);
        assert_eq!(settle(&noted, saw(MAIL), None), Some(saw(MAIL)));
        assert_eq!(noted.load(Ordering::Relaxed), MAIL);
    }
}
