//! The shortcuts service on Linux (P15): the table's keys pressed in the layout in use through the session's route, X11's
//! `XTest` or Wayland's EIS keyboard, KDE's history chord, and the file manager's home folder over D-Bus on both. No id
//! or key reaches a log.

use super::{Call, Desk, Here, Plan, TABLE, Table, file_uri, is_history, plan};
use crate::Desktop;
use crate::bus::Bus;
use crate::inject::Route;
use crate::keycodes::KEYCODES;
use crate::layouts::xkb::Xkb;
use crate::wayland::WaylandInput;
use kx_module_api::ports::{
    InjectError, KeyName, Scan, ShortcutError, ShortcutId, ShortcutInfo, Shortcuts,
};
use std::sync::Arc;
use std::time::Duration;
use zbus::message::{Flags, Message};

/// The shortcuts service: the compiled-in table for this desktop, sent to the app in front.
pub struct LinuxShortcuts {
    desk: Desk,
    route: Arc<dyn Route>,
    bus: Bus,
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
        Self::on(desktop, input.keyboard())
    }

    /// The service over `route`.
    fn on(desktop: Desktop, route: Arc<dyn Route>) -> Self {
        Self {
            desk: desktop.into(),
            route,
            bus: Bus::default(),
        }
    }

    /// Has the desktop do `call`.
    fn run(&self, t: &Table, call: Call) -> Result<(), ShortcutError> {
        match call {
            Call::Files => self.files(t).ok_or(ShortcutError::Failed),
        }
    }

    /// Asks the file manager to show the home folder; it answers nothing, so a slow start never blocks the keyboard.
    fn files(&self, t: &Table) -> Option<()> {
        let f = &t.files;
        let home = std::env::var_os(&f.home)?;
        let uri = file_uri(f, home.as_encoded_bytes())?;
        let bus = self.bus.get(Duration::from_millis(f.timeout_ms))?;
        let ask = Message::method_call(f.path.as_str(), f.method.as_str())
            .destination(f.bus.as_str())
            .interface(f.interface.as_str())
            .with_flags(Flags::NO_REPLY_EXPECTED)
            .build(&(vec![uri], ""))
            .ok()?;
        zbus::block_on(bus.send(&ask)).ok()
    }
}

impl Shortcuts for LinuxShortcuts {
    fn known(&self) -> Vec<ShortcutInfo> {
        TABLE
            .as_ref()
            .map(|t| t.known(self.desk))
            .unwrap_or_default()
    }

    fn send(&self, id: &ShortcutId, held: &[Scan]) -> Result<(), ShortcutError> {
        let t = TABLE.as_ref().ok_or(ShortcutError::Unknown)?;
        let codes = KEYCODES.as_ref().ok_or(ShortcutError::Failed)?;
        let latched: Vec<u8> = held.iter().filter_map(|&s| codes.x11(s)).collect();
        let (map, now) = self.route.read().ok_or(ShortcutError::Failed)?;
        let here = Here {
            desk: self.desk,
            map: &map,
            layout: now.group,
        };
        match plan(t, here, id, &latched)? {
            Plan::Keys(ops) => self.route.send(&ops).map_err(|e| match e {
                InjectError::Refused { sent, total } => ShortcutError::Refused { sent, total },
                InjectError::Unmappable => ShortcutError::Failed,
            }),
            Plan::Call(call) => self.run(t, call),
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
        };
        is_history(t, here, codes, held, key)
    }

    fn history_keys(&self) -> Option<Vec<KeyName>> {
        TABLE.as_ref()?.history_keys(self.desk)
    }
}
