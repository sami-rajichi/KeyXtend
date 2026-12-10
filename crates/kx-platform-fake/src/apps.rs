//! A fake of the open-apps port: the list the test sets, as the system would list it, held until the test releases it
//! when it asks so.

use crate::{lock, wait_for};
use kx_platform::ui::{AppsAsk, OpenApp, OpenApps};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// The longest a held ask waits for its release, so a test that forgets one never hangs a thread for good.
const HOLD_MOST: Duration = Duration::from_secs(10);

/// Open apps that answer the list the test set, at most the rows asked for, and keep each ask and the thread it came
/// on; while held, an ask waits for the release.
#[derive(Debug, Default)]
pub struct FakeOpenApps {
    apps: Mutex<Vec<OpenApp>>,
    asks: Mutex<Vec<AppsAsk>>,
    threads: Mutex<Vec<Option<String>>>,
    held: Mutex<bool>,
    freed: Condvar,
}

impl FakeOpenApps {
    /// Open apps that list `apps`, in that order.
    #[must_use]
    pub fn new(apps: Vec<OpenApp>) -> Self {
        Self {
            apps: Mutex::new(apps),
            ..Self::default()
        }
    }

    /// Replaces the list, as when an app opens or closes.
    pub fn set(&self, apps: Vec<OpenApp>) {
        *lock(&self.apps) = apps;
    }

    /// Each ask, oldest first.
    #[must_use]
    pub fn asks(&self) -> Vec<AppsAsk> {
        lock(&self.asks).clone()
    }

    /// The name of the thread each ask came on, oldest first.
    #[must_use]
    pub fn threads(&self) -> Vec<Option<String>> {
        lock(&self.threads).clone()
    }

    /// Holds later asks until `release`, as apps slow to answer would.
    pub fn hold(&self) {
        *lock(&self.held) = true;
    }

    /// Lets every held ask answer with the list set by then.
    pub fn release(&self) {
        *lock(&self.held) = false;
        self.freed.notify_all();
    }
}

impl OpenApps for FakeOpenApps {
    /// The icons stay as the test set them, whatever side is asked, and nothing waits but a hold.
    fn list(&self, ask: AppsAsk) -> Vec<OpenApp> {
        lock(&self.asks).push(ask);
        let name = std::thread::current().name().map(str::to_owned);
        lock(&self.threads).push(name);
        wait_for(&self.held, &self.freed, HOLD_MOST, |held| !*held);
        lock(&self.apps).iter().take(ask.most).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::Redacted;
    use std::sync::Arc;

    fn app(id: &str) -> OpenApp {
        OpenApp {
            id: id.into(),
            title: Redacted::new(format!("{id} window")),
            icon: None,
        }
    }

    /// An ask for at most `most` rows, at sample icon sizes and waits.
    fn ask(most: usize) -> AppsAsk {
        AppsAsk {
            most,
            icon_px: 48,
            icon_wait: Duration::from_millis(50),
            list_wait: Duration::from_millis(500),
        }
    }

    /// Rows the tests ask for.
    const MOST: usize = 40;

    #[test]
    fn the_list_is_the_one_the_test_set_in_order_and_each_ask_is_kept() {
        let fake = FakeOpenApps::new(vec![app("scrcpy.exe"), app("notepad.exe")]);
        assert_eq!(
            fake.list(ask(MOST)),
            [app("scrcpy.exe"), app("notepad.exe")]
        );
        fake.set(vec![app("game.exe")]);
        assert_eq!(fake.list(ask(MOST)), [app("game.exe")]);
        assert_eq!(fake.asks(), [ask(MOST); 2]);
    }

    #[test]
    fn the_list_stops_at_the_rows_asked_for() {
        let fake = FakeOpenApps::new(vec![app("a.exe"), app("b.exe")]);
        assert_eq!(fake.list(ask(1)), [app("a.exe")]);
        assert!(fake.list(ask(0)).is_empty());
    }

    #[test]
    fn no_app_open_lists_nothing() {
        assert!(FakeOpenApps::default().list(ask(MOST)).is_empty());
    }

    #[test]
    fn a_held_ask_answers_once_released_with_the_list_then_and_names_its_thread() {
        let fake = Arc::new(FakeOpenApps::new(vec![app("a.exe")]));
        fake.hold();
        let asking = Arc::clone(&fake);
        let named = std::thread::Builder::new().name("asker".into());
        let asked = named.spawn(move || asking.list(ask(MOST))).unwrap();
        fake.set(vec![app("b.exe")]);
        fake.release();
        assert_eq!(asked.join().unwrap(), [app("b.exe")]);
        assert_eq!(fake.threads(), [Some("asker".to_owned())]);
    }
}
