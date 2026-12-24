//! The hub with fake ports and a fake face: settings, texts, notices, requests, face actions, the guard, the look, the
//! sounds, the pointer overlay, the scroll pad, the chip lane, the panels, the selection strip, voice typing, Snip and
//! the Settings window.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "these helpers run only in tests, where a failed setup should fail the test"
)]

#[path = "../shared/about.rs"]
mod about;
mod app;
mod asked;
mod assist;
#[path = "../shared/board.rs"]
mod board;
mod cap;
mod clip;
mod drawn;
mod effects;
mod face;
mod fill;
mod fonts;
mod held;
mod lacks;
mod lifecycle;
mod lights;
mod logs;
mod look;
mod memory;
mod module;
mod notices;
#[path = "../shared/pages.rs"]
mod pages;
mod picks;
mod ports;
#[path = "../shared/rule.rs"]
mod rule;
mod scale;
mod scroll;
mod sel;
mod settings;
mod simple;
mod snip;
// Without `qt` the sound table is empty, so these tests would check no play.
#[cfg(feature = "qt")]
mod sound;
mod spots;
#[path = "../shared/suggest.rs"]
mod suggest;
mod texts;
mod tray;
mod voice;
mod words;

use kx_module_api::ports::{
    FaceAction, FaceError, FaceReply, FaceShortcut, KeyboardFace, KeyboardFaceKey, Rect, Screen,
    ShortcutId,
};
use kx_module_api::{HostOs, ModuleId, Notice, ServiceKey, keys};
use kx_platform_fake::{
    FakeBackdrop, FakeEscWatch, FakeMemory, FakeOpenApps, FakeReveal, FakeScreens, FakeSignIn,
    FakeSpeaker, FakeSystemLook, FakeTaskButton, FakeTray, FakeWindowGuard,
};
use kx_test_support::host::FakeHost;
use kx_ui::{Hub, MANIFEST, Request, Wake};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};

/// A face that records every action, answers with the reply the test chose and shows a layout in the language set.
#[derive(Default)]
struct FakeFace {
    acts: Mutex<Vec<FaceAction>>,
    reply: Mutex<Option<Result<FaceReply, FaceError>>>,
    lang: Mutex<String>,
    state: Mutex<Option<String>>,
    /// The shortcuts it lists, by id, in order.
    known: Mutex<Vec<String>>,
    /// The page size each state read asked for, oldest first.
    rows: Mutex<Vec<usize>>,
    /// Its layouts' languages, in the language key's order.
    langs: Mutex<Vec<String>>,
}

impl FakeFace {
    /// Every action so far, oldest first.
    fn acts(&self) -> Vec<FaceAction> {
        self.acts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Answers later actions with `reply`.
    fn answer(&self, reply: Result<FaceReply, FaceError>) {
        *self.reply.lock().unwrap_or_else(PoisonError::into_inner) = Some(reply);
    }

    /// Shows a layout in language `iso` from now on.
    fn set_lang(&self, iso: &str) {
        iso.clone_into(&mut self.lang.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// Answers `state_json` with `json` from now on.
    fn set_state(&self, json: String) {
        *self.state.lock().unwrap_or_else(PoisonError::into_inner) = Some(json);
    }

    /// Lists shortcuts `ids` from now on, named and drawn as the keyboard's layer does.
    fn set_known(&self, ids: &[&str]) {
        let ids = ids.iter().map(|&id| id.to_owned()).collect();
        *self.known.lock().unwrap_or_else(PoisonError::into_inner) = ids;
    }

    /// Has layouts in languages `isos`, in order, from now on.
    fn set_langs(&self, isos: &[&str]) {
        let isos = isos.iter().map(|&iso| iso.to_owned()).collect();
        *self.langs.lock().unwrap_or_else(PoisonError::into_inner) = isos;
    }

    /// The page size each state read asked for since the last call.
    fn reads(&self) -> Vec<usize> {
        std::mem::take(&mut *self.rows.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl KeyboardFace for FakeFace {
    fn board_json(&self) -> String {
        r#"{"board":1}"#.to_owned()
    }

    fn state_json(&self, rows: usize) -> String {
        self.rows
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(rows);
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.clone().unwrap_or_else(|| r#"{"state":1}"#.to_owned())
    }

    fn lang(&self) -> String {
        self.lang
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn langs(&self) -> Vec<String> {
        self.langs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn row_px(&self) -> f64 {
        f64::from(board::row())
    }

    fn shortcuts(&self) -> Vec<FaceShortcut> {
        let known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let listed = |id: &String| FaceShortcut {
            id: ShortcutId::new(id).unwrap(),
            name: format!("shortcut.{id}"),
            icon: format!("shortcuts.{id}"),
        };
        known.iter().map(listed).collect()
    }

    fn act(&self, action: FaceAction) -> Result<FaceReply, FaceError> {
        self.acts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(action);
        let reply = *self.reply.lock().unwrap_or_else(PoisonError::into_inner);
        reply.unwrap_or(Ok(FaceReply::default()))
    }
}

/// The fakes behind the hub's ports.
struct Fakes {
    /// The fake window guard.
    guard: Arc<FakeWindowGuard>,
    /// The fake screens and pointer.
    screens: Arc<FakeScreens>,
    /// The fake system look.
    look: Arc<FakeSystemLook>,
    /// The fake backdrop.
    backdrop: Arc<FakeBackdrop>,
    /// The fake tray.
    tray: Arc<FakeTray>,
    /// The fake taskbar, where only Settings has a button.
    task: Arc<FakeTaskButton>,
    /// The fake memory port.
    memory: Arc<FakeMemory>,
    /// The fake speaker.
    speaker: Arc<FakeSpeaker>,
    /// The fake file manager.
    reveal: Arc<FakeReveal>,
    /// The hand's Esc, which a test presses.
    esc: Arc<FakeEscWatch>,
    /// The apps open now, for Settings.
    apps: Arc<FakeOpenApps>,
    /// The system's start at sign-in, with no entry until a test or a click adds one.
    sign_in: Arc<FakeSignIn>,
}

/// The hub over its fakes, which read as the rig's own; the requests it sends and the wakes it gave.
struct Rig {
    /// The hub under test.
    hub: Arc<Hub>,
    /// The requests it sends the app.
    requests: Receiver<Request>,
    /// The fakes it runs over.
    fakes: Fakes,
    /// Every wake the hub gave.
    wakes: Arc<Mutex<Vec<Wake>>>,
}

/// The module the failure notices name.
const KEYBOARD: ModuleId = ModuleId::new("keyboard");

/// The fake tray's picture side.
const TRAY_PX: u32 = 20;

/// The kernel's notice for a failed keyboard module, which offers Try again.
fn failed() -> Notice {
    Notice::about(keys::MODULE_FAILED, KEYBOARD)
}

/// Windows' 100 % DPI, the main screen's.
const DPI: u32 = 96;

/// A 100 % primary screen with a taskbar.
fn main_screen() -> Screen {
    let rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1040,
    };
    Screen {
        rect,
        dpi: DPI,
        primary: true,
    }
}

impl Rig {
    /// The wakes so far, which it forgets.
    fn wakes(&self) -> Vec<Wake> {
        std::mem::take(&mut *self.wakes.lock().unwrap())
    }

    /// Attaches `face` with the `[ui]` defaults and a handle on `host`'s sink.
    fn attach(&self, face: Arc<FakeFace>, host: &mut FakeHost) {
        let settings = kx_ui::UiSettings::from_defaults().unwrap();
        self.hub.attach(settings, face, host.handle());
    }

    /// A rig with a fake face attached, and the host behind its settings handle.
    fn with_face() -> (Self, Arc<FakeFace>, FakeHost) {
        Self::with_face_on(HostOs::Windows)
    }

    /// The same on system `os`.
    fn with_face_on(os: HostOs) -> (Self, Arc<FakeFace>, FakeHost) {
        let rig = Self::on(os);
        let face = Arc::new(FakeFace::default());
        let mut host = FakeHost::new(&MANIFEST);
        rig.attach(Arc::clone(&face), &mut host);
        rig.wakes();
        (rig, face, host)
    }
}

/// Stores `face` in `host` as the keyboard face service, behind its gate, and grants the gate as the kernel would.
fn provide(host: &mut FakeHost, face: Arc<FakeFace>) {
    let face: Arc<dyn KeyboardFace> = face;
    let stored = (KeyboardFaceKey::CAPABILITY, Box::new(face) as _);
    host.services.insert(KeyboardFaceKey::ID, stored);
    host.granted.extend(KeyboardFaceKey::CAPABILITY);
}
