//! The element heard last, which both watches over the accessibility bus keep, and when another app's box counts.

use super::{Heard, Node};
use crate::x11::lock;
use std::sync::{Arc, Mutex};

/// The element heard last; `None` before any, or once its window was left.
pub(crate) type Last = Arc<Mutex<Option<Node>>>;

/// Whether `heard` is a selection or caret outside the app heard last, in a box that `focused` finds holding the focus:
/// one in front before the ears started, or after GNOME's shell took the focus for a menu and the app never told it
/// came back. No call runs under the lock.
pub(crate) fn retaken(last: &Last, heard: &Heard, focused: impl FnOnce(&Node) -> bool) -> bool {
    let (Heard::Selected(node) | Heard::Caret(node)) = heard else {
        return false;
    };
    let other = lock(last).as_ref().is_none_or(|n| n.app != node.app);
    other && focused(node)
}
