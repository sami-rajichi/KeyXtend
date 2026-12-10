//! The Settings window on the hub (P13, ADR-0063): it reads every owner's page, values and check from the kernel's
//! desk, keeps where the window stands and the changes that wait, and wakes its object once per read. A click shows at
//! once; each owner's changes go as one write after `[ui] apply_ms` of quiet, or at once when the window closes.

pub mod acts;
mod apps;
mod arrange;
mod chord;
mod controls;
mod debounce;
mod desk;
mod edit;
mod endings;
mod features;
mod folder;
mod found;
mod front;
mod held;
pub mod lists;
mod looks;
mod pages;
mod parts;
mod place;
mod press;
mod ranges;
mod rows;
mod sources;
mod ticks;
mod translate;
mod view;
mod write;

pub use features::FeatureRefused;
#[cfg(feature = "qt")]
pub(crate) use found::APP_ICONS;
pub use ticks::Ticks;

use super::unread::Unread;
use super::{Hub, NULL, json};
use debounce::Pending;
use kx_module_api::ports::{Feature, FolderReveal, KeyName, SettingsDesk};
use kx_module_api::{Clock, ModuleId};
use pages::Spot;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use toml::Table;

/// What the Settings object hears.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SettingsWake {
    /// A new view: read `settings_view`.
    View,
    /// The gear key or the tray asks the window to open, or to come forward when it shows.
    Open,
}

/// Hands a wake to the Settings object on the Qt thread; it must not block.
pub type SettingsWaker = Box<dyn Fn(SettingsWake) + Send + Sync>;

/// What `settings_wait_ms` gives while no write waits.
pub(crate) const NO_WAIT: i64 = -1;

/// The window's side of the hub: its state, whether a wake waits for a read, its object's waker, the settings folder
/// and the history chord's keys the app hands over once, and whether a reveal of the folder is in flight.
#[derive(Default)]
pub(super) struct Window {
    state: Mutex<State>,
    view: Unread,
    waker: Mutex<Option<Arc<SettingsWaker>>>,
    folder: OnceLock<PathBuf>,
    chord: OnceLock<Vec<KeyName>>,
    revealing: Arc<AtomicBool>,
}

/// Where the window stands and what it waits for.
#[derive(Default)]
struct State {
    /// The kernel's desk and clock, while the `ui` module runs.
    desk: Option<Arc<dyn SettingsDesk>>,
    clock: Option<Arc<dyn Clock>>,
    /// The window shows.
    open: bool,
    spot: Spot,
    pending: Pending,
    /// The features as the desk last told them.
    features: Vec<Feature>,
    /// The last write refused, whose rows say why while they keep their saved values.
    refused: Option<(ModuleId, Table)>,
    /// The features whose last switch or Try again the app refused, with why.
    switched: Vec<(ModuleId, FeatureRefused)>,
    /// The title QML last gave the window, which the guard spares.
    title: Option<String>,
    /// The platform's folder reveal, while the `ui` module runs.
    reveal: Option<Arc<dyn FolderReveal>>,
    /// Arrange shortcuts' ticks, in order, and whether its last Save order was taken; both go as the page is left.
    ticks: Ticks<String>,
    saved: bool,
    /// The apps open now, as the last fetch found them, for Apps that need real key presses.
    found: found::Found,
    /// What the typed line holds; never logged.
    typed: String,
    /// The features whose Try again waits for the app, each with the module it starts.
    starting: Vec<(ModuleId, ModuleId)>,
    /// What the last Add (n) left out; the apps list says so until the next click or close.
    left_out: Option<apps::LeftOut>,
}

impl Hub {
    /// The window opens: it reads the features again, drops every refusal's reason, a Try again never answered and what
    /// Add (n) left out, asks for the open apps again on the apps list or its Add view, and shows where it stood.
    pub fn settings_open(self: &Arc<Self>) {
        {
            let mut s = self.window();
            s.open = true;
            s.refused = None;
            s.switched.clear();
            s.starting.clear();
            s.left_out = None;
            s.features = s.desk.as_ref().map(|d| d.features()).unwrap_or_default();
        }
        self.settings_ask_apps();
        self.settings_woken();
    }

    /// The window closes: every change that waits is written at once, a refusal's and Add (n)'s notes go, an open-apps
    /// answer still out is dropped, and the focus goes back to the last front window that is not ours (edge 6). Call
    /// it while the window still has the focus, before it hides.
    pub fn settings_close(&self) {
        self.settings_flush(true);
        {
            let mut s = self.window();
            s.open = false;
            s.refused = None;
            s.left_out = None;
            s.found.start(false);
        }
        self.ports.guard.give_back(None);
    }

    /// The window's view as JSON for QML, every word in the keyboard's language, or `null` before the desk; reading it
    /// lets the next change wake again. It carries keys, values, list items, open apps' titles and the typed text, and
    /// none of them is logged.
    #[must_use]
    pub fn settings_view(&self) -> String {
        self.window.view.read();
        let (t, room, known) = (self.i18n(), self.room(), self.shortcuts());
        let layouts = self.face().map(|f| f.langs()).unwrap_or_default();
        let chord = self.history_chord(&t);
        let s = self.window();
        let Some(desk) = s.desk.clone() else {
            return NULL.to_owned();
        };
        let owners = desk.sections();
        let cx = rows::Cx {
            t: &t,
            desk: &*desk,
            themes: &self.themes,
            pending: &s.pending,
            refused: s.refused.as_ref(),
            switched: &s.switched,
            starting: &s.starting,
            room,
            known: &known,
            layouts: &layouts,
            chord: chord.as_ref(),
        };
        json(&view::of(&cx, &owners, &s))
    }

    /// How long until the next write is due, in milliseconds, so QML's timer calls `settings_apply` then; -1 while
    /// nothing waits.
    #[must_use]
    pub fn settings_wait_ms(&self) -> i64 {
        let quiet = self.quiet();
        let s = self.window();
        let left = s
            .clock
            .as_ref()
            .and_then(|c| s.pending.wait(c.now(), quiet));
        left.map_or(NO_WAIT, |d| {
            i64::try_from(d.as_millis()).unwrap_or(i64::MAX)
        })
    }

    /// Writes each owner's changes that have been quiet for `[ui] apply_ms`.
    pub fn settings_apply(&self) {
        self.settings_flush(false);
    }

    /// Registers the Settings object's waker and wakes it if a read waits; a new one replaces the last.
    pub fn set_settings_waker(&self, waker: SettingsWaker) {
        let replaced = self.settings_waker().replace(Arc::new(waker)).is_some();
        if replaced {
            tracing::debug!("a new Settings object took the settings wakes");
        }
        if self.window.view.waits() {
            self.settings_wake();
        }
    }

    /// The app drained a request: an open window reads the features again, as the kernel posts them when its call
    /// returns, and shows the saved values.
    pub fn settings_drained(&self) {
        {
            let mut s = self.window();
            let Some(desk) = s.desk.clone().filter(|_| s.open) else {
                return;
            };
            s.features = desk.features();
        }
        self.settings_woken();
    }

    /// The app drained `owner`'s oldest write, which the kernel `taken` or refused; a refused one's rows keep their
    /// saved values and say why, and a taken one clears the owner's last refusal.
    pub fn settings_wrote(&self, owner: ModuleId, taken: bool) {
        let mut s = self.window();
        let sent = s.pending.drained(owner);
        if taken {
            s.refused = s.refused.take().filter(|(o, _)| *o != owner);
        } else if let Some(values) = sent {
            s.refused = Some((owner, values));
        }
    }

    /// The app drained a switch or Try again of `module`: a row starting it shows its state again, and a refusal shows
    /// its reason on the feature's row.
    pub fn settings_switched(&self, module: ModuleId, refused: Option<FeatureRefused>) {
        let mut s = self.window();
        s.switched.retain(|(m, _)| *m != module);
        s.starting.retain(|(_, m)| *m != module);
        s.switched.extend(refused.map(|r| (module, r)));
    }

    /// The keyboard's language, the desk or a refusal changed: an open window is drawn again.
    pub(super) fn settings_reword(&self) {
        if self.window().open {
            self.settings_woken();
        }
    }

    /// Wakes the object unless a wake already waits for its read.
    fn settings_woken(&self) {
        if self.window.view.arm() {
            self.settings_wake();
        }
    }

    /// Calls the object's waker with a new view, if any, outside the lock.
    fn settings_wake(&self) {
        self.settings_call(SettingsWake::View);
    }

    /// Calls the object's waker with `what`, if any, outside the lock.
    pub(in crate::hub) fn settings_call(&self, what: SettingsWake) {
        let waker = self.settings_waker().clone();
        if let Some(waker) = waker {
            waker(what);
        }
    }

    /// How rows fill a page: `[ui] page_rows` slots, a choice's cards taking the span the window draws them with too;
    /// Arrange's tiles fill the theme's grid.
    fn room(&self) -> pages::Room {
        let shape = &self.themes.shape.settings;
        let span = usize::from(shape.cards.span);
        let per = self.lock().settings.page_rows;
        let tiles = shape.tiles.per_page();
        pages::Room { per, span, tiles }
    }

    fn window(&self) -> MutexGuard<'_, State> {
        self.window
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn settings_waker(&self) -> MutexGuard<'_, Option<Arc<SettingsWaker>>> {
        self.window
            .waker
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
