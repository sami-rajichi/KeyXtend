//! The one queue and the one flush (ADR-0063): a change waits once its owner's check takes it, and each
//! owner's due changes go as one write, `[ui]`'s through the module's own handle, the rest as `Request::SetValues`.
//! A Save button could call the flush in place of the timer; logs name keys only.

use super::State;
use crate::hub::{Hub, Request, Wake};
use crate::settings::UiSettings;
use kx_module_api::ports::SettingsDesk;
use kx_module_api::{ModuleId, Mono, WriteError, parse_as};
use std::time::Duration;
use toml::{Table, Value};

impl State {
    /// Queues `key` = `value` for `owner` at `now` when `desk`'s check takes it over the changes that wait, which
    /// clears the owner's last refusal; false when the check refuses it.
    pub(super) fn queue(
        &mut self,
        desk: &dyn SettingsDesk,
        owner: ModuleId,
        key: String,
        value: Value,
        now: Mono,
    ) -> bool {
        let mut all = self.pending.over(owner);
        all.insert(key.clone(), value.clone());
        if desk.try_values(owner, &all).is_err() {
            return false;
        }
        self.refused = self.refused.take().filter(|(o, _)| *o != owner);
        self.pending.put(owner, key, value, now);
        true
    }
}

impl Hub {
    /// Writes the changes due: every owner's with `all`, else those quiet for `[ui] apply_ms`. A write sent to the app
    /// shows until the app drains it; a `[ui]` write refused keeps the saved values and says why on its rows.
    pub(in crate::hub) fn settings_flush(&self, all: bool) {
        let quiet = self.quiet();
        let (ui, others) = {
            let mut s = self.window();
            let Some(clock) = s.clock.clone() else {
                return;
            };
            let (ui, others): (Vec<_>, Vec<_>) = s
                .pending
                .take(clock.now(), quiet, all)
                .into_iter()
                .partition(|(owner, _)| *owner == crate::ID);
            // Noted before they go, so the app's drain always finds them.
            for (owner, values) in &others {
                s.pending.sent(*owner, values.clone());
            }
            (ui.into_iter().next().map(|(_, values)| values), others)
        };
        for (owner, values) in others {
            if !self.ask(Request::SetValues { owner, values }) {
                self.window().pending.drained(owner);
            }
        }
        if let Some(values) = ui {
            self.settings_save(values);
        }
    }

    /// Sends `request` to the app's queue under the hub's lock, which never blocks, so none lands after Quit; false
    /// once the queue ended. It takes `lock()`, which goes before `window()`, so never call it holding `window()`.
    pub(in crate::hub) fn ask(&self, request: Request) -> bool {
        let live = self.lock();
        live.requests
            .as_ref()
            .is_some_and(|r| r.send(request).is_ok())
    }

    /// How long an owner's changes stay quiet before they go: `[ui] apply_ms`.
    pub(super) fn quiet(&self) -> Duration {
        Duration::from_millis(self.lock().settings.apply_ms.into())
    }

    /// Writes `[ui]` `values` through the module's own handle, then applies them; one the file could not keep still
    /// holds this run, and the kernel says so once.
    fn settings_save(&self, values: Table) {
        let Some(store) = self.lock().store.clone() else {
            return;
        };
        match store.set_all(values.clone()) {
            Ok(()) | Err(WriteError::Unsaved) => self.ui_applied(&values),
            Err(e) => {
                let keys: Vec<&String> = values.keys().collect();
                tracing::warn!(?keys, kind = e.kind(), "a [ui] change was refused");
                self.window().refused = Some((crate::ID, values));
                self.settings_reword();
            }
        }
    }

    /// Lays `values` over the `[ui]` settings now, as the module's next start would read them: the speaker, the
    /// overlay, the lift cap, the keyboard's language and the lane's room follow, and the UI reads everything again.
    fn ui_applied(&self, values: &Table) {
        let (before, face) = {
            let mut live = self.lock();
            let Some(next) = laid(&live.settings, values) else {
                let keys: Vec<&String> = values.keys().collect();
                tracing::warn!(?keys, "a saved [ui] change could not be read back");
                return;
            };
            let before = std::mem::replace(&mut live.settings, next);
            (before, live.face.clone())
        };
        self.ui_followed(&before);
        self.cap_lifts();
        self.tell_room();
        if let Some(face) = face {
            self.follow(&*face);
        }
        self.wake(Wake::Settings);
    }

    /// Follows the `[ui]` settings from `before` to now, live or at the module's start: a new idle time prepares the
    /// speaker again, and a new ring or badge switch wakes the overlay.
    pub(in crate::hub) fn ui_followed(&self, before: &UiSettings) {
        let now = self.settings();
        self.idle_changed(before.sound_idle_ms, now.sound_idle_ms);
        self.effects_changed(before, &now);
    }
}

/// `settings` with `values` laid over them; `None` when the result does not read.
fn laid(settings: &UiSettings, values: &Table) -> Option<UiSettings> {
    let Ok(Value::Table(mut table)) = Value::try_from(settings) else {
        return None;
    };
    table.extend(values.clone());
    parse_as(&table).ok()
}
