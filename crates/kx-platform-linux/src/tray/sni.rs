//! The `StatusNotifierItem`'s owner side: each icon gets a thread (`kx-tray`) with a session-bus connection of its own,
//! and `show` waits the table's time at most for it to join the bus. Dropping the icon closes the connection, which
//! takes the item off every panel and ends the thread.

use super::serve::{changed, run};
use super::{Shown, TABLE, Table};
use crate::listen::{Hold, Told, start};
use crate::x11::lock;
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::{OnTray, Tray, TrayIcon, TrayImage, UiError};
use std::sync::{Arc, Mutex};

/// The item's thread name.
const THREAD: &str = "kx-tray";

/// The tray on Linux: a `StatusNotifierItem` that the desktop's watcher shows (KDE's panel, GNOME's `AppIndicator`
/// extension).
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxTray;

impl Tray for LinuxTray {
    fn icon_px(&self) -> u32 {
        TABLE.as_ref().map_or(0, |t| t.icon_px)
    }

    /// Refused with no bus or no answer in time (`codes.lost`), and the app goes on without a tray. With no watcher yet
    /// the item waits and registers when one starts, as a taskbar not there yet gets the icon on Windows.
    fn show(&self, image: &TrayImage, tip: &str, on: OnTray) -> Result<Box<dyn TrayIcon>, UiError> {
        let t = TABLE.as_ref().ok_or(UiError::Refused(NOT_BUILT))?;
        let first = Shown::new(image, tip).ok_or(UiError::Refused(t.codes.picture))?;
        let shown = Arc::new(Mutex::new(first));
        let item = Arc::clone(&shown);
        let work = move |hold: &Hold, told: &Told<UiError>| {
            zbus::block_on(run(t, hold, &item, told, on));
        };
        let hold = start(THREAD, t.wait(), UiError::Refused(t.codes.lost), work)?;
        Ok(Box::new(Icon { t, shown, hold }))
    }
}

/// A shown item; dropping it closes its connection.
struct Icon {
    t: &'static Table,
    shown: Arc<Mutex<Shown>>,
    hold: Arc<Hold>,
}

impl TrayIcon for Icon {
    /// Keeps the new picture and tip, and tells the hosts to read them again.
    fn set(&self, image: &TrayImage, tip: &str) -> Result<(), UiError> {
        let new = Shown::new(image, tip).ok_or(UiError::Refused(self.t.codes.picture))?;
        *lock(&self.shown) = new;
        let lost = UiError::Refused(self.t.codes.lost);
        let conn = self.hold.conn().ok_or(lost)?;
        zbus::block_on(changed(self.t, &conn)).map_err(|_| lost)
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        self.hold.close();
    }
}

#[cfg(test)]
mod tests;
