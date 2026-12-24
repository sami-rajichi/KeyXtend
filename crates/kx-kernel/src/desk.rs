//! The Settings desk the kernel serves (ADR-0063): every owner section read through the shared store, a check that
//! answers as the settings file would, and the features' states the kernel posts after each change. It writes nothing.

use crate::KernelError;
use crate::crashed::Crashed;
use crate::kernel::switch_key;
use crate::shared::{Shared, lock};
use kx_module_api::page::Page;
use kx_module_api::ports::{Feature, FeatureState, OwnerSection, SectionState, SettingsDesk};
use kx_module_api::{ModuleId, Offered, SettingsError, SettingsSpec};
use kx_settings::{Store, StoreError};
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, OnceLock};
use toml::Table;

/// One settings owner on the desk, with its page parsed and its offered lists read once.
struct Owner {
    id: ModuleId,
    page: Option<Arc<Page>>,
    offers: Arc<Offered>,
}

/// The desk under `SettingsDeskKey`. Its locks are held only to read or check, never while a module runs or the bus
/// publishes.
pub struct Desk {
    store: Shared,
    /// The owners, in the order the store read them; set once, at load.
    owners: OnceLock<Vec<Owner>>,
    /// The features as the kernel last posted them.
    features: Mutex<Vec<Feature>>,
    /// The modules whose own thread crashed, which the kernel still posts as on.
    crashed: Crashed,
}

impl Desk {
    /// A desk over `store`, listing nothing until `open`, that shows the modules in `crashed` as failed.
    #[must_use]
    pub fn new(store: Shared, crashed: Crashed) -> Self {
        Self {
            store,
            owners: OnceLock::new(),
            features: Mutex::new(Vec::new()),
            crashed,
        }
    }

    /// Lists `owners` in order, with their parsed pages less the rows `hidden` names, and their offered lists; only the
    /// first call counts, as the kernel loads once.
    pub fn open(
        &self,
        owners: &[(ModuleId, &'static SettingsSpec)],
        hidden: &BTreeSet<(ModuleId, String)>,
    ) {
        let listed = || {
            owners.iter().map(|&(id, spec)| Owner {
                id,
                page: page(id, spec, hidden),
                offers: Arc::new(offered(id, spec)),
            })
        };
        self.owners.get_or_init(|| listed().collect());
    }

    /// Shows `features` from now on.
    pub fn post(&self, features: Vec<Feature>) {
        *lock(&self.features) = features;
    }
}

impl SettingsDesk for Desk {
    fn sections(&self) -> Vec<OwnerSection> {
        let owners = self.owners.get().map_or(&[][..], Vec::as_slice);
        let read = |store: &Store| owners.iter().filter_map(|o| section(store, o)).collect();
        self.store.peek(read).unwrap_or_default()
    }

    fn try_values(&self, owner: ModuleId, changes: &Table) -> Result<(), SettingsError> {
        if switch_key(owner, changes) {
            return Err(SettingsError::Invalid(KernelError::SwitchKey.to_string()));
        }
        let checked = self.store.peek(|store| store.check_all(owner, changes));
        checked
            .unwrap_or(Err(StoreError::Unknown(owner)))
            .map_err(refusal)
    }

    /// The list the kernel last posted, with a module that crashed since shown as failed. Posted when the kernel's call
    /// returns; re-read after each drained request.
    fn features(&self) -> Vec<Feature> {
        let mut all = lock(&self.features).clone();
        let on = |f: &&mut Feature| f.state == FeatureState::On;
        for feature in all.iter_mut().filter(on) {
            if self.crashed.has(feature.id) {
                feature.state = FeatureState::Failed;
            }
        }
        all
    }
}

/// `spec`'s page, parsed, less its rows in `hidden`; a page that does not parse is logged by its kind and left out.
fn page(
    id: ModuleId,
    spec: &SettingsSpec,
    hidden: &BTreeSet<(ModuleId, String)>,
) -> Option<Arc<Page>> {
    match spec.page() {
        Ok(page) => page.map(|mut page| {
            page.rows.retain(|r| !hidden.contains(&(id, r.key.clone())));
            Arc::new(page)
        }),
        Err(e) => {
            tracing::error!(owner = %id, error = e.kind(), "settings page does not parse");
            None
        }
    }
}

/// The lists `spec` offers, read under a panic guard as the store runs an owner's validators; a panic offers none.
fn offered(id: ModuleId, spec: &SettingsSpec) -> Offered {
    catch_unwind(AssertUnwindSafe(|| Offered::of(spec))).unwrap_or_else(|_| {
        tracing::error!(owner = %id, "settings lists panicked");
        Offered::default()
    })
}

/// `owner`'s section as the store holds it; `None` when its spec is broken, so it has no settings.
fn section(store: &Store, owner: &Owner) -> Option<OwnerSection> {
    let state = if store.is_newer(owner.id) {
        SectionState::Newer
    } else {
        SectionState::Editable
    };
    Some(OwnerSection {
        owner: owner.id,
        page: owner.page.clone(),
        values: store.get(owner.id)?.clone(),
        defaults: store.defaults(owner.id)?.clone(),
        state,
        offers: Arc::clone(&owner.offers),
    })
}

/// A store refusal as the desk tells it: the owner's own error, or one naming why the section cannot change.
fn refusal(error: StoreError) -> SettingsError {
    match error {
        StoreError::Settings(own) => own,
        other => SettingsError::Invalid(other.to_string()),
    }
}
