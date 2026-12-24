//! The Settings window through the hub: a fake desk over the real page files, the `[ui]` owner read from the host's
//! sink, the fake clock, and the requests and wakes the hub gives.

mod about;
mod apps;
mod arrange;
mod buttons;
mod chord;
mod clickonly;
mod desk;
mod endings;
mod features;
mod fetch;
mod fit;
mod folder;
mod grown;
mod helpers;
mod look_now;
mod looks;
mod missed;
mod newer;
mod off;
mod parts;
mod place;
mod quit;
mod ranges;
mod signin;
mod slots;
mod starting;
mod task;
mod translate;
mod view;
mod waits;
mod window;
mod writes;

use crate::pages::owners;
use crate::{FakeFace, Rig};
use kx_module_api::ports::{OwnerSection, SectionState};
use kx_module_api::{HostOs, ModuleId, Mono};
use kx_platform_fake::{FakeClock, FakeOpenApps};
use kx_test_support::host::FakeHost;
use kx_ui::{Request, SettingsWake, UiSettings, settings_acts as acts};
use serde_json::Value as Json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use toml::{Table, Value};

pub use crate::rule::{Rule, sane};
pub use desk::FakeDesk;

/// The longest a test waits for a wake from another thread.
const WAIT: Duration = Duration::from_secs(10);

/// The owner named `id`, as the kernel names it; ids are leaked, as the kernel's are static.
pub fn id(name: &str) -> ModuleId {
    if name == kx_ui::ID.as_str() {
        return kx_ui::ID;
    }
    ModuleId::new(Box::leak(name.to_owned().into_boxed_str()))
}

/// Every owner with a page file, on its defaults.
pub fn real() -> Vec<OwnerSection> {
    let section = |o: crate::pages::Owner| OwnerSection {
        owner: id(&o.id),
        page: Some(Arc::new(o.page)),
        values: o.defaults.clone(),
        defaults: o.defaults,
        state: SectionState::Editable,
        offers: Arc::new(o.offers),
    };
    owners().into_iter().map(section).collect()
}

/// The hub with a fake face, the Settings window open over a fake desk, the clock and the wakes it gave.
pub struct SetRig {
    pub rig: Rig,
    pub face: Arc<FakeFace>,
    pub host: FakeHost,
    pub desk: Arc<FakeDesk>,
    pub clock: FakeClock,
    woken: Arc<AtomicUsize>,
    heard: Receiver<()>,
}

impl SetRig {
    /// The window over every real owner, checked by `sane`, on Windows.
    pub fn new() -> Self {
        Self::on(HostOs::Windows)
    }

    /// The same window on system `os`.
    pub fn on(os: HostOs) -> Self {
        let owners = real();
        let rule = sane(&owners);
        Self::built(owners, rule, os)
    }

    /// The window over `owners`, checked by `rule`, on Windows.
    pub fn over(owners: Vec<OwnerSection>, rule: Rule) -> Self {
        Self::built(owners, rule, HostOs::Windows)
    }

    /// The window over `owners`, checked by `rule`, on system `os`.
    fn built(owners: Vec<OwnerSection>, rule: Rule, os: HostOs) -> Self {
        let (rig, face, host) = Rig::with_face_on(os);
        let desk = Arc::new(FakeDesk::new(owners, rule, Arc::clone(&host.sink)));
        let clock = FakeClock::new(Mono::from_us(0));
        rig.hub
            .settings_attach(desk.clone(), Arc::new(clock.clone()));
        let woken = Arc::new(AtomicUsize::new(0));
        let (seen, (tell, heard)) = (Arc::clone(&woken), channel());
        rig.hub.set_settings_waker(Box::new(move |w| {
            if w == SettingsWake::View {
                seen.fetch_add(1, Ordering::SeqCst);
                let _ = tell.send(());
            }
        }));
        rig.hub.settings_open();
        Self {
            rig,
            face,
            host,
            desk,
            clock,
            woken,
            heard,
        }
    }

    /// The window in language `tag`, as `[ui] language` pins it.
    pub fn lang(&mut self, tag: &str) {
        let mut settings = UiSettings::from_defaults().unwrap();
        tag.clone_into(&mut settings.language);
        let handle = self.host.handle();
        self.rig.hub.attach(settings, self.face.clone(), handle);
    }

    /// The window with `[ui] page_rows` at `rows`.
    pub fn per(&mut self, rows: usize) {
        let mut settings = UiSettings::from_defaults().unwrap();
        settings.page_rows = rows;
        let handle = self.host.handle();
        self.rig.hub.attach(settings, self.face.clone(), handle);
    }

    /// The view now.
    pub fn view(&self) -> Json {
        serde_json::from_str(&self.rig.hub.settings_view()).unwrap()
    }

    /// Clicks `kind` on row `key` of `owner` with `arg`.
    pub fn act(&self, kind: &str, owner: &str, key: &str, arg: i32) -> bool {
        self.rig.hub.settings_act(kind, owner, key, arg)
    }

    /// Shows section `id`.
    pub fn go(&self, id: &str) {
        assert!(self.act(acts::SECTION, "", id, 0), "section {id}");
    }

    /// Row `key` of the page shown.
    pub fn row(&self, key: &str) -> Json {
        row_on(&self.view(), key).unwrap_or_else(|| panic!("no row {key} on {}", self.view()))
    }

    /// Goes to the page that shows row `key`, wherever it sits, the About page last, and gives it.
    pub fn find(&self, key: &str) -> Json {
        for section in kx_module_api::page::Section::ALL {
            self.go(&kx_ui::i18n::spelled(section));
            let main = self.turn_to(key);
            let advanced = || {
                let opened = self.act(acts::ADVANCED, "", "", 0);
                opened.then(|| self.turn_to(key)).flatten()
            };
            if let Some(row) = main.or_else(advanced) {
                return row;
            }
        }
        self.go("system");
        assert!(
            self.act(acts::OPEN, "kernel", "about", 0),
            "no page shows row {key}"
        );
        self.turn_to(key)
            .unwrap_or_else(|| panic!("no page shows row {key}"))
    }

    /// Turns the pages from the one shown to the one that shows row `key`, and gives it.
    fn turn_to(&self, key: &str) -> Option<Json> {
        loop {
            if let Some(row) = row_on(&self.view(), key) {
                return Some(row);
            }
            if !self.act(acts::PAGE, "", "", 1) {
                return None;
            }
        }
    }

    /// Moves the clock on by `ms`.
    pub fn pass(&self, ms: u64) {
        self.clock.advance(Duration::from_millis(ms));
    }

    /// The requests sent since the last call.
    pub fn sent(&self) -> Vec<Request> {
        self.rig.requests.try_iter().collect()
    }

    /// The view wakes since the last call.
    pub fn woken(&self) -> usize {
        self.woken.swap(0, Ordering::SeqCst)
    }

    /// Waits for the next view wake, as one from another thread comes.
    pub fn wait(&self) {
        let came = self.heard.recv_timeout(WAIT);
        assert!(came.is_ok(), "no wake came");
    }

    /// The apps open now, as the fake lists them.
    pub fn apps(&self) -> &FakeOpenApps {
        &self.rig.apps
    }
}

/// Row `key` of `view`: one of its rows, or Look now on the version's card.
fn row_on(view: &Json, key: &str) -> Option<Json> {
    let rows = view["rows"].as_array()?.iter();
    let look = std::iter::once(&view["about"]["look"]);
    rows.chain(look).find(|r| r["key"] == key).cloned()
}

/// The `[ui] apply_ms` default, the quiet before a write.
pub fn quiet() -> u64 {
    UiSettings::from_defaults().unwrap().apply_ms.into()
}

/// The table holding `key` = `value`.
pub fn one(key: &str, value: Value) -> Table {
    Table::from_iter([(key.to_owned(), value)])
}

/// The English texts, for the words a test expects.
pub fn en() -> kx_ui::I18n {
    kx_ui::I18n::new(kx_ui::find("en").unwrap(), HostOs::Windows)
}
