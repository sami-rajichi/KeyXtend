//! A rig for the actor: the fake host's bus and settings, the fake look, link, clock and calendar, and every notice it
//! raised. Jobs run in place, or wait while held, so no test needs a thread or a sleep.

use std::cell::RefCell;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kx_module_api::ports::{AppVersion, Calendar, Date, Looking};
use kx_module_api::{Bus, MS_PER_S, ModuleCx, Mono, Notice, NoticeAnswered, Subscription};
use kx_platform_fake::{FakeCalendar, FakeClock, FakeNews, FakeWebLink, PARIS};
use kx_test_support::host::FakeHost;
use toml::Value;

use super::super::{Actor, Job, Msg, Ports, Said, Spawn};
use crate::MANIFEST;
use crate::settings::{LOOK_KEY, NewsSettings};
use crate::table::Table;

/// The version the rig's copy has.
pub(super) const MINE: AppVersion = AppVersion::new(1, 2, 3);
/// A newer one, and one newer still.
pub(super) const NEWER: AppVersion = AppVersion::new(1, 3, 0);
pub(super) const NEWEST: AppVersion = AppVersion::new(2, 0, 0);
/// When the rig's clock starts.
const START: Mono = Mono::from_us(1_000);

thread_local! {
    /// The jobs `held` keeps on this test's thread until `release`.
    static HELD: RefCell<Vec<Job>> = const { RefCell::new(Vec::new()) };
}

/// Runs a job in place, as a test has no thread to spare.
fn in_place(job: Job) -> bool {
    job();
    true
}

/// Keeps a job for later, as a slow page does.
fn held(job: Job) -> bool {
    HELD.with(|h| h.borrow_mut().push(job));
    true
}

/// The fakes behind the actor's ports; its clones share them.
#[derive(Clone)]
pub(super) struct Fakes {
    pub news: FakeNews,
    pub web: Arc<FakeWebLink>,
    pub clock: FakeClock,
    pub calendar: FakeCalendar,
}

/// The actor on a fake host, its fakes, and the notices it raised.
pub(super) struct Rig {
    pub fakes: Fakes,
    pub host: FakeHost,
    pub actor: Actor,
    said: Arc<Mutex<Said>>,
    inbox: Receiver<Msg>,
    spawn: Spawn,
    heard: Arc<Mutex<Vec<Notice>>>,
    running: Arc<Mutex<Vec<bool>>>,
    _ears: [Subscription; 2],
}

impl Rig {
    /// A begun rig whose user answered `look`, on a page that names `newest`.
    pub fn new(look: &str, newest: AppVersion) -> Self {
        let mut host = FakeHost::new(&MANIFEST);
        host.granted = MANIFEST.capabilities.to_vec();
        host.put(LOOK_KEY, Value::from(look));
        let fakes = Fakes {
            news: FakeNews::new(),
            web: Arc::new(FakeWebLink::new()),
            clock: FakeClock::new(START),
            calendar: FakeCalendar::new(Date::new(2026, 12, 20).unwrap(), 9, 0, PARIS),
        };
        fakes.news.set(Ok(newest));
        let heard: Arc<Mutex<Vec<Notice>>> = Arc::default();
        let running: Arc<Mutex<Vec<bool>>> = Arc::default();
        let (keep, note) = (Arc::clone(&heard), Arc::clone(&running));
        let bus = Bus::new(Arc::clone(&host.core));
        let ears = [
            bus.subscribe(move |n: &Notice| keep.lock().unwrap().push(n.clone())),
            bus.subscribe(move |l: &Looking| note.lock().unwrap().push(l.on)),
        ];
        let said = Arc::default();
        let (actor, inbox) = actor(&mut host, &fakes, &said);
        let mut rig = Self {
            fakes,
            host,
            actor,
            said,
            inbox,
            spawn: in_place,
            heard,
            running,
            _ears: ears.map(Result::unwrap),
        };
        rig.begin();
        rig
    }

    /// Begins as the thread does.
    fn begin(&mut self) {
        self.actor.begin();
        self.actor.tick();
        self.pump();
    }

    /// Starts again on the settings saved so far: the module's restart in this run, or with `fresh` the app's next
    /// start.
    pub fn again(&mut self, fresh: bool) {
        self.host.settings = self.host.sink.section();
        if fresh {
            self.said = Arc::default();
        }
        (self.actor, self.inbox) = actor(&mut self.host, &self.fakes, &self.said);
        self.actor.ports.spawn = self.spawn;
        self.begin();
    }

    /// Settings sets `look`, which starts the module again in this run.
    pub fn flip(&mut self, look: &str) {
        self.host.put(LOOK_KEY, Value::from(look));
        self.again(false);
    }

    /// Hands `msg` to the actor and ticks, as the thread does, then what it led to.
    pub fn send(&mut self, msg: Msg) {
        self.actor.handle(msg);
        self.actor.tick();
        self.pump();
    }

    /// Hands each message a job sent to the actor, until none is left.
    fn pump(&mut self) {
        while let Ok(msg) = self.inbox.try_recv() {
            self.actor.handle(msg);
            self.actor.tick();
        }
    }

    /// The user answers `notice` by its main button, or the other.
    pub fn answer(&mut self, notice: &Notice, yes: bool) {
        self.send(Msg::Answered(NoticeAnswered::said(notice.clone(), yes)));
    }

    /// Both clocks move on by `by`, as time does.
    pub fn pass(&mut self, by: Duration) {
        self.fakes.calendar.advance(by);
        self.fakes.clock.advance(by);
        self.actor.tick();
        self.pump();
    }

    /// Jobs wait from now on, also over the module's restarts, until `release`.
    pub fn hold(&mut self) {
        self.spawns(held);
    }

    /// No job's thread starts from now on.
    pub fn no_threads(&mut self) {
        self.spawns(|_| false);
    }

    /// Starts each job by `spawn` from now on.
    fn spawns(&mut self, spawn: Spawn) {
        self.spawn = spawn;
        self.actor.ports.spawn = spawn;
    }

    /// Runs every job held so far, then what they led to.
    pub fn release(&mut self) {
        for job in HELD.with(|h| std::mem::take(&mut *h.borrow_mut())) {
            job();
        }
        self.pump();
    }

    /// How many looks were asked of the network.
    pub fn looks(&self) -> usize {
        self.fakes.news.asked().len()
    }

    /// The notices raised since the last call, oldest first.
    pub fn told(&self) -> Vec<Notice> {
        std::mem::take(&mut *self.heard.lock().unwrap())
    }

    /// The one notice raised since the last call.
    pub fn one(&self) -> Notice {
        let mut told = self.told();
        assert_eq!(told.len(), 1, "{told:?}");
        told.remove(0)
    }

    /// The keys of the notices raised since the last call.
    pub fn told_keys(&self) -> Vec<&'static str> {
        self.told().iter().map(|n| n.key).collect()
    }

    /// Each word since the last call on whether a look asked for runs.
    pub fn running(&self) -> Vec<bool> {
        std::mem::take(&mut *self.running.lock().unwrap())
    }

    /// The saved value of `key`.
    pub fn saved(&self, key: &str) -> Value {
        self.host.sink.section()[key].clone()
    }

    /// The wall clock, in seconds since 1970.
    pub fn now_s(&self) -> i64 {
        self.fakes.calendar.now().unix_ms / i64::from(MS_PER_S)
    }
}

/// An actor on `host`'s settings and bus and on `fakes`, with its inbox.
fn actor(host: &mut FakeHost, fakes: &Fakes, said: &Arc<Mutex<Said>>) -> (Actor, Receiver<Msg>) {
    let settings: NewsSettings = ModuleCx::new(host).settings().unwrap();
    let (back, inbox) = mpsc::channel();
    let ports = Ports {
        bus: ModuleCx::new(host).bus(),
        clock: Arc::new(fakes.clock.clone()),
        calendar: Arc::new(fakes.calendar.clone()),
        news: Arc::new(fakes.news.clone()),
        web: Arc::clone(&fakes.web) as _,
        handle: host.handle(),
        said: Arc::clone(said),
        back,
        spawn: in_place,
    };
    let actor = Actor::new(ports, MINE, Table::shipped().unwrap(), settings);
    (actor, inbox)
}
