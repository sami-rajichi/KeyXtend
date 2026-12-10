//! The fake desk: owner sections the test sets, the `[ui]` one read from the host's sink as the kernel's store would.

use super::{Rule, real, sane};
use kx_module_api::ports::{Feature, OwnerSection, SectionState, SettingsDesk};
use kx_module_api::{ModuleId, SettingsError};
use kx_test_support::host::FakeSink;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use toml::{Table, Value};

/// The words a refusing rule gives.
const REFUSED: &str = "refused by the test's rule";

/// A desk over owner sections the test sets, the `[ui]` one read from the host's sink as the kernel's store would.
pub struct FakeDesk {
    owners: Mutex<Vec<OwnerSection>>,
    features: Mutex<Vec<Feature>>,
    rule: Rule,
    ui: Arc<FakeSink>,
    reads: AtomicUsize,
}

impl FakeDesk {
    /// A desk over every real owner on its defaults, checked by `sane`, with `[ui]` read from `ui`.
    pub fn real(ui: Arc<FakeSink>) -> Self {
        let owners = real();
        let rule = sane(&owners);
        Self::new(owners, rule, ui)
    }

    /// A desk over `owners`, checked by `rule`, with `[ui]` read from `ui`.
    pub fn new(owners: Vec<OwnerSection>, rule: Rule, ui: Arc<FakeSink>) -> Self {
        Self {
            owners: Mutex::new(owners),
            features: Mutex::default(),
            rule,
            ui,
            reads: AtomicUsize::new(0),
        }
    }

    /// How many times the sections were read.
    pub fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }

    /// Sets `owner`'s saved `key`, as a write the app drained would.
    pub fn set(&self, owner: ModuleId, key: &str, value: Value) {
        let mut owners = self.owners.lock().unwrap();
        let found = owners.iter_mut().find(|o| o.owner == owner).unwrap();
        found.values.insert(key.to_owned(), value);
    }

    /// Marks `owner`'s section as written by a newer version.
    pub fn newer(&self, owner: ModuleId) {
        let mut owners = self.owners.lock().unwrap();
        owners.iter_mut().find(|o| o.owner == owner).unwrap().state = SectionState::Newer;
    }

    /// The features from now on.
    pub fn post(&self, features: Vec<Feature>) {
        *self.features.lock().unwrap() = features;
    }
}

impl SettingsDesk for FakeDesk {
    fn sections(&self) -> Vec<OwnerSection> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let mut owners = self.owners.lock().unwrap().clone();
        for o in owners.iter_mut().filter(|o| o.owner == kx_ui::ID) {
            o.values = self.ui.section();
        }
        owners
    }

    fn try_values(&self, owner: ModuleId, changes: &Table) -> Result<(), SettingsError> {
        let found = self.sections().into_iter().find(|o| o.owner == owner);
        let mut values = found
            .ok_or_else(|| SettingsError::Invalid(REFUSED.into()))?
            .values;
        values.extend(changes.clone());
        if (self.rule)(owner, &values) {
            Ok(())
        } else {
            Err(SettingsError::Invalid(REFUSED.into()))
        }
    }

    fn features(&self) -> Vec<Feature> {
        self.features.lock().unwrap().clone()
    }
}
