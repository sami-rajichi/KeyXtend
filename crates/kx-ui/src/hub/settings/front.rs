//! The Settings window as a window (ADR-0064): the title the guard spares it by, the header's names, Minimise's
//! give-back, and the place the user moved it to, kept in `[ui]` so it opens there next time.

use super::view;
use crate::hub::{Hub, json};
use crate::i18n::keys::WINDOW_SETTINGS;
use crate::settings::PLACE_KEYS;
use kx_module_api::WriteError;
use kx_module_api::ports::Point;

impl Hub {
    /// The Settings window's title in the keyboard's language.
    #[must_use]
    pub fn settings_title(&self) -> String {
        self.i18n().text(WINDOW_SETTINGS)
    }

    /// The title QML gives the window now; the hub keeps it as the one the window carries, which the guard spares, as a
    /// new language lands before QML reads it.
    #[must_use]
    pub fn settings_title_shown(&self) -> String {
        let title = self.settings_title();
        self.window().title = Some(title.clone());
        title
    }

    /// The title the window carries: the last one QML was given, else the keyboard's language's.
    pub(in crate::hub) fn settings_title_carried(&self) -> String {
        let carried = self.window().title.clone();
        carried.unwrap_or_else(|| self.settings_title())
    }

    /// Whether the window is open: QML said it opened and has not closed it since.
    #[must_use]
    pub fn settings_is_open(&self) -> bool {
        self.window().open
    }

    /// The header's buttons' names as JSON `{minimise, close, grip}`, which hold before the desk too.
    #[must_use]
    pub fn settings_head(&self) -> String {
        json(&view::head(&self.i18n()))
    }

    /// The window is about to minimise: the focus goes back as on Close, while the writes keep their quiet. Call it
    /// while the window still has the focus.
    pub fn settings_minimised(&self) {
        self.ports.guard.give_back(None);
    }

    /// Where the user last put the window, as JSON `{x, y}` in physical pixels, or `null` before any move.
    #[must_use]
    pub fn settings_spot(&self) -> String {
        json(&self.lock().settings.settings_place())
    }

    /// The user moved the window to `at`, physical pixels: the place is saved through the `ui` module's handle and
    /// holds this run even when the save failed. Nothing happens before the module starts; a refusal logs the keys.
    pub fn settings_moved(&self, at: Point) {
        let (before, store) = {
            let live = self.lock();
            (live.settings.clone(), live.store.clone())
        };
        let Some(store) = store else {
            return;
        };
        let mut after = before.clone();
        after.place_settings(at);
        // The error may quote a value, so only the keys log.
        let Ok(changes) = after.changes_from(&before) else {
            tracing::warn!(keys = ?PLACE_KEYS, "the Settings window's place could not be written");
            self.lock().settings.place_settings(at);
            return;
        };
        match store.set_all(changes) {
            Ok(()) | Err(WriteError::Unsaved) => self.lock().settings.place_settings(at),
            Err(e) => tracing::warn!(kind = e.kind(), "the Settings window's place was refused"),
        }
    }
}
