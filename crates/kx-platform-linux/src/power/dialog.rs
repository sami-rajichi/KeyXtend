//! The call that opens the desktop's power dialog. The bus first says the dialog's program is there, starting KDE's;
//! the ask itself waits for no answer, as GNOME gives one only once the dialog closes.

use super::TABLE;
use crate::Desktop;
use crate::bus::{Ask, Bus};
use kx_module_api::ports::{PowerDialog, PowerError};
use zbus::Connection;
use zbus::fdo::{self, DBusProxy};
use zbus::names::WellKnownName;

/// The desktop's own power dialog.
pub struct LinuxPower {
    desktop: Desktop,
    bus: Bus,
}

impl LinuxPower {
    /// The dialog of `desktop`; it joins the session bus at its first open.
    #[must_use]
    pub fn new(desktop: Desktop) -> Self {
        Self {
            desktop,
            bus: Bus::default(),
        }
    }
}

impl PowerDialog for LinuxPower {
    fn open(&self) -> Result<(), PowerError> {
        let t = TABLE.as_ref().ok_or(PowerError::Unavailable)?;
        let ask = t.ask(self.desktop).ok_or(PowerError::Unavailable)?;
        let bus = self.bus.get(t.wait()).ok_or(PowerError::Unavailable)?;
        zbus::block_on(ready(&bus, ask)).map_err(|e| refusal(&e))?;
        ask.tell(&bus, &()).ok_or(PowerError::Failed)
    }
}

/// Has the bus say the program that answers `ask` runs, else start it. The bus only starts names that have a starter
/// file, which GNOME's session manager lacks, so whether it runs is asked first.
async fn ready(bus: &Connection, ask: &Ask) -> Result<(), fdo::Error> {
    let name = WellKnownName::try_from(ask.bus.as_str())?;
    let daemon = DBusProxy::new(bus).await?;
    if daemon.name_has_owner(name.clone().into()).await? {
        return Ok(());
    }
    daemon.start_service_by_name(name, 0).await.map(drop)
}

/// What the bus's refusal means: a name no program has is no dialog here, and the rest failed.
fn refusal(e: &fdo::Error) -> PowerError {
    match e {
        fdo::Error::ServiceUnknown(_) => PowerError::Unavailable,
        _ => PowerError::Failed,
    }
}

#[cfg(test)]
mod tests;
