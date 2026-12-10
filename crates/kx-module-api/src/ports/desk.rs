//! The Settings desk (ADR-0063): every owner section with its page, values and defaults, a check that answers as the
//! settings file would, the features' states, and the gear key's ask to open the window. It only reads and checks;
//! writes go through the app's requests.

use crate::page::Page;
use crate::{Capability, Event, ModuleId, Offered, ServiceId, ServiceKey, SettingsError};
use std::fmt;
use std::sync::Arc;
use toml::Table;

/// Whether Settings may change a section.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SectionState {
    /// Ours to change.
    Editable,
    /// Written by a newer version of the app, so it shows read-only.
    Newer,
}

/// One owner section as Settings shows it; its `Debug` names the keys but never a value, as a list may hold names.
#[derive(Clone, PartialEq)]
pub struct OwnerSection {
    /// The owner: a module, the ui or the kernel.
    pub owner: ModuleId,
    /// Its parsed page; `None` when it has none.
    pub page: Option<Arc<Page>>,
    /// Its effective values, the defaults filled in.
    pub values: Table,
    /// Its defaults, which Reset writes back and Changed counts against.
    pub defaults: Table,
    /// Whether it may change.
    pub state: SectionState,
    /// The lists its sourced rows and sub-pages offer, read once from its spec.
    pub offers: Arc<Offered>,
}

impl fmt::Debug for OwnerSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnerSection")
            .field("owner", &self.owner)
            .field("page", &self.page.is_some())
            .field("keys", &self.values.keys().collect::<Vec<_>>())
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// Where a feature stands, as the Features page shows it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FeatureState {
    /// Switched on and running.
    On,
    /// Switched off by the user.
    Off,
    /// Kept off by a run that saves nothing until it ends (ADR-0037).
    KeptOff,
    /// Its start failed; Try again may help.
    Failed,
    /// It can never start, as its settings spec, its validator or its dependencies are broken; Try again cannot help.
    Blocked,
    /// Waits for this module, which is off or failed.
    Waits(ModuleId),
}

/// One feature: a module the user can switch on or off.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Feature {
    /// The module.
    pub id: ModuleId,
    /// Where it stands.
    pub state: FeatureState,
}

/// Reads every owner's settings and checks changes; the kernel provides it and the ui alone may use it.
pub trait SettingsDesk: Send + Sync {
    /// The owner sections, in the kernel's order.
    fn sections(&self) -> Vec<OwnerSection>;

    /// Checks `owner`'s effective values with `changes` laid over them, as the settings file would; writes nothing.
    ///
    /// # Errors
    /// The owner's own refusal, or `SettingsError::Invalid` for an owner with no section.
    fn try_values(&self, owner: ModuleId, changes: &Table) -> Result<(), SettingsError>;

    /// Every feature with its state, never an essential module. Posted when the kernel's call returns; re-read after each
    /// drained request.
    fn features(&self) -> Vec<Feature>;
}

/// From the keyboard: the side block's gear key opens the Settings window, or brings it forward when it shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SettingsOpen;

impl Event for SettingsOpen {
    const NAME: &'static str = "settings-open";
}

/// The Settings desk service; it needs `EditSettings`.
pub struct SettingsDeskKey;

impl ServiceKey for SettingsDeskKey {
    type Api = dyn SettingsDesk;
    const ID: ServiceId = ServiceId::new("settings-desk");
    const CAPABILITY: Option<Capability> = Some(Capability::EditSettings);
}

#[cfg(test)]
mod tests;
