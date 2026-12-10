//! Who waits for whom: a module's providers, one that is not running, and one the user switched off or that failed.

use super::{Kernel, switched_off};
use kx_module_api::ModuleState::{Active, Failed, Stopped};
use kx_module_api::{ModuleId, ServiceId};
use std::collections::BTreeSet;

impl Kernel {
    /// Each service module `at` requires from a module, with the first module that provides it, if any.
    /// Platform services never wait, so they are left out.
    fn providers(&self, at: usize) -> impl Iterator<Item = (ServiceId, Option<usize>)> + '_ {
        let requires = self.slots[at].manifest.requires.iter().copied();
        requires
            .filter(|s| !self.platform_ids.contains(s))
            .map(|s| (s, self.slots.iter().position(|p| p.manifest.provides(s))))
    }

    /// The first service module `at` requires whose providing module is not `Active`.
    pub(super) fn waiting_on(&self, at: usize) -> Option<ServiceId> {
        let active = |p: Option<usize>| p.is_some_and(|p| self.slots[p].state == Active);
        self.providers(at)
            .find(|&(_, p)| !active(p))
            .map(|(s, _)| s)
    }

    /// True when module `at` waits for a switched-off provider, directly or through stopped providers.
    pub(super) fn held_off(&self, at: usize) -> bool {
        let disabled = self.disabled();
        let off = |p: usize| switched_off(&disabled, self.slots[p].manifest.id);
        self.provider_where(at, off).is_some()
    }

    /// The provider module `at` waits for, directly or through stopped ones: the first one in `disabled` or failed.
    pub(super) fn waits_for(&self, at: usize, disabled: &[String]) -> Option<ModuleId> {
        let off = |p: usize| switched_off(disabled, self.slots[p].manifest.id);
        self.provider_where(at, |p| off(p) || self.slots[p].state == Failed)
    }

    /// The first provider of module `at` that `hit` picks, directly or through stopped providers.
    fn provider_where(&self, at: usize, hit: impl Fn(usize) -> bool) -> Option<ModuleId> {
        let mut seen = BTreeSet::from([at]);
        let mut todo = vec![at];
        while let Some(m) = todo.pop() {
            for p in self.providers(m).filter_map(|(_, p)| p) {
                if hit(p) {
                    return Some(self.slots[p].manifest.id);
                }
                if self.slots[p].state == Stopped && seen.insert(p) {
                    todo.push(p);
                }
            }
        }
        None
    }

    /// True when every blocked provider of module `at` has stopped quietly, and it has at least one.
    pub(super) fn blocked_only_by_quiet(&self, at: usize) -> bool {
        let mut blocked = (self.providers(at).filter_map(|(_, p)| p))
            .filter(|&p| self.slots[p].blocked)
            .peekable();
        blocked.peek().is_some() && blocked.all(|p| self.slots[p].state == Stopped)
    }
}
