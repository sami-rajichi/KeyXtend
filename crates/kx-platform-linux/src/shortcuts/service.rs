//! The shortcuts service on Linux (P15): the table's keys pressed in the layout in use through the session's route, X11's
//! `XTest` or Wayland's EIS keyboard, KDE's history chord, and the calls the desktop does without keys. No id or key
//! reaches a log.

use super::calls::{Calls, able};
use super::plan::{Here, Plan, is_history, plan};
use super::{Desk, TABLE};
use crate::inject::Route;
use crate::keycodes::KEYCODES;
use crate::layouts::xkb::Xkb;
use crate::wayland::WaylandInput;
use crate::{Desktop, a11y};
use kx_module_api::ports::{
    InjectError, KeyName, Scan, ShortcutError, ShortcutId, ShortcutInfo, Shortcuts,
};
use std::sync::Arc;

/// The shortcuts service: the compiled-in table for this desktop, sent to the app in front.
pub struct LinuxShortcuts {
    desk: Desk,
    route: Arc<dyn Route>,
    calls: Calls,
}

impl LinuxShortcuts {
    /// The service for `desktop`'s shortcuts on X11; it connects at its first send.
    #[must_use]
    pub fn new(desktop: Desktop) -> Self {
        Self::on(desktop, Arc::new(Xkb::default()))
    }

    /// The service for `desktop`'s shortcuts on Wayland, pressed on `input`'s keyboard.
    #[must_use]
    pub fn wayland(desktop: Desktop, input: &WaylandInput) -> Self {
        Self::on(desktop, input.route())
    }

    /// The service over `route`.
    fn on(desktop: Desktop, route: Arc<dyn Route>) -> Self {
        Self {
            desk: desktop.into(),
            route,
            calls: Calls::default(),
        }
    }
}

impl Shortcuts for LinuxShortcuts {
    fn known(&self) -> Vec<ShortcutInfo> {
        TABLE
            .as_ref()
            .map(|t| t.known(self.desk, |call| able(t, call)))
            .unwrap_or_default()
    }

    fn send(&self, id: &ShortcutId, held: &[Scan]) -> Result<(), ShortcutError> {
        let t = TABLE.as_ref().ok_or(ShortcutError::Unknown)?;
        let codes = KEYCODES.as_ref().ok_or(ShortcutError::Failed)?;
        let latched: Vec<u8> = held.iter().filter_map(|&s| codes.x11(s)).collect();
        self.route.wake();
        let (map, now) = self.route.read().ok_or(ShortcutError::Failed)?;
        let here = Here {
            desk: self.desk,
            map: &map,
            layout: now.group,
            spare: self.route.spare(),
            terminal: a11y::terminal(),
        };
        match plan(t, here, id, &latched)? {
            Plan::Keys(ops) => self.route.send(&ops).map_err(|e| match e {
                InjectError::Refused { sent, total } => ShortcutError::Refused { sent, total },
                InjectError::Unmappable => ShortcutError::Failed,
            }),
            Plan::Call(call) => self.calls.run(t, call).ok_or(ShortcutError::Failed),
        }
    }

    fn is_history(&self, held: &[Scan], key: Scan) -> bool {
        let (Some(t), Some(codes)) = (TABLE.as_ref(), KEYCODES.as_ref()) else {
            return false;
        };
        let Some((map, now)) = self.route.read() else {
            return false;
        };
        let here = Here {
            desk: self.desk,
            map: &map,
            layout: now.group,
            spare: None,
            terminal: false,
        };
        is_history(t, here, codes, held, key)
    }

    fn history_keys(&self) -> Option<Vec<KeyName>> {
        TABLE.as_ref()?.history_keys(self.desk)
    }
}
