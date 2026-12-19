//! Whether a terminal is in front, as the focus watches over the accessibility bus last saw it. The shortcuts ask here,
//! as a terminal has keys of its own for Copy and Paste.

use crate::x11::lock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

/// What each running watch of this process last saw.
static SEEN: Seen = Seen::new();

/// True while a running watch sees a terminal in front.
pub(crate) fn terminal() -> bool {
    SEEN.any()
}

/// One watch's word on the box in front, which counts until the watch ends.
#[derive(Debug)]
pub(crate) struct Sight(Arc<AtomicBool>);

impl Sight {
    /// The word of a new watch, which saw nothing yet.
    pub(crate) fn new() -> Self {
        SEEN.sight()
    }

    /// Says whether the box in front is a terminal's.
    pub(crate) fn tell(&self, terminal: bool) {
        self.0.store(terminal, Ordering::Relaxed);
    }
}

/// The words of the watches that run.
struct Seen(Mutex<Vec<Weak<AtomicBool>>>);

impl Seen {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    fn sight(&self) -> Sight {
        let word = Arc::default();
        let mut all = lock(&self.0);
        all.retain(|w| w.strong_count() > 0);
        all.push(Arc::downgrade(&word));
        Sight(word)
    }

    fn any(&self) -> bool {
        let all = lock(&self.0);
        let mut words = all.iter().filter_map(Weak::upgrade);
        words.any(|w| w.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_counts_while_the_watch_that_sees_it_runs() {
        let seen = Seen::new();
        assert!(!seen.any());
        let (one, other) = (seen.sight(), seen.sight());
        one.tell(true);
        other.tell(false);
        assert!(seen.any());
        one.tell(false);
        assert!(!seen.any());
        one.tell(true);
        drop(one);
        assert!(!seen.any(), "an ended watch has no word");
    }
}
