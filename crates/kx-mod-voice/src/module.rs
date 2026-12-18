//! The module: it reads `[voice]`, drops a bad pick alone with the settings notice, and with `on` starts the watches,
//! the typer and its actor on `kx-voice`, handing the bus's events to it. With `on` off it shows no bar, lights no key
//! and asks for no service, so the worker never starts (edge 36).

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use kx_module_api::ports::{
    CalendarKey, ClipTaken, ClipboardWriterKey, CloudSpeechKey, FieldRun, FieldWatchKey,
    FolderRevealKey, LayoutChanged, ModelFilesKey, PointerPressed, PressAsker, PressesAsk,
    PressesWanted, SessionRun, SessionWatchKey, SpeechKey, TextDone, TextPasted, Typed, VoiceAct,
    VoiceAsk, VoiceBar, VoiceClose, VoiceKey, VoiceLine, VoiceLineKey, VoiceLit, VoiceOpen,
    VoicePage, VoiceShelfKey, VoiceView, WebLinkKey,
};
use kx_module_api::{
    Bus, Event, EventError, Manifest, Module, ModuleCx, ModuleError, Notice, NoticeArg, args, keys,
};

use crate::actor::{Actor, Job, Msg, Ports, typer};
use crate::settings::{PARKED, PICKS, SERVICES, VoiceSettings};
use crate::{ID, MANIFEST};

/// The actor thread's name, as a debugger shows it.
const THREAD: &str = "kx-voice";
/// The name of each short thread that runs a job.
const WORKER: &str = "kx-voice-job";
/// Why the start failed when the actor's thread did not start.
const NO_THREAD: &str = "the voice actor's thread did not start";
/// Why the start failed when the typer's thread did not start.
const NO_TYPER: &str = "the voice typer's thread did not start";
/// The round of the view an idle or failed module tells, before any of the flow's.
const HIDDEN_ROUND: u32 = 0;

/// The voice typing module.
#[derive(Debug, Default)]
pub struct VoiceModule {
    /// The run's saves would be hidden (ADR-0037), so nothing is kept.
    hidden: bool,
    /// The running actor's inbox and thread, from start to stop.
    run: Option<(Sender<Msg>, JoinHandle<()>)>,
}

impl VoiceModule {
    /// A module that has not started.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A module for a run whose saves would be hidden (ADR-0037): it keeps no text, recording or count.
    #[must_use]
    pub fn hidden() -> Self {
        Self {
            hidden: true,
            run: None,
        }
    }

    /// Tells the actor to quit and waits for its thread, which no job or text holds; a panic there is logged.
    fn halt(&mut self) {
        if let Some((tx, thread)) = self.run.take() {
            let _ = tx.send(Msg::Quit);
            if thread.join().is_err() {
                tracing::warn!("voice actor panicked");
            }
        }
    }
}

impl Module for VoiceModule {
    fn manifest(&self) -> &'static Manifest {
        &MANIFEST
    }

    fn start(&mut self, cx: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        self.halt();
        let settings = read(cx)?;
        if !settings.on {
            hide(&cx.bus(), &settings);
            return Ok(());
        }
        let (tx, inbox) = mpsc::channel();
        let ports = ports(cx, &settings, &tx)?;
        relays(cx, &tx)?;
        let bus = cx.bus();
        let actor = Actor::new(ports, settings.clone(), self.hidden);
        // The key works from now on: a click waits in the inbox, and whatever the actor tells comes after this.
        // The module holds the event's capability, or its start would have failed.
        let _ = cx.bus().publish(&VoiceLit::Off);
        let thread = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || run_actor(actor, &inbox, &bus, &settings))
            .map_err(|_| {
                let _ = cx.bus().publish(&VoiceLit::Gone);
                ModuleError::Start(NO_THREAD)
            })?;
        self.run = Some((tx, thread));
        Ok(())
    }

    /// Joins the actor, which drops the watches, closes every run and stops the typer; a run out in a job closes as
    /// that job ends.
    fn stop(&mut self) {
        self.halt();
    }
}

impl Drop for VoiceModule {
    fn drop(&mut self) {
        self.halt();
    }
}

/// `[voice]` with each bad service entry and pick dropped alone (edge case 19): the settings notice names it, and the
/// rest is written back so the next start finds it gone.
pub(crate) fn read(cx: &ModuleCx<'_>) -> Result<VoiceSettings, ModuleError> {
    let mut settings = cx.settings::<VoiceSettings>()?;
    let before = (
        settings.services.len(),
        settings.parked.len(),
        settings.picks.len(),
    );
    let dropped = settings.drop_bad();
    if dropped.is_empty() {
        return Ok(settings);
    }
    let mut kept = toml::Table::new();
    if before.0 != settings.services.len() {
        keep(&mut kept, SERVICES, settings.services_value());
    }
    if before.1 != settings.parked.len() {
        keep(&mut kept, PARKED, settings.parked_value());
    }
    if before.2 != settings.picks.len() {
        let picks = toml::Value::try_from(&settings.picks).ok();
        keep(&mut kept, PICKS, picks);
    }
    // One save, so a stop never leaves half the repair; a failed one keeps it for this run, and the kernel tells the user.
    let _ = cx.settings_handle().set_all(kept);
    let mut notice = Notice::about(keys::SETTINGS_RESET, ID);
    notice.args.push((args::KEYS, NoticeArg::List(dropped)));
    // A notice needs no gate, so none is refused.
    let _ = cx.bus().publish(&notice);
    Ok(settings)
}

/// Adds `value` under `key` to the keys the repair writes back.
fn keep(kept: &mut toml::Table, key: &str, value: Option<toml::Value>) {
    if let Some(value) = value {
        kept.insert(key.to_owned(), value);
    }
}

/// The actor's ports: every service through the manifest's gates, the watches telling the inbox, and the typer.
fn ports(
    cx: &mut ModuleCx<'_>,
    settings: &VoiceSettings,
    tx: &Sender<Msg>,
) -> Result<Ports, ModuleError> {
    let speech = cx.service::<SpeechKey>()?;
    let files = cx.service::<ModelFilesKey>()?;
    let clip = cx.service::<ClipboardWriterKey>()?;
    let reveal = cx.service::<FolderRevealKey>()?;
    let shelf = cx.service::<VoiceShelfKey>()?;
    let calendar = cx.service::<CalendarKey>()?;
    // The app provides cloud speech, which the manifest requires; a host that refuses the lookup still dictates with
    // local models, and each upload then ends with the fault note.
    let cloud = cx.service::<CloudSpeechKey>();
    let cloud = cloud.inspect_err(|error| tracing::warn!(%error, "cloud speech is not available"));
    let cloud = cloud.ok();
    let link = cx.service::<WebLinkKey>();
    let link = link.inspect_err(|error| tracing::warn!(%error, "links cannot be opened"));
    let link = link.ok();
    let field = field_watch(cx, settings, tx)?;
    let session = session_watch(cx, tx)?;
    let typist = typer(cx.bus()).ok_or(ModuleError::Start(NO_TYPER))?;
    Ok(Ports {
        bus: cx.bus(),
        clock: cx.clock(),
        calendar,
        speech,
        files,
        clip,
        reveal,
        shelf,
        cloud,
        link,
        field,
        session,
        handle: cx.settings_handle(),
        back: tx.clone(),
        spawn: detached,
        typist,
    })
}

/// The focused box's watch, whose tell only posts its kind and box; `None`, logged by kind, when it is refused.
fn field_watch(
    cx: &ModuleCx<'_>,
    settings: &VoiceSettings,
    tx: &Sender<Msg>,
) -> Result<Option<Box<dyn FieldRun>>, ModuleError> {
    let watch = cx.service::<FieldWatchKey>()?;
    let tx = tx.clone();
    // Only a stopped actor misses a change, and its watch goes with it.
    let tell = Box::new(move |change| drop(tx.send(Msg::Field(change))));
    let run = watch.watch(settings.field_config(), tell);
    let run = run.inspect_err(|error| tracing::warn!(%error, "the focused box cannot be watched"));
    Ok(run.ok())
}

/// The session's watch, whose tell only posts its note; `None`, logged by kind, when it is refused.
fn session_watch(
    cx: &ModuleCx<'_>,
    tx: &Sender<Msg>,
) -> Result<Option<Box<dyn SessionRun>>, ModuleError> {
    let watch = cx.service::<SessionWatchKey>()?;
    let tx = tx.clone();
    let tell = Box::new(move |note| drop(tx.send(Msg::Session(note))));
    let run = watch.watch(tell);
    let run = run.inspect_err(|error| tracing::warn!(%error, "the session cannot be watched"));
    Ok(run.ok())
}

/// Shows no bar, a dimmed key and no panel line, as an idle or failed module does.
fn hide(bus: &Bus, settings: &VoiceSettings) {
    let page = VoicePage {
        round: HIDDEN_ROUND,
        bar: VoiceBar::Hidden,
        panel: None,
        place: settings.bar_place(),
        sounds: settings.sounds,
        mark: None,
    };
    // The module holds `Voice`, which these events need, or its start would have failed.
    let _ = bus.publish(&VoiceView::new(page));
    let _ = bus.publish(&VoiceLit::Gone);
    let _ = bus.publish(&VoiceLine(None));
}

/// The actor's thread. A panic there hides the bar, dims the key, lets presses go and tells the user; the runs it
/// held closed as it unwound, and then `halt` logs it.
fn run_actor(actor: Actor, inbox: &Receiver<Msg>, bus: &Bus, settings: &VoiceSettings) {
    if let Err(panic) = catch_unwind(AssertUnwindSafe(|| actor.run(inbox))) {
        hide(bus, settings);
        let _ = bus.publish(&PressesWanted {
            asker: PressAsker::Voice,
            on: false,
        });
        let _ = bus.publish(&Notice::about(keys::MODULE_FAILED, ID));
        resume_unwind(panic);
    }
}

/// Runs `job` on a short thread that nothing joins, so a slow worker holds only that thread.
fn detached(job: Job) -> bool {
    thread::Builder::new()
        .name(WORKER.to_owned())
        .spawn(job)
        .is_ok()
}

/// Hands the keyboard's, the ui's, the layouts', the clipboard history's and the mouse module's events to the actor; a
/// typed key or a click outside our windows reaches it only as that, never with its text, and a clipboard answer only
/// when it names this module. A key for the panel's line keeps its letters redacted (ADR-0049).
fn relays(cx: &mut ModuleCx<'_>, tx: &Sender<Msg>) -> Result<(), EventError> {
    relay(cx, tx, |_: &VoiceKey| Some(Msg::Key))?;
    relay(cx, tx, |e: &VoiceAct| Some(Msg::Act(e.clone())))?;
    relay(cx, tx, |_: &VoiceOpen| Some(Msg::Open))?;
    relay(cx, tx, |_: &VoiceAsk| Some(Msg::Ask))?;
    relay(cx, tx, |e: &VoiceLineKey| Some(Msg::LineKey(e.0.clone())))?;
    relay(cx, tx, |_: &VoiceClose| Some(Msg::Close))?;
    relay(cx, tx, |e: &LayoutChanged| Some(Msg::Layout(e.clone())))?;
    relay(cx, tx, |e: &TextDone| Some(Msg::Typed(*e)))?;
    relay(cx, tx, |e: &TextPasted| Some(Msg::Pasted(*e)))?;
    relay(cx, tx, |e: &ClipTaken| {
        (e.asker == ID).then(|| Msg::Taken(e.clone()))
    })?;
    relay(cx, tx, |_: &Typed| Some(Msg::Elsewhere))?;
    relay(cx, tx, |e: &PointerPressed| {
        (!e.ours).then_some(Msg::Elsewhere)
    })?;
    relay(cx, tx, |_: &PressesAsk| Some(Msg::PressesAsk))
}

/// Hands each `E` on the bus to the actor as `msg` says, when it says one.
fn relay<E: Event>(
    cx: &mut ModuleCx<'_>,
    tx: &Sender<Msg>,
    msg: impl Fn(&E) -> Option<Msg> + Send + Sync + 'static,
) -> Result<(), EventError> {
    let tx = tx.clone();
    cx.subscribe(move |e: &E| {
        // Only a stopped actor misses this, and its handlers leave the bus before it stops.
        if let Some(msg) = msg(e) {
            let _ = tx.send(msg);
        }
    })
}
