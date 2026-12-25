//! Runtime controls: Try again, switching a module off and on, and changing settings.

use super::{DISABLED_KEY, KERNEL, Kernel, KernelError, Phase, switch_key, switched_off};
use crate::bus::announce;
use crate::lifecycle::Step;
use crate::order;
use kx_module_api::ModuleState::{Active, Failed, Pending, Starting, Stopped, Stopping};
use kx_module_api::{ModuleId, ModuleState, SettingsChanged};
use toml::{Table, Value};

impl Kernel {
    /// Try again: starts a failed module, then, once it runs, every dependent not switched off. One whose own thread
    /// crashed while it ran is stopped first, with its dependents.
    ///
    /// # Errors
    /// `WrongPhase` unless running, `Unknown`, `NotFailed`, or `NotStartable`; nothing starts then.
    pub fn retry(&mut self, id: ModuleId) -> Result<(), KernelError> {
        self.expect(Phase::Running)?;
        let at = self.find(id).ok_or(KernelError::Unknown(id))?;
        if self.slots[at].state != Failed && !self.crashed(at) {
            return Err(KernelError::NotFailed(id));
        }
        if !self.startable(at) {
            return Err(KernelError::NotStartable(id));
        }
        self.revive(at);
        self.post_features();
        Ok(())
    }

    /// True when module `at` started and its own thread crashed since, so it counts as running but does nothing.
    fn crashed(&self, at: usize) -> bool {
        let slot = &self.slots[at];
        slot.state == Active && self.crashed.has(slot.manifest.id)
    }

    /// True when module `at` is not blocked, not switched off and not waiting for a switched-off provider.
    fn startable(&self, at: usize) -> bool {
        let id = self.slots[at].manifest.id;
        !(self.slots[at].blocked || self.is_disabled(id) || self.held_off(at))
    }

    /// Starts failed module `at`, then, once it runs, every dependent not switched off. A crashed one, which still
    /// counts as running, is stopped first, with its dependents.
    fn revive(&mut self, at: usize) {
        let id = self.slots[at].manifest.id;
        if self.slots[at].state == Active {
            self.stop_dependents(id);
            self.stop(at);
        }
        if self.start_at(at) {
            self.start_dependents(id, &[Failed, Pending, Stopped]);
        }
    }

    /// Switches module `id` off (its dependents stop first) or on (its stopped dependents follow).
    /// The choice is saved in `[kernel] disabled`.
    ///
    /// # Errors
    /// `WrongPhase` unless running, `Reserved` for the kernel, `Unknown`, `Essential` to switch off a module the app
    /// cannot run without, `KeptOff` to switch on what a fresh run keeps off, or the store's refusal.
    pub fn set_enabled(&mut self, id: ModuleId, on: bool) -> Result<(), KernelError> {
        self.expect(Phase::Running)?;
        if id == KERNEL {
            return Err(KernelError::Reserved(id));
        }
        let at = self.find(id).ok_or(KernelError::Unknown(id))?;
        if !on && self.slots[at].manifest.essential {
            return Err(KernelError::Essential(id));
        }
        if on && self.kept_off(id) {
            return Err(KernelError::KeptOff(id));
        }
        let mut list = self.disabled();
        let listed = switched_off(&list, id);
        if on {
            list.retain(|d| d != id.as_str());
        } else if !listed {
            list.push(id.as_str().to_owned());
        }
        let value = Value::Array(list.into_iter().map(Value::String).collect());
        self.store.set(KERNEL, DISABLED_KEY, value)?;
        self.save();
        if on {
            self.switch_on(at);
        } else {
            self.switch_off(at);
        }
        self.post_features();
        Ok(())
    }

    /// Sets one value of `module`'s settings, as `set_values` does.
    ///
    /// # Errors
    /// As `set_values`.
    pub fn set_setting(
        &mut self,
        module: ModuleId,
        key: &str,
        value: Value,
    ) -> Result<(), KernelError> {
        self.set_values(module, Table::from_iter([(key.to_owned(), value)]))
    }

    /// Sets `values` of `module`'s settings, checked together, saves once and announces it (ADR-0063). A running
    /// module restarts with its dependents unless its section is live; a failed one that waits for no provider is
    /// tried again. An equal write changes nothing.
    ///
    /// # Errors
    /// `WrongPhase` unless running, `SwitchKey` for the disabled list, or a store refusal; nothing changes then.
    pub fn set_values(&mut self, module: ModuleId, values: Table) -> Result<(), KernelError> {
        self.expect(Phase::Running)?;
        if switch_key(module, &values) {
            return Err(KernelError::SwitchKey);
        }
        if !self.store.set_all(module, values)? {
            return Ok(());
        }
        self.save();
        announce(&self.bus, &SettingsChanged { module });
        if let Some(at) = self.find(module) {
            self.apply(at);
            self.post_features();
        }
        Ok(())
    }

    /// Brings module `at` onto its new settings: a restart unless its section is live, or Try again once it failed.
    /// A failed or crashed live module starts again too, as it is not running to re-read its section.
    fn apply(&mut self, at: usize) {
        let live = self.slots[at].manifest.settings.is_some_and(|s| s.live);
        match self.slots[at].state {
            Active if !live || self.crashed(at) => self.restart(at),
            Failed if self.startable(at) && self.waiting_on(at).is_none() => self.revive(at),
            _ => {}
        }
    }

    /// Stops module `at`'s active dependents, then the module, which ends `Stopped`.
    fn switch_off(&mut self, at: usize) {
        self.stop_dependents(self.slots[at].manifest.id);
        match self.slots[at].state {
            Active => self.stop(at),
            Pending | Failed => {
                self.step(at, Step::Skip);
            }
            Starting | Stopping | Stopped => {}
        }
    }

    /// Starts module `at` unless it runs, then its stopped dependents that are switched on.
    /// While it waits for a switched-off provider it keeps its state, with no notice.
    fn switch_on(&mut self, at: usize) {
        if self.held_off(at) {
            return;
        }
        if self.slots[at].state == Active || self.start_at(at) {
            self.start_dependents(self.slots[at].manifest.id, &[Stopped]);
        }
    }

    /// Stops module `at` and its active dependents, then starts them so they read the new settings.
    /// A dependent whose provider failed to come back fails too, so Try again restarts it.
    fn restart(&mut self, at: usize) {
        let stopped = self.stop_dependents(self.slots[at].manifest.id);
        self.stop(at);
        self.start_at(at);
        for id in stopped.into_iter().rev() {
            if let Some(dependent) = self.find(id) {
                self.start_at(dependent);
            }
        }
    }

    /// Stops the active modules that need `id`, dependents first, and returns them in that order.
    fn stop_dependents(&mut self, id: ModuleId) -> Vec<ModuleId> {
        let mut stopped = Vec::new();
        for dependent in order::dependents(&self.plan, id) {
            if let Some(at) = self.active(dependent) {
                self.stop(at);
                stopped.push(dependent);
            }
        }
        stopped
    }

    /// Starts, in start order, the dependents of `id` that are in one of `states`, switched on,
    /// startable and no longer waiting for a provider.
    fn start_dependents(&mut self, id: ModuleId, states: &[ModuleState]) {
        let disabled = self.disabled();
        for dependent in order::dependents(&self.plan, id).into_iter().rev() {
            let Some(at) = self.find(dependent) else {
                continue;
            };
            let slot = &self.slots[at];
            let off = switched_off(&disabled, dependent);
            let wanted = states.contains(&slot.state) && !slot.blocked && !off;
            if wanted && self.waiting_on(at).is_none() {
                self.start_at(at);
            }
        }
    }
}
