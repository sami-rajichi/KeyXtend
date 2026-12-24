//! The module: it reads `[news]` and hands the answers, the Look now button and time to its actor on `kx-news`. What it
//! asked, told and tried this run, and a press not answered yet, stay with it, as Settings restarts it at each change.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use kx_module_api::ports::{AppVersion, CalendarKey, LookNow, Looking, NewsKey, WebLinkKey};
use kx_module_api::{
    Bus, EventError, Manifest, Module, ModuleCx, ModuleError, Notice, NoticeAnswered, keys,
};

use crate::actor::{Actor, Job, Msg, Ports, Said};
use crate::settings::NewsSettings;
use crate::table::Table;
use crate::{ID, MANIFEST};

/// The actor thread's name, as a debugger shows it.
const THREAD: &str = "kx-news";
/// The name of each short thread that looks or opens the page.
const WORK: &str = "kx-news-look";
/// Why the start failed when the actor's thread did not start.
const NO_THREAD: &str = "the news actor's thread did not start";

/// The new-version module of one copy of the app.
pub struct NewsModule {
    /// This copy's version, which a newer one must pass.
    mine: AppVersion,
    /// What this run already asked, told and tried.
    said: Arc<Mutex<Said>>,
    /// The running actor's inbox and thread, from start to stop.
    run: Option<(Sender<Msg>, JoinHandle<()>)>,
}

impl NewsModule {
    /// The module of a copy whose version is `mine`.
    #[must_use]
    pub fn new(mine: AppVersion) -> Self {
        Self {
            mine,
            said: Arc::default(),
            run: None,
        }
    }

    /// Tells the actor to quit and waits for its thread, which no look holds; a panic there is logged.
    fn halt(&mut self) {
        if let Some((tx, thread)) = self.run.take() {
            let _ = tx.send(Msg::Quit);
            if thread.join().is_err() {
                tracing::warn!("news actor panicked");
            }
        }
    }
}

impl Module for NewsModule {
    fn manifest(&self) -> &'static Manifest {
        &MANIFEST
    }

    fn start(&mut self, cx: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        self.halt();
        let settings = cx.settings::<NewsSettings>()?;
        let table = Table::shipped().map_err(ModuleError::Start)?;
        let (tx, inbox) = mpsc::channel();
        let ports = Ports {
            bus: cx.bus(),
            clock: cx.clock(),
            calendar: cx.service::<CalendarKey>()?,
            news: cx.service::<NewsKey>()?,
            web: cx.service::<WebLinkKey>()?,
            handle: cx.settings_handle(),
            said: Arc::clone(&self.said),
            back: tx.clone(),
            spawn: detached,
        };
        relays(cx, &tx)?;
        let (actor, bus) = (Actor::new(ports, self.mine, table, settings), cx.bus());
        let thread = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || run_actor(actor, &inbox, &bus))
            .map_err(|_| ModuleError::Start(NO_THREAD))?;
        self.run = Some((tx, thread));
        Ok(())
    }

    /// Joins the actor; a look still under way ends by itself and tells nobody.
    fn stop(&mut self) {
        self.halt();
    }
}

impl Drop for NewsModule {
    fn drop(&mut self) {
        self.halt();
    }
}

/// The actor's thread. However it ends, Settings says no more that a look runs; a panic also tells the user, who can
/// try again, and then `halt` logs it. Neither event needs a capability, so none is refused.
fn run_actor(actor: Actor, inbox: &Receiver<Msg>, bus: &Bus) {
    let ended = catch_unwind(AssertUnwindSafe(|| actor.run(inbox)));
    let _ = bus.publish(&Looking { on: false });
    if let Err(panic) = ended {
        let _ = bus.publish(&Notice::about(keys::MODULE_FAILED, ID));
        resume_unwind(panic);
    }
}

/// Runs `job` on a short thread that nothing joins, so a slow page holds only that thread.
fn detached(job: Job) -> bool {
    thread::Builder::new()
        .name(WORK.to_owned())
        .spawn(job)
        .is_ok()
}

/// Hands the Look now button and the answers to the module's own notices to the actor. Only a stopped actor misses
/// one, and its handlers leave the bus before it stops.
fn relays(cx: &mut ModuleCx<'_>, tx: &Sender<Msg>) -> Result<(), EventError> {
    let (now, answers) = (tx.clone(), tx.clone());
    cx.subscribe(move |_: &LookNow| drop(now.send(Msg::LookNow)))?;
    cx.subscribe(move |e: &NoticeAnswered| {
        if e.notice.module == Some(ID) {
            let _ = answers.send(Msg::Answered(e.clone()));
        }
    })
}
