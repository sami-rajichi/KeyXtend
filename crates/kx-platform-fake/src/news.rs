//! A fake new-version look: each look is kept and answered with what the test set, or held until the test lets it go,
//! as a slow page would; with nothing set it finds no connection.

use crate::{lock, wait_for};
use kx_module_api::ports::{AppVersion, News, NewsAsk, NewsError};
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// What a look gives.
type Answer = Result<AppVersion, NewsError>;

/// The looks so far, and what the test set for them.
#[derive(Debug, Default)]
struct State {
    /// The answers of the next looks, in order.
    next: VecDeque<Answer>,
    /// The answer once `next` is empty.
    usual: Option<Answer>,
    asked: Vec<NewsAsk>,
    /// Looks that gave their answer.
    left: usize,
    held: bool,
}

/// A new-version look shared by its clones.
#[derive(Clone, Debug, Default)]
pub struct FakeNews {
    state: Arc<Mutex<State>>,
    changed: Arc<Condvar>,
}

impl FakeNews {
    /// A look that finds no connection until the test sets an answer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives `answer` to every look with none queued.
    pub fn set(&self, answer: Answer) {
        lock(&self.state).usual = Some(answer);
    }

    /// Queues `answer` for one look.
    pub fn queue(&self, answer: Answer) {
        lock(&self.state).next.push_back(answer);
    }

    /// Every look so far, in order.
    #[must_use]
    pub fn asked(&self) -> Vec<NewsAsk> {
        lock(&self.state).asked.clone()
    }

    /// Holds looks after they are kept, until called with false.
    pub fn hold(&self, on: bool) {
        lock(&self.state).held = on;
        self.changed.notify_all();
    }

    /// Waits up to `within` until `n` looks were asked, so a test never sleeps; true when they were.
    #[must_use]
    pub fn wait_asked(&self, n: usize, within: Duration) -> bool {
        wait_for(&self.state, &self.changed, within, |s| s.asked.len() >= n)
    }

    /// Waits up to `within` until `n` looks gave their answer; true when they did.
    #[must_use]
    pub fn wait_left(&self, n: usize, within: Duration) -> bool {
        wait_for(&self.state, &self.changed, within, |s| s.left >= n)
    }
}

impl News for FakeNews {
    fn look(&self, ask: &NewsAsk) -> Answer {
        let mut state = lock(&self.state);
        state.asked.push(ask.clone());
        let answer = state.next.pop_front().or(state.usual);
        self.changed.notify_all();
        let released = self.changed.wait_while(state, |s| s.held);
        released.unwrap_or_else(PoisonError::into_inner).left += 1;
        self.changed.notify_all();
        ask.check()?;
        answer.unwrap_or(Err(NewsError::Net))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::HttpsUrl;

    /// How long a test waits for another thread's call.
    const WAIT: Duration = Duration::from_secs(5);

    fn ask() -> NewsAsk {
        NewsAsk {
            address: HttpsUrl::new("https://news.example/newest.json").unwrap(),
            max_bytes: *NewsAsk::MAX_BYTES.start(),
            wait_s: *NewsAsk::WAIT_S.start(),
            job_mb: *NewsAsk::JOB_MB.start(),
        }
    }

    #[test]
    fn looks_take_the_queued_answers_then_the_usual_one() {
        let (news, version) = (FakeNews::new(), AppVersion::new(1, 0, 0));
        assert_eq!(news.look(&ask()), Err(NewsError::Net), "offline at first");
        news.set(Ok(version));
        news.queue(Err(NewsError::Server));
        assert_eq!(news.look(&ask()), Err(NewsError::Server));
        assert_eq!(news.look(&ask()), Ok(version));
        let bad = NewsAsk { wait_s: 0, ..ask() };
        assert_eq!(news.look(&bad), Err(NewsError::Range("wait_s")));
        assert_eq!(news.asked(), [ask(), ask(), ask(), bad]);
    }

    #[test]
    fn a_held_look_answers_once_it_is_let_go() {
        let news = FakeNews::new();
        news.hold(true);
        let slow = news.clone();
        let look = std::thread::spawn(move || slow.look(&ask()));
        assert!(news.wait_asked(1, WAIT));
        assert_eq!(lock(&news.state).left, 0);
        news.hold(false);
        assert!(news.wait_left(1, WAIT));
        assert_eq!(look.join().unwrap(), Err(NewsError::Net));
    }
}
