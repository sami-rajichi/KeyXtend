//! Who hears the system's new scale from the fake guard.

use crate::lock;
use kx_platform::ui::OnScale;
use std::fmt;
use std::sync::Mutex;

/// The hearer of a new scale, once one was handed over.
#[derive(Default)]
pub struct Scaled(Mutex<Option<OnScale>>);

impl Scaled {
    /// Keeps `told` in place of the one before.
    pub fn keep(&self, told: OnScale) {
        *lock(&self.0) = Some(told);
    }

    /// Tells the hearer outside the lock; false when there is none.
    pub fn tell(&self) -> bool {
        let told = lock(&self.0).clone();
        told.map(|told| told()).is_some()
    }
}

impl fmt::Debug for Scaled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let heard = lock(&self.0).is_some();
        f.debug_tuple("Scaled").field(&heard).finish()
    }
}
