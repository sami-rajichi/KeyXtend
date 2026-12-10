//! What the Settings drain tests share: a clerk module that hands the hub the kernel's real desk, as the ui does, and a
//! drain of the hub's requests that ends once they are done.

use super::*;
use crate::hidden::fixture::Bed;
use kx_kernel::Policy;
use kx_module_api::ports::SettingsDeskKey;
use kx_module_api::{Capability, Manifest, Module, ModuleCx, ModuleError, ServiceKey};
use std::sync::mpsc;

/// The module that hands the hub the Settings desk, as the ui does.
pub(super) const CLERK: ModuleId = ModuleId::new("clerk");

static CLERK_MANIFEST: Manifest = Manifest {
    id: CLERK,
    version: env!("CARGO_PKG_VERSION"),
    requires: &[SettingsDeskKey::ID],
    provides: &[],
    capabilities: &[Capability::EditSettings],
    settings: None,
    essential: false,
};

/// Hands the desk to the hub at start; the hub keeps it after the kernel stops, so a test can read the view.
struct Clerk(Arc<Hub>);

impl Module for Clerk {
    fn manifest(&self) -> &'static Manifest {
        &CLERK_MANIFEST
    }

    fn start(&mut self, cx: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        self.0
            .settings_attach(cx.service::<SettingsDeskKey>()?, cx.clock());
        Ok(())
    }
}

/// A kernel over `bed`, not booted yet, whose clerk will hand `hub` the desk.
pub(super) fn with_clerk(bed: &Bed, hub: &Arc<Hub>) -> Kernel {
    let mut kernel = bed.kernel_with(Policy::new().allow(CLERK, &[Capability::EditSettings]));
    kernel.add(Box::new(Clerk(Arc::clone(hub)))).unwrap();
    kernel
}

/// Drains what the hub asked on `queue`, then `more`, and ends; the hub keeps its desk to read the view.
pub(super) fn drained(kernel: Kernel, hub: &Hub, queue: &Receiver<Request>, more: Vec<Request>) {
    let (requests, drain_end) = mpsc::channel();
    for request in queue.try_iter().chain(more) {
        requests.send(request).unwrap();
    }
    drop(requests);
    drain(kernel, hub, &drain_end, None, None);
}
