//! The hub the `ui` module, the app and the QML bridges share: settings, the keyboard's and the system's texts, the
//! face, the look and its fonts, notices, sounds, the pointer overlay, the scroll pad, the chip lane, the clipboard
//! panel, the Quick-fill panel, the selection strip, voice typing, Snip, the tray icon, and the requests the app
//! drains on its own thread. No lock is held while a face call, a port call or a waker runs.

mod app;
mod aside;
mod asked;
mod assist;
mod bus;
mod clip;
mod drawn;
mod face;
mod fill;
mod fonts;
mod lacks;
mod look;
mod notices;
mod ports;
mod requests;
mod scale;
mod scroll;
mod sel;
mod settings;
mod simple;
mod snip;
mod sound;
mod spots;
mod texts;
mod timings;
mod tray;
mod unread;
mod voice;
mod wake;
mod wiped;
mod words;

pub use app::Mode;
pub use asked::Starting;
#[cfg(feature = "qt")]
pub(crate) use clip::PICTURES;
pub use clip::acts as clip_acts;
pub use drawn::Drawn;
pub use face::{Redraw, Resize};
pub use fill::{FillWaker, acts as fill_acts};
pub use fonts::FontBook;
pub use notices::{Answers, NoticePick, Shown};
pub use ports::UiPorts;
pub use requests::Request;
#[cfg(feature = "qt")]
pub(crate) use settings::{APP_ICONS, NO_WAIT};
pub use settings::{
    About, FeatureRefused, Pages, SettingsAt, SettingsWake, SettingsWaker, Ticks,
    acts as settings_acts, lists as settings_lists,
};
pub use simple::{SIMPLE_ROW, SimpleWay};
#[cfg(feature = "qt")]
pub(crate) use snip::SHOTS;
pub use snip::{EditorAt, SnipCounted, SnipOpened, SnipWake, SnipWaker, acts as snip_acts};
pub use voice::{VoiceWake, VoiceWaker, acts as voice_acts};
pub use wake::{Wake, Waker};
pub use words::asks;

use crate::settings::UiSettings;
use kx_module_api::ports::KeyboardFace;
use kx_module_api::{HostOs, SettingsError, SettingsHandle, WriteError};
use kx_platform::ui::SysLook;
use kx_theme::assets::FontFiles;
use kx_theme::{ThemeError, Themes};
use notices::Notices;
use serde::Serialize;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use texts::Texts;
use thiserror::Error;
use toml::Value;

/// Why the hub could not start.
#[derive(Debug, Error)]
pub enum HubError {
    /// The embedded `[ui]` defaults are broken.
    #[error(transparent)]
    Settings(#[from] SettingsError),
    /// The embedded theme tokens are broken.
    #[error(transparent)]
    Theme(#[from] ThemeError),
}

/// What changes while the app runs.
struct Live {
    settings: UiSettings,
    texts: Texts,
    face: Option<Arc<dyn KeyboardFace>>,
    store: Option<SettingsHandle>,
    sys: SysLook,
    notices: Notices,
    /// `Show` and `End` wakes that came before the waker.
    pending: Vec<Wake>,
    waker: Option<Arc<Waker>>,
    /// The app ended the UI.
    ended: bool,
    /// How the user left the keyboard.
    mode: Mode,
    /// The keyboard aside for a capture, and a stay that waits for its wake, after which the Qt thread answers it.
    aside: Option<aside::Aside>,
    stay: bool,
    /// The app's queue, until Quit ends it.
    requests: Option<Sender<Request>>,
}

impl Live {
    /// The state before the `ui` module starts on `host`: `settings`, the texts they pick, no face and no notice.
    fn new(settings: UiSettings, ports: &UiPorts, host: HostOs, requests: Sender<Request>) -> Self {
        Self {
            texts: Texts::new(&settings.language, "", &ports.look.ui_language(), host),
            settings,
            face: None,
            store: None,
            sys: ports.look.read(),
            notices: Notices::default(),
            pending: Vec::new(),
            waker: None,
            ended: false,
            mode: Mode::Shown,
            aside: None,
            stay: false,
            requests: Some(requests),
        }
    }
}

/// The shared UI state; the app makes one and hands it to the `ui` module and the bridges.
pub struct Hub {
    ports: UiPorts,
    /// The system the app runs on, which picks the per-host texts and icons (ADR-0065).
    host: HostOs,
    themes: Themes,
    /// Each bundled font family's files.
    font_files: FontFiles,
    live: Mutex<Live>,
    /// The tray icon while it shows; only the UI thread sets it.
    tray: Mutex<tray::TraySlot>,
    /// The font book and the files it holds; only the UI thread uses it.
    fonts: Mutex<fonts::Fonts>,
    /// The windows given a material, and whether the memory port refused a give-back.
    look: look::Kept,
    /// What the log said already that this system lacks.
    lacks: lacks::Lacks,
    /// Each sound's cue and turn.
    sounds: sound::Sounds,
    /// The pointer overlay's state.
    assist: assist::Assist,
    /// The scroll state and the box to outline.
    scroll: scroll::Scroll,
    /// The kernel's bus and the keyboard's wake handlers.
    heard: Mutex<bus::Heard>,
    /// The chip lane and the handle that sends its taps.
    words: Mutex<words::Words>,
    /// The clipboard panel and the history's folder.
    clip: clip::Clip,
    /// The Quick-fill panel and its object's waker.
    fill: fill::Fill,
    /// The selection strip.
    sel: sel::Sel,
    /// Voice typing's bar and panel, and its object's waker.
    voice: voice::Voice,
    /// Snip's windows, and its object's waker.
    snip: snip::Snip,
    /// The Settings window: where it stands, the writes that wait, and its object's waker.
    window: settings::Window,
    /// The answers later copies wait for.
    owed: asked::Owed,
}

impl Hub {
    /// A hub on `host`, on the `[ui]` defaults until the `ui` module starts, the guard's lift cap too, and the requests
    /// the app drains.
    ///
    /// # Errors
    /// `HubError` when the embedded defaults or theme tokens are broken.
    pub fn new(ports: UiPorts, host: HostOs) -> Result<(Arc<Self>, Receiver<Request>), HubError> {
        let (settings, (requests, drain)) = (UiSettings::from_defaults()?, mpsc::channel());
        let (themes, font_files) = (Themes::shipped()?.on(host), FontFiles::shipped()?);
        let sounds = sound::Sounds::new(&*ports.speaker, settings.sound_idle_ms);
        let live = Live::new(settings, &ports, host, requests);
        let hub = Self {
            ports,
            host,
            themes,
            font_files,
            live: Mutex::new(live),
            tray: Mutex::default(),
            fonts: Mutex::default(),
            look: look::Kept::default(),
            lacks: lacks::Lacks::default(),
            sounds,
            assist: assist::Assist::default(),
            scroll: scroll::Scroll::default(),
            heard: Mutex::default(),
            words: Mutex::default(),
            clip: clip::Clip::default(),
            fill: fill::Fill::default(),
            sel: sel::Sel::default(),
            voice: voice::Voice::default(),
            snip: snip::Snip::default(),
            window: settings::Window::default(),
            owed: asked::Owed::default(),
        };
        hub.cap_lifts();
        let hub = Arc::new(hub);
        hub.hear_scale();
        Ok((hub, drain))
    }

    fn lock(&self) -> MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes the `ui` module's settings, the keyboard face and the module's own settings handle; the keyboard's texts
    /// follow the layout's language, the speaker and the overlay follow the settings, the guard takes the lift cap, the
    /// clipboard, Quick-fill and Voice panels hear their rows, a shown strip or voice view is worded again, and
    /// prediction hears the lane's room. The keyboard's wake is heard from now on, after the face's.
    pub fn attach(
        self: &Arc<Self>,
        settings: UiSettings,
        face: Arc<dyn KeyboardFace>,
        store: SettingsHandle,
    ) {
        self.hear_keys();
        let system = self.ports.look.ui_language();
        let texts = Texts::new(&settings.language, &face.lang(), &system, self.host);
        let before = {
            let mut live = self.lock();
            live.texts = texts;
            live.face = Some(face);
            live.store = Some(store);
            std::mem::replace(&mut live.settings, settings)
        };
        self.ui_followed(&before);
        self.cap_lifts();
        self.clip_rows();
        self.fill_start();
        self.sel_reword();
        self.voice_start();
        self.tell_room();
        self.wake(Wake::Settings);
    }

    /// Lets the face, the handle and the keyboard's wake go when the `ui` module stops; the last settings stay.
    pub fn detach(&self) {
        self.unhear_keys();
        {
            let mut live = self.lock();
            live.face = None;
            live.store = None;
        }
        self.wake(Wake::Settings);
    }

    /// The system the app runs on, as it handed it over.
    #[must_use]
    pub const fn host(&self) -> HostOs {
        self.host
    }

    /// The `[ui]` settings now.
    #[must_use]
    pub fn settings(&self) -> UiSettings {
        self.lock().settings.clone()
    }

    /// Calls the waker, if any, outside the lock.
    fn wake(&self, what: Wake) {
        let waker = self.lock().waker.clone();
        if let Some(waker) = waker {
            waker(what);
        }
    }

    /// Saves `[ui]` `key` through the `ui` module's own handle, then `apply`s it; a save that failed still holds this
    /// run. False before the module starts, or when the value was refused.
    fn save_ui(&self, key: &str, value: Value, apply: impl FnOnce(&mut UiSettings)) -> bool {
        let Some(store) = self.lock().store.clone() else {
            return false;
        };
        match store.set(key, value) {
            Ok(()) | Err(WriteError::Unsaved) => {}
            Err(e) => {
                tracing::warn!(key, kind = e.kind(), "a [ui] value was refused");
                return false;
            }
        }
        apply(&mut self.lock().settings);
        true
    }
}

/// `value` as JSON; a value that cannot be written gives `null`.
pub(crate) fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| NULL.to_owned())
}

/// JSON for nothing.
pub(crate) const NULL: &str = "null";
