//! What the module tests share: the fakes behind its three services, a host holding them, and an ear for its notices.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use kx_mod_news::{LOOK_KEY, MANIFEST, NewsModule};
use kx_module_api::ports::{
    AppVersion, Calendar, CalendarKey, Date, News, NewsKey, WebLink, WebLinkKey,
};
use kx_module_api::{
    Bus, Capability, Event, Module, ModuleCx, ModuleError, Notice, ServiceKey, Subscription,
};
use kx_platform_fake::{FakeCalendar, FakeNews, FakeWebLink, PARIS};
use kx_test_support::host::{FakeHost, Stored};
use toml::Value;

/// The longest a test waits for the module's threads; a pass takes milliseconds.
pub const WAIT: Duration = Duration::from_secs(10);
/// The version the module's copy has, and a newer one.
pub const MINE: AppVersion = AppVersion::new(1, 2, 3);
pub const NEWER: AppVersion = AppVersion::new(1, 3, 0);

/// The fakes behind the module's look and link.
#[derive(Clone)]
pub struct Fakes {
    pub news: FakeNews,
    pub web: Arc<FakeWebLink>,
}

impl Fakes {
    /// A page that names `newest`, and a link with no call.
    pub fn new(newest: AppVersion) -> Self {
        let news = FakeNews::new();
        news.set(Ok(newest));
        Self {
            news,
            web: Arc::new(FakeWebLink::new()),
        }
    }

    /// A host granting `granted` and holding the fakes, whose user answered `look`.
    pub fn host(&self, granted: &[Capability], look: &str) -> FakeHost {
        host_of(Arc::new(self.news.clone()), self.web.clone(), granted, look)
    }
}

/// `service` as the host stores it under `K`'s gate.
fn stored<K: ServiceKey>(service: Arc<K::Api>) -> (kx_module_api::ServiceId, Stored)
where
    Arc<K::Api>: Send + Sync + 'static,
{
    (K::ID, (K::CAPABILITY, Box::new(service)))
}

/// A host granting `granted` and holding `news` and `web`, whose user answered `look`.
pub fn host_of(
    news: Arc<dyn News>,
    web: Arc<dyn WebLink>,
    granted: &[Capability],
    look: &str,
) -> FakeHost {
    let mut host = FakeHost::new(&MANIFEST);
    host.granted = granted.to_vec();
    host.put(LOOK_KEY, Value::from(look));
    let day = Date::new(2026, 12, 20).unwrap();
    let calendar: Arc<dyn Calendar> = Arc::new(FakeCalendar::new(day, 9, 0, PARIS));
    host.services.extend([
        stored::<NewsKey>(news),
        stored::<WebLinkKey>(web),
        stored::<CalendarKey>(calendar),
    ]);
    host
}

/// Starts `module` on `host`.
pub fn start(module: &mut NewsModule, host: &mut FakeHost) -> Result<(), ModuleError> {
    module.start(&mut ModuleCx::new(host))
}

/// Stops `module` as the kernel does: its handlers leave the bus first.
pub fn stop(module: &mut NewsModule, host: &mut FakeHost) {
    host.held.clear();
    module.stop();
}

/// An unlimited bus on `host`, as the ui sends.
pub fn bus(host: &FakeHost) -> Bus {
    Bus::new(Arc::clone(&host.core))
}

/// Sends every `E` published on `host`'s bus to the returned channel.
pub fn hear<E: Event + Clone>(host: &FakeHost) -> (Subscription, Receiver<E>) {
    let (tx, rx) = mpsc::channel();
    let ear = bus(host).subscribe(move |e: &E| drop(tx.send(e.clone())));
    (ear.unwrap(), rx)
}

/// The key of the next notice, waited for.
pub fn next_key(notices: &Receiver<Notice>) -> &'static str {
    notices.recv_timeout(WAIT).unwrap().key
}
