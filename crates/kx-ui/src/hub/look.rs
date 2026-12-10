//! The look side of the hub: the look view QML draws, following the system look, the churn's theme step, the light or
//! dark switch, the backdrop, and the free memory a look change leaves, which goes back to the system (ADR-0023).

use super::{Hub, NULL, Wake, json};
use crate::plate::{Plate, plate_after};
use crate::settings::{Backdrop, UiSettings};
use kx_module_api::WriteError;
use kx_platform::ui::{SysLook, UiError, WatchGuard};
use kx_theme::{Mode, ModeChoice, look_view, mode_for};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use toml::Value;

/// What the look side keeps between calls.
#[derive(Default)]
pub(super) struct Kept {
    /// The titles of the windows a material was put behind, which a later None clears.
    backed: Mutex<Vec<String>>,
    /// True once the memory port refused a give-back, which warns only the first time.
    refused: AtomicBool,
}

/// The `[ui]` key of the theme.
const THEME_KEY: &str = "theme";
/// The `[ui]` key of the mode.
const MODE_KEY: &str = "mode";

/// A board row in the theme's single precision.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a keyboard row is tens of pixels, which f32 holds exactly enough"
)]
pub(super) fn narrow(row_px: f64) -> f32 {
    row_px as f32
}

impl Hub {
    /// The look to draw now, as JSON or `null` when the theme is missing, with its theme's fonts loaded first so QML
    /// picks families Qt has; call it on the Qt thread. The accent is checked on the face's board row, so it waits.
    #[must_use]
    pub fn look_json(&self) -> String {
        let (choice, sys, face) = {
            let live = self.lock();
            (live.settings.choice(), live.sys, live.face.clone())
        };
        let _ = self.load_theme(&choice.theme);
        let row = face.map(|f| narrow(f.row_px()));
        let view = look_view(&self.themes, &choice, &sys, row);
        view.map_or_else(|| NULL.to_owned(), |v| json(&v))
    }

    /// Takes a new system look, as the watch reports it from any thread; a new pointer size wakes the overlay too.
    pub fn set_sys(&self, sys: SysLook) {
        let before = std::mem::replace(&mut self.lock().sys, sys);
        self.wake(Wake::Look);
        if before.pointer_px != sys.pointer_px {
            self.pointer_sized();
        }
    }

    /// Follows the system look until the guard drops; the watch holds the hub weakly.
    ///
    /// # Errors
    /// `UiError` when the system will not report changes; the look stays as read at start.
    pub fn watch(self: &Arc<Self>) -> Result<WatchGuard, UiError> {
        let hub = Arc::downgrade(self);
        self.ports.look.watch(Box::new(move |sys| {
            if let Some(hub) = hub.upgrade() {
                hub.set_sys(sys);
            }
        }))
    }

    /// Shows the next shipped theme and saves it, as the debug churn steps the themes; false when it did not change.
    /// Its fonts load as QML reads the look, and the last theme's stay until `drop_fonts`.
    pub fn step_theme(&self) -> bool {
        let now = self.lock().settings.theme.clone();
        let list = &self.themes.list;
        let at = list.iter().position(|t| t.look.id == now);
        let next = at.map_or(0, |i| (i + 1) % list.len().max(1));
        let Some(id) = list.get(next).map(|t| t.look.id.clone()) else {
            return false;
        };
        self.save(THEME_KEY, Value::String(id.clone()), |s| s.theme = id)
    }

    /// How many themes the churn steps through.
    #[must_use]
    pub fn theme_count(&self) -> usize {
        self.themes.list.len()
    }

    /// Switches to light or dark, the other one from what shows now, and saves it; false when it did not change.
    pub fn flip_mode(&self) -> bool {
        let (choice, sys) = {
            let live = self.lock();
            (live.settings.mode, live.sys)
        };
        let mode = match mode_for(choice, &sys) {
            Mode::Dark => ModeChoice::Light,
            Mode::Light => ModeChoice::Dark,
        };
        let Ok(value) = Value::try_from(mode) else {
            return false;
        };
        self.save(MODE_KEY, value, |s| s.mode = mode)
    }

    /// Puts the chosen backdrop behind window `title` in the mode shown, on the UI thread once the window shows; true
    /// when the plate may be see-through. None asks the port only while a window has a material, and clears every one,
    /// as a title follows the language.
    pub fn backdrop(&self, title: &str) -> bool {
        let (settings, sys) = {
            let live = self.lock();
            (live.settings.clone(), live.sys)
        };
        let kind = settings.backdrop.kind();
        let Some(others) = self.backed(title, settings.backdrop != Backdrop::None) else {
            return false;
        };
        let dark = mode_for(settings.mode, &sys) == Mode::Dark;
        let tried = self.ports.backdrop.apply(title, kind, dark);
        if let Err(e) = tried {
            tracing::warn!(error = %e, "backdrop refused; the plate stays solid");
        }
        for other in others {
            // A window renamed since has gone by its old title, which leaves nothing to clear.
            if let Err(e) = self.ports.backdrop.apply(&other, kind, dark) {
                tracing::debug!(error = %e, "an earlier backdrop's window is gone or renamed");
            }
        }
        plate_after(kind, tried) == Plate::SeeThrough
    }

    /// Notes whether window `title` now gets a `material`: `None` when the port need not be asked, as for None while no
    /// window has one; else the other titles given one, which a None clears too and forgets.
    fn backed(&self, title: &str, material: bool) -> Option<Vec<String>> {
        let mut backed = self
            .look
            .backed
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if material {
            if !backed.iter().any(|t| t == title) {
                backed.push(title.to_owned());
            }
            return Some(Vec::new());
        }
        if backed.is_empty() {
            return None;
        }
        let all = std::mem::take(&mut *backed);
        Some(all.into_iter().filter(|t| t != title).collect())
    }

    /// Gives the heaps' free pages back to the system, once every window dropped what it cached for the last look
    /// (ADR-0023). A refusal warns only the first time and stops nothing.
    pub fn decommit(&self) {
        let Err(e) = self.ports.memory.decommit() else {
            return;
        };
        if !self.look.refused.swap(true, Ordering::Relaxed) {
            tracing::warn!(error = %e, "free memory could not go back to the system");
        }
    }

    /// Saves `[ui]` `key` through the module's own handle, then `apply`s it; a save that failed still holds this run.
    fn save(&self, key: &str, value: Value, apply: impl FnOnce(&mut UiSettings)) -> bool {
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
        self.wake(Wake::Look);
        true
    }
}
