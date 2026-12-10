//! The kernel's Settings desk in the hub (ADR-0063): taken at the `ui` module's start, let go at its stop, and read by
//! other hub parts outside the window's lock.

use crate::hub::Hub;
use kx_module_api::Clock;
use kx_module_api::ports::{OwnerSection, SettingsDesk};
use std::sync::Arc;

impl Hub {
    /// Takes the kernel's desk and clock at the `ui` module's start; an open window reads them again. The features are
    /// not read here, as the kernel's list during a start still shows modules not started yet as On.
    pub fn settings_attach(&self, desk: Arc<dyn SettingsDesk>, clock: Arc<dyn Clock>) {
        {
            let mut s = self.window();
            s.desk = Some(desk);
            s.clock = Some(clock);
        }
        self.settings_reword();
    }

    /// At the `ui` module's stop: the changes that wait are written, then the desk goes. On Quit, `Hub::quit` wrote them
    /// already, as the app's queue ends with Quit.
    pub fn settings_detach(&self) {
        self.settings_flush(true);
        let mut s = self.window();
        s.desk = None;
        s.clock = None;
    }

    /// Every owner's section on the kernel's desk, read outside the window's lock; none before the desk.
    pub(in crate::hub) fn settings_owners(&self) -> Vec<OwnerSection> {
        let desk = self.window().desk.clone();
        desk.map(|d| d.sections()).unwrap_or_default()
    }
}
