//! The modules whose own thread crashed: each tells the user with a notice of `keys::CRASHED` from that thread, which is
//! also how the kernel hears of it, as the module still counts as running.

use crate::shared::lock;
use kx_module_api::{Bus, ModuleId, Notice, Subscription, keys};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

/// The modules told as failed since their last start, shared by the kernel and its desk.
#[derive(Clone, Default)]
pub struct Crashed(Arc<Mutex<BTreeSet<ModuleId>>>);

impl Crashed {
    /// The list, filled from `bus` while the returned guard lives; a crash is noted before anyone sees its notice when
    /// nothing subscribed earlier.
    pub fn hear(bus: &Bus) -> (Self, Option<Subscription>) {
        let heard = Self::default();
        let list = heard.clone();
        let guard = bus.subscribe(move |notice: &Notice| {
            let crash = keys::CRASHED.contains(&notice.key);
            if let Some(id) = notice.module.filter(|_| crash) {
                lock(&list.0).insert(id);
            }
        });
        (heard, guard.ok())
    }

    /// True when module `id` was told as failed and has not started again since.
    pub fn has(&self, id: ModuleId) -> bool {
        lock(&self.0).contains(&id)
    }

    /// Forgets module `id`, as it starts again.
    pub fn forget(&self, id: ModuleId) {
        lock(&self.0).remove(&id);
    }
}
