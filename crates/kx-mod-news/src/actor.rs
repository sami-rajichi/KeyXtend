//! The `kx-news` actor (ADR-0111): it asks the user once a start, looks on its own short threads when a look is due or
//! asked for, and tells what it found. Before a yes or a press of Look now it reaches nothing.

mod look;
mod when;

use std::any::Any;
use std::panic::resume_unwind;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kx_module_api::ports::{AppVersion, Calendar, News, NewsError, WebLink};
use kx_module_api::{
    Bus, Clock, Event, Mono, Notice, NoticeAnswered, NoticeAsk, SettingsHandle, keys,
};
use toml::Value;

use crate::manifest::ID;
use crate::settings::{LOOK_KEY, LOOK_OFF, LOOK_ON, Look, NewsSettings};
use crate::table::Table;

/// One look or one open of the page, run apart from the actor.
pub(crate) type Job = Box<dyn FnOnce() + Send>;

/// Starts a job on its own thread, or says false when it cannot; tests run it in place.
pub(crate) type Spawn = fn(Job) -> bool;

/// A message for the actor, from the bus, a job or the module.
#[derive(Debug)]
pub(crate) enum Msg {
    /// The user answered one of the module's own notices.
    Answered(NoticeAnswered),
    /// Settings' button asks for a look now.
    LookNow,
    /// A look ended.
    Looked(Result<AppVersion, NewsError>),
    /// The download page did not open.
    PageFailed,
    /// A job panicked: the actor goes down with it, so the module says it failed.
    Broke(Box<dyn Any + Send>),
    /// The module stops.
    Quit,
}

/// What this run of the app already asked, told and tried, and the press still waiting for its answer. It outlives the
/// module's own restarts, as each change in Settings is one.
#[derive(Debug, Default)]
pub(crate) struct Said {
    /// The question was raised.
    asked: bool,
    /// The newest version the banner named.
    told: Option<AppVersion>,
    /// When the last look began.
    tried: Option<Mono>,
    /// When the user last asked for a look; none once a look answered it.
    pressed: Option<Mono>,
}

/// The actor's ports, from the module's start or a test.
pub(crate) struct Ports {
    /// The bus, limited to the module's grants.
    pub bus: Bus,
    /// Monotonic time, one of the two that end the wait between two looks.
    pub clock: Arc<dyn Clock>,
    /// The wall clock, the other one, also over starts of the app.
    pub calendar: Arc<dyn Calendar>,
    /// Reads the one small file.
    pub news: Arc<dyn News>,
    /// Opens the download page in the browser.
    pub web: Arc<dyn WebLink>,
    /// The module's own settings, for the answer and the last look.
    pub handle: SettingsHandle,
    /// What this run already asked, told and tried.
    pub said: Arc<Mutex<Said>>,
    /// The actor's own inbox, where each job sends its end.
    pub back: Sender<Msg>,
    /// Starts each job off the actor.
    pub spawn: Spawn,
}

/// The news module's runtime: one per start, on its own thread.
pub(crate) struct Actor {
    ports: Ports,
    /// This copy's version.
    mine: AppVersion,
    table: Table,
    settings: NewsSettings,
    /// When `every_days` are over by monotonic time; none without a yes.
    next: Option<Mono>,
    /// A look is under way.
    looking: bool,
}

impl Actor {
    /// An actor of the copy whose version is `mine`, on `table`'s addresses and following `settings`.
    pub(crate) fn new(
        ports: Ports,
        mine: AppVersion,
        table: Table,
        settings: NewsSettings,
    ) -> Self {
        Self {
            ports,
            mine,
            table,
            settings,
            next: None,
            looking: false,
        }
    }

    /// The thread's loop: begins, then serves each message and each look that is due until `Quit`. It holds a sender to
    /// its own inbox, so only `Quit` ends it.
    pub(crate) fn run(mut self, inbox: &Receiver<Msg>) {
        self.begin();
        loop {
            self.tick();
            let next = match self.wait() {
                Some(wait) => inbox.recv_timeout(wait),
                None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match next {
                Ok(Msg::Quit) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(msg) => self.handle(msg),
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// Asks the user while no answer is saved, or plans the first look after a yes; then a press a restart cut off
    /// looks again.
    pub(crate) fn begin(&mut self) {
        match self.settings.look {
            Look::Ask => self.question(),
            Look::On => self.next = Some(self.now().saturating_add(self.left())),
            Look::Off => {}
        }
        if self.cut_off() {
            self.press();
        }
    }

    /// Handles one message.
    pub(crate) fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Answered(answer) => self.answered(&answer),
            Msg::LookNow => self.press(),
            Msg::Looked(found) => self.looked(found),
            Msg::PageFailed => self.say(keys::NEWS_PAGE_FAILED),
            Msg::Broke(panic) => resume_unwind(panic),
            Msg::Quit => {}
        }
    }

    /// Raises the question, once in this run of the app.
    fn question(&self) {
        if !std::mem::replace(&mut self.said().asked, true) {
            self.publish(&Notice {
                ask: Some(&NoticeAsk::YES_NO_SKIP),
                ..Notice::about(keys::NEWS_ASK, ID)
            });
        }
    }

    /// The user answered one of our notices: the question's answer is followed, and the news' button opens the page.
    fn answered(&mut self, answer: &NoticeAnswered) {
        match answer.notice.key {
            keys::NEWS_ASK => self.chosen(answer.yes),
            keys::NEWS_NEWER if answer.yes => self.open(),
            _ => {}
        }
    }

    /// Saves and follows the answer: a yes looks at once, and a no plans nothing more.
    fn chosen(&mut self, yes: bool) {
        let (look, word) = if yes {
            (Look::On, LOOK_ON)
        } else {
            (Look::Off, LOOK_OFF)
        };
        self.settings.look = look;
        self.save(LOOK_KEY, Value::from(word));
        self.next = yes.then(|| self.now());
        if yes {
            self.look();
        }
    }

    /// Saves our own setting `key`; one that is not saved still holds for this run.
    fn save(&self, key: &str, value: Value) {
        if let Err(error) = self.ports.handle.set(key, value) {
            tracing::warn!(kind = error.kind(), "a news setting was not saved");
        }
    }

    /// What this run asked, told and tried; nothing panics while it is held.
    fn said(&self) -> MutexGuard<'_, Said> {
        self.ports
            .said
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Tells the user `key`.
    fn say(&self, key: &'static str) {
        self.publish(&Notice::about(key, ID));
    }

    /// Sends a notice or `Looking`, which need no capability, so neither is refused.
    fn publish<E: Event>(&self, event: &E) {
        let _ = self.ports.bus.publish(event);
    }
}

#[cfg(test)]
mod tests;
