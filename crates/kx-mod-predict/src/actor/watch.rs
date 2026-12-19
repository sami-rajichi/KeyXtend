//! The start of the focused box's watch, whose news reach the actor as its own messages.

use super::Msg;
use kx_module_api::ports::{FieldConfig, FieldRun, FieldWatch};
use std::sync::mpsc::Sender;

/// Starts a watch of the focused box with `cfg` that tells `tx`; `None`, logged, when the platform refuses.
pub fn watch(
    field: &dyn FieldWatch,
    cfg: FieldConfig,
    tx: &Sender<Msg>,
) -> Option<Box<dyn FieldRun>> {
    let (tx, carets) = (tx.clone(), tx.clone());
    let tell = Box::new(move |change| {
        // Only a stopped actor misses this, and its watch goes with it.
        let _ = tx.send(Msg::Focus(change));
    });
    let mut run = field
        .watch(cfg, tell)
        .inspect_err(|error| tracing::warn!(%error, "the focused box cannot be watched"))
        .ok()?;
    run.hear_caret(Box::new(move || {
        let _ = carets.send(Msg::Caret);
    }));
    Some(run)
}
