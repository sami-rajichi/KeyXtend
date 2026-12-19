//! The clipboard through Wayland's data control (`ext-data-control-v1`, ADR-0098), where the compositor offers it, as
//! KDE does: a watch and a writer, each on its own connection and thread, and a text read on one of its own.

mod link;
mod look;
mod pipe;
mod watch;
mod writer;

pub use watch::WaylandClipboard;
pub use writer::WaylandClipboardWriter;

use super::TABLE;
use link::Link;
use std::sync::OnceLock;

/// Whether the compositor offers data control, asked once a run.
static OFFERED: OnceLock<bool> = OnceLock::new();

/// Whether the compositor holds a copy now, asking it alone; `None` when it does not answer.
pub(super) fn held() -> Option<bool> {
    let link = Link::open(TABLE.as_ref()?).ok()?;
    Some(link.state.now.is_some())
}

/// Whether this session's compositor offers data control to a seat, so the clipboard can go through it.
#[must_use]
pub fn offered() -> bool {
    *OFFERED.get_or_init(|| TABLE.as_ref().is_some_and(|t| Link::open(t).is_ok()))
}
