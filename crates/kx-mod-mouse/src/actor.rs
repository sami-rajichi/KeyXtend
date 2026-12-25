//! The module's actor: it starts the hook only while the engine needs it, hands the keyboard's commands, the pad's
//! scrolling and the presses an asker or an open panel wants to the engine, and turns the engine's notes into bus
//! events. A plain struct driven by messages, plus a thread loop.

mod notes;
mod quiet;
mod stopped;

pub use stopped::STOPPED_LINE;

use crate::hook_engine::{Cmd, HookEngine, Moves, aimed};
use crate::{Engine, EngineCfg, ID, MouseSettings, Note};
use kx_module_api::ports::{
    AssistChanged, GrabState, HookError, HookRun, LatchesAsk, PointerHook, PressAsker, PressesAsk,
    PressesWanted, Scan, ScrollAsk, Toggle,
};
use kx_module_api::{Bus, Notice, SettingsHandle, keys};
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

/// A message for the actor, from the bus, the hook's engine or the module; it has no `Debug`, as latches are keys.
pub enum Msg {
    /// The keyboard flips a mode.
    Toggle(Toggle),
    /// The keyboard's latched modifiers changed.
    Latches(Vec<Scan>),
    /// A module asks for the state.
    Ask,
    /// The pad started or stopped scrolling.
    Scroll(bool),
    /// An asker wants each press and release told, or no longer.
    Presses(PressesWanted),
    /// The keyboard wants each press told while a panel is open, or no longer.
    PanelPresses(bool),
    /// The engine noted something; for a move, the latest point waits in the shared move slot.
    Note(Note),
    /// The engine no longer needs the hook, after applying this many queued commands.
    Idle(u64),
    /// The engine of the run with this number is gone: the host dropped it as the run stopped, or gave it up.
    Lost(u64),
    /// The module stops.
    Stop,
}

/// A running hook, its number, the queue to its engine, and how many commands went into that queue.
struct Live {
    run: Box<dyn HookRun>,
    id: u64,
    queue: Sender<Cmd>,
    sent: u64,
    /// A mode or a latch held the run, or a mode tap went to it (`aimed`), so its stop logs at info and its loss
    /// always tells.
    loud: bool,
}

/// The mouse module's runtime: one per start, on its own thread.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Each flag is one fact kept between messages: Right-click saved and shown, the pad scrolling, the panel's presses, a failing start, a spent restart."
)]
pub struct Actor {
    hook: Arc<dyn PointerHook>,
    bus: Bus,
    store: SettingsHandle,
    settings: MouseSettings,
    /// The actor's own inbox, which each hook engine writes to.
    inbox: Sender<Msg>,
    moves: Arc<Moves>,
    /// Right-click as saved, or off until the next start after a failure; Grab turns it off only for a while.
    saved: bool,
    /// Right-click and Grab as the keyboard shows them.
    rclick: bool,
    grab: GrabState,
    /// The keyboard's latched modifiers.
    latches: Vec<Scan>,
    /// The scroll pad scrolls.
    scrolling: bool,
    /// The askers that want presses told.
    askers: HashSet<PressAsker>,
    /// The keyboard wants presses, as a panel is open.
    panel: bool,
    live: Option<Live>,
    /// How many engines were made; each run carries its number.
    runs: u64,
    /// The last start failed; until one works, a quiet start (latches, scrolling or presses) fails without a word.
    failing: bool,
    /// A give-up already restarted; until a run ends well, a mode tap or a change of latches or scrolling, the next one
    /// starts nothing and presses alone start no run, as their askers flip them by themselves.
    restarted: bool,
    /// The notice for a fault of quiet needs alone was shown this program run; the module keeps it across its starts.
    reset_told: Arc<AtomicBool>,
}

impl Actor {
    /// An actor with no hook yet; `inbox` sends to its own inbox, for the hook engines it starts, and `reset_told`
    /// says whether the notice for a quiet-only fault was shown this program run.
    #[must_use]
    pub fn new(
        hook: Arc<dyn PointerHook>,
        bus: Bus,
        store: SettingsHandle,
        settings: MouseSettings,
        inbox: Sender<Msg>,
        reset_told: Arc<AtomicBool>,
    ) -> Self {
        let saved = settings.rclick;
        Self {
            hook,
            bus,
            store,
            settings,
            inbox,
            moves: Arc::default(),
            saved,
            rclick: saved,
            grab: GrabState::Off,
            latches: Vec::new(),
            scrolling: false,
            askers: HashSet::new(),
            panel: false,
            live: None,
            runs: 0,
            failing: false,
            restarted: false,
            reset_told,
        }
    }

    /// The thread's loop: begins, then handles each message until `Stop`.
    pub fn run(mut self, inbox: &Receiver<Msg>) {
        self.begin();
        while let Ok(msg) = inbox.recv() {
            if !self.handle(msg) {
                return;
            }
        }
    }

    /// Starts the hook at once for a saved Right-click, then tells the state and asks for the latches, the pad's state
    /// and whether presses are wanted, so any start order works.
    pub fn begin(&mut self) {
        if self.saved {
            self.start(None);
            if self.live.is_none() {
                (self.saved, self.rclick) = (false, false);
            }
        }
        self.tell_state();
        self.publish(&LatchesAsk);
        self.publish(&ScrollAsk);
        self.publish(&PressesAsk);
    }

    /// Handles one message; false after `Stop`, when the actor is done.
    pub fn handle(&mut self, msg: Msg) -> bool {
        match msg {
            Msg::Toggle(which) => {
                self.restarted = false;
                self.command(Cmd::Toggle(which));
            }
            Msg::Latches(held) => {
                self.restarted = false;
                self.latch(held);
            }
            Msg::Ask => self.tell_state(),
            Msg::Scroll(on) => self.scroll(on),
            Msg::Presses(wish) => self.presses(wish),
            Msg::PanelPresses(on) => self.panel_presses(on),
            Msg::Note(note) => self.note(note),
            Msg::Idle(applied) => self.idle(applied),
            Msg::Lost(run) => self.lost(run),
            Msg::Stop => {
                self.stop();
                return false;
            }
        }
        true
    }

    /// Stops the hook and tells the keyboard the module is no longer live.
    fn stop(&mut self) {
        self.drop_run();
        let (rclick, grab) = (self.saved, GrabState::Off);
        self.publish(&AssistChanged {
            live: false,
            rclick,
            grab,
        });
    }

    /// Queues `cmd` for the running engine and wakes it, or starts a hook with it.
    fn command(&mut self, cmd: Cmd) {
        let Some(live) = &mut self.live else {
            return self.start(Some(cmd));
        };
        live.loud |= cmd.loud();
        // A run holds its engine until it drops, so the queue stays open while `live` does.
        if live.queue.send(cmd).is_ok() {
            live.sent += 1;
        }
        live.run.wake();
    }

    /// Starts the hook with a fresh engine in the wanted state, given `first` at once.
    fn start(&mut self, first: Option<Cmd>) {
        let base = EngineCfg::from(&self.settings);
        let mut engine = Engine::new(EngineCfg {
            rclick: self.rclick,
            ..base
        });
        engine.set_latches(self.latches.clone());
        engine.set_scrolling(self.scrolling);
        engine.set_wanted(self.pressing());
        // A mouse key or a restored Right-click is a mode the user expects on; latches, scrolling and presses start
        // quietly.
        let expected = !first.as_ref().is_some_and(Cmd::quiet);
        let mode = self.rclick || self.grab != GrabState::Off;
        let loud = aimed(mode, &self.latches) || first.as_ref().is_none_or(Cmd::loud);
        let (queue, cmds) = mpsc::channel();
        let moves = Arc::clone(&self.moves);
        self.runs += 1;
        let id = self.runs;
        let engine = HookEngine::new(engine, first, cmds, self.inbox.clone(), moves, id);
        match self
            .hook
            .start(Box::new(engine), self.settings.hook_config())
        {
            Ok(run) => {
                run.wake();
                self.failing = false;
                self.live = Some(Live {
                    run,
                    id,
                    queue,
                    sent: 0,
                    loud,
                });
            }
            Err(error) => self.refused(error, expected),
        }
    }

    /// The hook did not start, so the modes stay off: a mode the user `expected` on tells them, and only it asks for a
    /// system setup the hook needs. A quiet start (latches, scrolling or presses) warns once per streak of failures.
    fn refused(&mut self, error: HookError, expected: bool) {
        if expected || !self.failing {
            tracing::warn!(%error, "mouse hook did not start");
        }
        self.failing = true;
        if !expected {
            return;
        }
        let key = match error {
            HookError::Setup => {
                self.hook.setup();
                keys::MOUSE_HOOK_SETUP
            }
            HookError::NoMouse => keys::MOUSE_NONE,
            HookError::Busy | HookError::Refused(_) | HookError::Thread => keys::MOUSE_HOOK_FAILED,
        };
        self.publish(&Notice::about(key, ID));
    }

    /// The host gave up run `run`'s engine after a panic: if that is the live run, it goes, both modes turn off for this
    /// session and the user hears why: always for a loud run, else once per program run. A quiet need then gets one
    /// fresh run at once, and no more until a run ends well or the user acts, so a fault never loops.
    fn lost(&mut self, run: u64) {
        let Some(loud) = self.live.as_ref().filter(|l| l.id == run).map(|l| l.loud) else {
            return;
        };
        tracing::warn!("mouse hook gave up its engine");
        self.drop_run();
        // As at a failed start: the saved value waits for the next start, so Grab's end writes nothing meanwhile.
        (self.saved, self.rclick, self.grab) = (false, false, GrabState::Off);
        let needed = self.scrolling || self.pressing() || !self.latches.is_empty();
        if needed && !std::mem::replace(&mut self.restarted, true) {
            // A quiet start: the engine takes the latches, scrolling and presses as they stand.
            self.start(Some(Cmd::Latches(self.latches.clone())));
        }
        self.tell_state();
        // A mode or a latch the user aimed at the run goes dark, even one the engine had no time to note.
        if loud || !self.reset_told.swap(true, Ordering::Relaxed) {
            self.publish(&Notice::about(keys::MOUSE_RESET, ID));
        }
    }

    /// Stops the hook once the engine reported idle after every command sent so far; a run that ends well re-arms a
    /// spent restart.
    fn idle(&mut self, applied: u64) {
        if self.live.as_ref().is_some_and(|live| live.sent == applied) {
            self.drop_run();
            self.restarted = false;
        }
    }
}
