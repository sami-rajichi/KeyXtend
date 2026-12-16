//! The shortcuts service on macOS: the table's keys posted in the layout in use, and the places Finder opens. No id or
//! key reaches a log.

use super::{Call, Plan, TABLE, Table};
use crate::inject::{events, post};
use crate::keycodes::{Code, KEYCODES};
use crate::layouts::{self, Layouts, Tis};
use crate::open;
use kx_module_api::ports::{
    InjectError, KeyName, Scan, ShortcutError, ShortcutId, ShortcutInfo, Shortcuts,
};
use std::path::PathBuf;
use std::sync::Arc;

/// The shortcuts service: the compiled-in table, sent to the app in front.
pub struct MacShortcuts {
    layouts: Arc<Layouts<Tis>>,
}

impl MacShortcuts {
    /// The service over the process's one set of layouts.
    #[must_use]
    pub fn new() -> Self {
        Self {
            layouts: layouts::shared(),
        }
    }
}

impl Default for MacShortcuts {
    fn default() -> Self {
        Self::new()
    }
}

/// Where `call` goes.
fn place(t: &Table, call: Call) -> Option<PathBuf> {
    match call {
        Call::Files => std::env::var_os(&t.places.home).map(PathBuf::from),
        Call::Monitor => Some(t.places.monitor.clone()),
    }
}

impl Shortcuts for MacShortcuts {
    fn known(&self) -> Vec<ShortcutInfo> {
        let there = |t: &Table, call| place(t, call).is_some_and(|p| p.is_dir());
        TABLE
            .as_ref()
            .map(|t| t.known(|call| there(t, call)))
            .unwrap_or_default()
    }

    fn send(&self, id: &ShortcutId, held: &[Scan]) -> Result<(), ShortcutError> {
        let t = TABLE.as_ref().ok_or(ShortcutError::Unknown)?;
        let codes = KEYCODES.as_ref().ok_or(ShortcutError::Failed)?;
        let seen = self.layouts.seen();
        let latched: Vec<Code> = held
            .iter()
            .filter_map(|&s| codes.code(s, seen.iso))
            .collect();
        let map = &seen.typing().ok_or(ShortcutError::Failed)?.map;
        match t.plan(map, id, &latched)? {
            Plan::Keys(ops) => post(&events(codes, ops)).map_err(|e| match e {
                InjectError::Refused { sent, total } => ShortcutError::Refused { sent, total },
                InjectError::Unmappable => ShortcutError::Failed,
            }),
            Plan::Call(call) => {
                let opened = place(t, call).is_some_and(|p| open::folder(&p));
                opened.then_some(()).ok_or(ShortcutError::Failed)
            }
        }
    }

    /// macOS has no clipboard-history chord.
    fn is_history(&self, _: &[Scan], _: Scan) -> bool {
        false
    }

    fn history_keys(&self) -> Option<Vec<KeyName>> {
        None
    }
}
