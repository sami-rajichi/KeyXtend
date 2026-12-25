//! The `Kernel` starts modules in dependency order, contains failures and stops them in reverse.
//! `boot` loads and starts, `run` starts and stops one module, `control` holds runtime controls, `wait` says who
//! waits for whom, `settings` reads the kernel's own section, `features` serves the desk and posts the features'
//! states, and `kind` names each error for the log.

mod boot;
mod control;
mod features;
mod kind;
mod run;
mod settings;
mod wait;

use crate::bus::{KernelBus, announce};
use crate::crashed::Crashed;
use crate::desk::Desk;
use crate::grants::Policy;
use crate::host::Held;
use crate::lifecycle::{self, Step};
use crate::order::{self, Plan};
use crate::registry::{Owner, Registry};
use crate::shared::Shared;
use kx_module_api::{
    Bus, Manifest, Module, ModuleId, ModuleState, ModuleStateChanged, Notice, ServiceError,
    ServiceId, ServiceKey, Subscription,
};
use kx_platform::Platform;
use kx_settings::StoreError;
use settings::{DISABLED_KEY, switched_off};
use std::collections::BTreeSet;
use std::sync::Arc;
use thiserror::Error;

pub(crate) use settings::switch_key;
pub use settings::{KEPT_KEY, KernelSettings, SPEC};

/// The kernel's own settings section id; no module may take it.
pub const KERNEL: ModuleId = ModuleId::new("kernel");

/// Why the kernel refused a request; nothing changed then, and a log names it by `kind`, since a text may quote a value.
#[derive(Debug, Error)]
pub enum KernelError {
    /// No added module has this id.
    #[error("module {0} is not added")]
    Unknown(ModuleId),
    /// A module with this id is already added.
    #[error("module {0} is already added")]
    Duplicate(ModuleId),
    /// The id is the kernel's own, which is no module and cannot be switched off.
    #[error("{0} is the kernel's own id")]
    Reserved(ModuleId),
    /// Only a failed module, or one whose own thread crashed, can be tried again.
    #[error("module {0} has not failed")]
    NotFailed(ModuleId),
    /// The module is switched off, waits for a switched-off provider, or cannot start at all.
    #[error("module {0} cannot start")]
    NotStartable(ModuleId),
    /// The call is not allowed in the kernel's current phase, which it names.
    #[error("not allowed while the kernel is in its {0:?} phase")]
    WrongPhase(Phase),
    /// A run that saves nothing keeps this module off until it ends (ADR-0037).
    #[error("module {0} stays off in this run")]
    KeptOff(ModuleId),
    /// The app cannot run without this module, so it is never switched off.
    #[error("module {0} cannot be switched off")]
    Essential(ModuleId),
    /// The switched-off list changes only through `set_enabled`, so states and file agree.
    #[error("the disabled list changes only through set_enabled")]
    SwitchKey,
    /// The registry refused a platform service.
    #[error(transparent)]
    Service(#[from] ServiceError),
    /// The store refused a settings change.
    #[error(transparent)]
    Settings(#[from] StoreError),
}

/// Where the kernel is in its life; each public call belongs to one phase.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Before `load`: modules and platform services are added.
    Setup,
    /// After `load`: the settings are read and the order planned, but nothing started yet.
    Loaded,
    /// After `start`: Try again, switching and settings changes work.
    Running,
    /// After `stop_all`: nothing starts or changes again.
    Stopped,
}

/// One added module and where it is in its lifecycle.
struct Slot {
    module: Box<dyn Module>,
    manifest: &'static Manifest,
    state: ModuleState,
    /// What its running start set up, released when it stops.
    held: Option<Held>,
    /// True when its dependencies or settings spec keep it from ever starting.
    blocked: bool,
}

/// Starts, stops and contains the feature modules; the app owns the one kernel.
pub struct Kernel {
    platform: Arc<dyn Platform>,
    policy: Policy,
    bus: Bus,
    registry: Registry,
    /// The services the platform or the kernel provides, which never wait for a module.
    platform_ids: BTreeSet<ServiceId>,
    /// The modules in the order they were added.
    slots: Vec<Slot>,
    plan: Plan,
    /// The settings, loaded by `load`, and the notice path, both shared with every settings handle.
    store: Shared,
    /// The Settings desk it serves, over the same store, showing the features it posts.
    desk: Arc<Desk>,
    /// The modules whose own thread crashed, and the guard that hears of them.
    crashed: Crashed,
    _heard: Option<Subscription>,
    /// The settings rows the desk leaves out, as they do nothing on this system.
    hidden: BTreeSet<(ModuleId, String)>,
    /// The modules kept off in a run that reads and saves no settings file; `None` in a normal run.
    fresh: Option<Vec<ModuleId>>,
    phase: Phase,
}

impl Kernel {
    /// A kernel with no modules, serving its desk; its bus is live at once, so the UI can subscribe before load.
    #[must_use]
    pub fn new(platform: Arc<dyn Platform>, policy: Policy) -> Self {
        let bus = Bus::new(Arc::new(KernelBus::new()));
        let store = Shared::new(bus.clone());
        let (crashed, heard) = Crashed::hear(&bus);
        let mut kernel = Self {
            platform,
            policy,
            desk: Arc::new(Desk::new(store.clone(), crashed.clone())),
            store,
            bus,
            registry: Registry::new(),
            platform_ids: BTreeSet::new(),
            slots: Vec::new(),
            plan: order::plan(&[], &BTreeSet::new()),
            crashed,
            _heard: heard,
            hidden: BTreeSet::new(),
            fresh: None,
            phase: Phase::Setup,
        };
        kernel.serve_desk();
        kernel
    }

    /// Makes this run start from the defaults, read no settings file and save none, with `off` switched off for the
    /// run alone (ADR-0037).
    ///
    /// # Errors
    /// `WrongPhase` after setup, as the settings are read once.
    pub fn fresh(&mut self, off: &[ModuleId]) -> Result<(), KernelError> {
        self.expect(Phase::Setup)?;
        self.fresh = Some(off.to_vec());
        Ok(())
    }

    /// Leaves `owner`'s row `key` out of Settings, as it does nothing on this system; its value is kept.
    ///
    /// # Errors
    /// `WrongPhase` after setup, as the pages are read once.
    pub fn hide_row(&mut self, owner: ModuleId, key: &str) -> Result<(), KernelError> {
        self.expect(Phase::Setup)?;
        self.hidden.insert((owner, key.to_owned()));
        Ok(())
    }

    /// Adds a module before load; it waits `Pending` for its turn.
    ///
    /// # Errors
    /// `WrongPhase` after setup, `Reserved` for the kernel's own id or `Duplicate`; nothing is added.
    pub fn add(&mut self, module: Box<dyn Module>) -> Result<(), KernelError> {
        self.expect(Phase::Setup)?;
        let manifest = module.manifest();
        let id = manifest.id;
        if id == KERNEL {
            return Err(KernelError::Reserved(id));
        }
        if self.find(id).is_some() {
            return Err(KernelError::Duplicate(id));
        }
        self.slots.push(Slot {
            module,
            manifest,
            state: ModuleState::Pending,
            held: None,
            blocked: false,
        });
        Ok(())
    }

    /// Registers a platform service before load, gated by `K::CAPABILITY`.
    ///
    /// # Errors
    /// `WrongPhase` after setup, or `Service(AlreadyProvided)` when the platform already provides `K`.
    pub fn provide_platform<K: ServiceKey>(
        &mut self,
        service: Arc<K::Api>,
    ) -> Result<(), KernelError> {
        self.expect(Phase::Setup)?;
        let value = Box::new(service);
        (self.registry).provide(Owner::Platform, K::ID, K::CAPABILITY, value)?;
        self.platform_ids.insert(K::ID);
        Ok(())
    }

    /// A handle to the kernel's bus, which carries every notice and state change.
    /// It has no capability limit; the handles modules get are limited to their grants.
    #[must_use]
    pub fn bus(&self) -> Bus {
        self.bus.clone()
    }

    /// Where module `id` is in its lifecycle, or `None` when it was never added.
    #[must_use]
    pub fn state(&self, id: ModuleId) -> Option<ModuleState> {
        self.find(id).map(|at| self.slots[at].state)
    }

    fn find(&self, id: ModuleId) -> Option<usize> {
        self.slots.iter().position(|s| s.manifest.id == id)
    }

    /// `Ok` in `phase`; otherwise the refusal naming the phase the kernel is in.
    fn expect(&self, phase: Phase) -> Result<(), KernelError> {
        if self.phase == phase {
            Ok(())
        } else {
            Err(KernelError::WrongPhase(self.phase))
        }
    }

    /// Moves module `at` by `step` and announces it; a refused move is a bug, logged and ignored.
    fn step(&mut self, at: usize, step: Step) -> bool {
        let slot = &mut self.slots[at];
        let module = slot.manifest.id;
        match lifecycle::next(slot.state, step) {
            Ok(state) => {
                slot.state = state;
                announce(&self.bus, &ModuleStateChanged { module, state });
                true
            }
            Err(bad) => {
                tracing::error!(module = %module, error = %bad, "refused lifecycle move");
                false
            }
        }
    }

    /// Publishes `notice`, and keeps it for `load` or `start` to return while it runs.
    /// It takes the same path as a notice from a module's settings handle.
    fn notify(&self, notice: Notice) {
        self.store.notify(notice);
    }
}

impl Drop for Kernel {
    fn drop(&mut self) {
        self.stop_all();
    }
}
