//! One session-bus connection, joined at the first call that needs it; the layouts and the shortcuts each hold one.

use crate::x11::lock;
use std::sync::Mutex;
use std::time::Duration;
use zbus::Connection;
use zbus::connection::Builder;

/// The session bus, joined once.
#[derive(Default)]
pub(crate) struct Bus(Mutex<Option<Connection>>);

impl Bus {
    /// The session bus, joined now when it is not yet, each method call waiting at most `wait`; `None` without one.
    pub(crate) fn get(&self, wait: Duration) -> Option<Connection> {
        let mut kept = lock(&self.0);
        if let Some(bus) = kept.as_ref() {
            return Some(bus.clone());
        }
        let made = zbus::block_on(Builder::session().method_timeout(wait).build()).ok()?;
        *kept = Some(made.clone());
        Some(made)
    }
}
