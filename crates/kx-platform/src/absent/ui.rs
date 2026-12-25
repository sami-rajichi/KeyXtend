//! The UI ports where the system has none yet: no guard, screen, look, backdrop, tray, taskbar button, sound, reveal,
//! Esc watch, open apps, start at sign-in or alert; one copy runs unchecked, and no run is hidden.

use super::NOT_BUILT;
use crate::ui::{
    Alert, AlertText, AppsAsk, Asked, Backdrop, BackdropKind, Claim, Clip, ClipId, Command,
    EscWatch, FocusToken, Handed, Hidden, HiddenCopy, HiddenError, Instance, Memory, OnEsc, OnTray,
    OpenApp, OpenApps, Probe, Reveal, RevealError, Running, Screens, SignIn, SignInState, Speaker,
    SpeakerConfig, SysLook, SystemLook, TaskButton, Tray, TrayIcon, TrayImage, UiError, WatchGuard,
    Watched, WindowGuard,
};
use kx_module_api::ports::{Point, Rect, Screen};
use std::path::Path;
use std::time::Duration;

/// The refusal of a call no system part answers.
const REFUSED: UiError = UiError::Refused(NOT_BUILT);

/// Guards no window: each call is refused, and no other app's window is known.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWindowGuard;

impl WindowGuard for NoWindowGuard {
    fn guard_own(&self, _: &[&str], _: Option<&str>) -> Result<usize, UiError> {
        Err(REFUSED)
    }

    fn shape(&self, _: &str, _: &[Rect]) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn lift_alone(&self, _: &str) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn watch_entries(&self, _: &str) -> Result<Watched, UiError> {
        Err(REFUSED)
    }

    fn unwatch_entries(&self, _: &str) {}

    fn lay_under(&self, _: &str, _: &str) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn lay_low(&self, _: &str) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn mark_pages(&self, _: &str) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn shield(&self, _: &str, _: bool) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn last_front(&self) -> Option<FocusToken> {
        None
    }

    fn give_back(&self, _: Option<&str>) {}

    fn cap_lifts(&self, _: u32, _: Duration) {}
}

/// Knows no screen and cannot say where the pointer is.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoScreens;

impl Screens for NoScreens {
    fn work_areas(&self) -> Vec<Screen> {
        Vec::new()
    }

    fn cursor(&self) -> Result<Point, UiError> {
        Err(REFUSED)
    }
}

/// The default look, never changing, in an unknown display language.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLook;

impl SystemLook for NoLook {
    fn read(&self) -> SysLook {
        SysLook::default()
    }

    fn watch(&self, _: Box<dyn Fn(SysLook) + Send>) -> Result<WatchGuard, UiError> {
        Err(REFUSED)
    }

    fn ui_language(&self) -> String {
        String::new()
    }
}

/// Draws no material: the UI's solid plate stays, and asking for none is no error.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoBackdrop;

impl Backdrop for NoBackdrop {
    fn apply(&self, _: &str, kind: BackdropKind, _: bool) -> Result<(), UiError> {
        match kind {
            BackdropKind::None => Ok(()),
            BackdropKind::Mica | BackdropKind::Acrylic => Err(REFUSED),
        }
    }
}

/// One copy runs unchecked: every claim is granted, and a later copy knows it reaches no running one.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoInstance;

impl Instance for NoInstance {
    fn claim(&self) -> Result<Box<dyn Claim>, Running> {
        Ok(Box::new(NoInstance))
    }

    fn hand(&self, _: Command) -> Result<Box<dyn Handed>, UiError> {
        Err(UiError::NoWindow)
    }

    fn end_stuck(&self, _: Duration) -> Result<(), UiError> {
        Err(UiError::NoWindow)
    }

    fn reaches(&self) -> bool {
        false
    }
}

impl Claim for NoInstance {
    fn listen(&mut self, _: Box<dyn Fn(Asked) + Send>) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn deafen(&mut self) {}
}

/// No tray: no picture side, and no icon shows.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoTray;

impl Tray for NoTray {
    fn icon_px(&self) -> u32 {
        0
    }

    fn show(&self, _: &TrayImage, _: &str, _: OnTray) -> Result<Box<dyn TrayIcon>, UiError> {
        Err(REFUSED)
    }
}

/// No taskbar button of its own: the window shows as the system shows any.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoTaskButton;

impl TaskButton for NoTaskButton {
    fn dress(&self, _: &str, _: &TrayImage) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn undress(&self, _: &str) {}
}

/// Gives nothing back, as the port's default does.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoMemory;

impl Memory for NoMemory {}

/// Plays nothing and never fails.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSpeaker;

impl Speaker for NoSpeaker {
    fn prepare(&self, _: Vec<Clip>, _: SpeakerConfig) {}

    fn play(&self, _: ClipId, _: f32) {}
}

/// No file manager shows a folder.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoReveal;

impl Reveal for NoReveal {
    fn show(&self, _: &Path) -> Result<(), RevealError> {
        Err(RevealError::Refused(NOT_BUILT))
    }
}

/// Hears no Esc; the bar's Close and our keyboard's Esc stay the way out.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEsc;

impl EscWatch for NoEsc {
    fn watch(&self, _: OnEsc) -> Result<WatchGuard, UiError> {
        Err(REFUSED)
    }
}

/// Lists no open app.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoApps;

impl OpenApps for NoApps {
    fn list(&self, _: AppsAsk) -> Vec<OpenApp> {
        Vec::new()
    }
}

/// No run is hidden, and no hidden copy is there to list or delete.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoHidden;

impl Hidden for NoHidden {
    fn probe(&self, _: &Path) -> Result<Probe, HiddenError> {
        Ok(Probe::Normal)
    }

    fn copies(&self) -> Result<Vec<HiddenCopy>, HiddenError> {
        Ok(Vec::new())
    }

    fn remove(&self, _: &HiddenCopy) -> Result<(), HiddenError> {
        Err(HiddenError::Refused)
    }
}

/// No message window: a start that cannot come up tells only standard error and the log.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoAlert;

impl Alert for NoAlert {
    fn offered(&self) -> bool {
        false
    }

    fn language(&self) -> String {
        String::new()
    }

    fn show(&self, _: &AlertText) -> Result<(), UiError> {
        Err(REFUSED)
    }
}

/// No start at sign-in: Settings hides its row, and each call is refused.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSignIn;

impl SignIn for NoSignIn {
    fn offered(&self) -> bool {
        false
    }

    fn state(&self) -> Result<SignInState, UiError> {
        Err(REFUSED)
    }

    fn add(&self) -> Result<(), UiError> {
        Err(REFUSED)
    }

    fn remove(&self) -> Result<(), UiError> {
        Err(REFUSED)
    }
}
