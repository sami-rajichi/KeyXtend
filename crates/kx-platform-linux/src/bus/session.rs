//! One session-bus connection, joined at the first call that needs it; the layouts, the shortcuts, the portal asks and
//! the power dialog each hold one.

use super::Ask;
use crate::x11::lock;
use std::sync::Mutex;
use std::time::Duration;
use zbus::connection::Builder;
use zbus::message::{Flags, Message};
use zbus::{Connection, DynamicType};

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

impl Ask {
    /// Sends this call with `body` and asks for no answer, so a slow program never holds us; `None` when it did not go.
    pub(crate) fn tell<B>(&self, bus: &Connection, body: &B) -> Option<()>
    where
        B: serde::Serialize + DynamicType,
    {
        let call = Message::method_call(self.path.as_str(), self.method.as_str())
            .destination(self.bus.as_str())
            .interface(self.interface.as_str())
            .with_flags(Flags::NO_REPLY_EXPECTED)
            .build(body)
            .ok()?;
        zbus::block_on(bus.send(&call)).ok()
    }
}
