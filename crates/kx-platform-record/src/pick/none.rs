//! Systems with no dialogs yet (P15): no dialog shows, so the app hears a failure and saves nothing.

use super::{Dialogs, FileKind, Picked, Unshown};
use kx_ipc::NOT_BUILT;

/// Dialogs that never show.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoDialogs;

impl Dialogs for NoDialogs {
    fn save(&self, _: &str, _: &str, _: FileKind) -> Result<Picked, Unshown> {
        Err(Unshown { code: NOT_BUILT })
    }

    fn folder(&self, _: &str) -> Result<Picked, Unshown> {
        Err(Unshown { code: NOT_BUILT })
    }
}
