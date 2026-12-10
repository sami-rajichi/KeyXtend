//! The desk the kernel serves, and the Features page's states it posts there after each change.

use super::{Kernel, switched_off};
use crate::registry::Owner;
use kx_module_api::ModuleState::{Active, Failed};
use kx_module_api::ports::{Feature, FeatureState, SettingsDesk, SettingsDeskKey};
use kx_module_api::{ModuleId, ServiceKey};
use std::sync::Arc;

impl Kernel {
    /// Serves the desk, gated by `EditSettings`, before any platform service, so none can take its place.
    pub(super) fn serve_desk(&mut self) {
        let desk: Arc<dyn SettingsDesk> = self.desk.clone();
        let (id, cap) = (SettingsDeskKey::ID, SettingsDeskKey::CAPABILITY);
        let served = self
            .registry
            .provide(Owner::Kernel, id, cap, Box::new(desk));
        if served.is_err() {
            tracing::error!("the settings desk was provided twice");
        }
        self.platform_ids.insert(id);
    }

    /// True when a run that saves nothing keeps module `id` off (ADR-0037).
    pub(super) fn kept_off(&self, id: ModuleId) -> bool {
        self.fresh.as_ref().is_some_and(|off| off.contains(&id))
    }

    /// Posts every module's feature state on the desk, in the order they were added, but an essential module's, which
    /// has no switch.
    pub(super) fn post_features(&self) {
        let disabled = self.disabled();
        let feature = |at: usize| Feature {
            id: self.slots[at].manifest.id,
            state: self.feature(at, &disabled),
        };
        let switchable = |at: &usize| !self.slots[*at].manifest.essential;
        let all = (0..self.slots.len()).filter(switchable).map(feature);
        self.desk.post(all.collect());
    }

    /// Where module `at` stands, given the `disabled` list: kept off, off, blocked, on while it runs, waiting for a
    /// provider that is off or failed, failed, or on.
    fn feature(&self, at: usize, disabled: &[String]) -> FeatureState {
        let slot = &self.slots[at];
        let id = slot.manifest.id;
        if self.kept_off(id) {
            FeatureState::KeptOff
        } else if switched_off(disabled, id) {
            FeatureState::Off
        } else if slot.blocked {
            FeatureState::Blocked
        } else if slot.state == Active {
            FeatureState::On
        } else if let Some(provider) = self.waits_for(at, disabled) {
            FeatureState::Waits(provider)
        } else if slot.state == Failed {
            FeatureState::Failed
        } else {
            FeatureState::On
        }
    }
}
