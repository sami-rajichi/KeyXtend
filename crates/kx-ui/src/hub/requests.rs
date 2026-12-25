//! What the UI asks of the app, which owns the kernel and drains these on its own thread.

use kx_module_api::{ModuleId, Notice};
use std::fmt;
use toml::Table;

/// What the UI asks of the app, which owns the kernel and drains these on its thread until the queue ends. Its `Debug`
/// names a settings write's keys, never a value, as a list may hold names.
#[derive(Clone, PartialEq)]
pub enum Request {
    /// Try again on a failed module.
    Retry(ModuleId),
    /// Yes or No on an asking notice, so the app hears answers to its own; modules hear `NoticeAnswered`.
    Answered {
        /// The notice answered.
        notice: Notice,
        /// The user chose Yes.
        yes: bool,
    },
    /// Sets these values of `owner`'s settings, checked and saved together (ADR-0063).
    SetValues {
        /// The section's owner.
        owner: ModuleId,
        /// The values, by key.
        values: Table,
    },
    /// Switches feature `module` on or off.
    SetEnabled {
        /// The feature's module.
        module: ModuleId,
        /// On, else off.
        on: bool,
    },
    /// A second copy waits for its answer and no key types here: call `Hub::alive`, which shows that this thread works.
    Alive,
    /// The user or a second copy chose Quit: stop the modules, then call `Hub::end_ui`; the queue ends after it.
    Quit,
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retry(module) => f.debug_tuple("Retry").field(module).finish(),
            Self::Answered { notice, yes } => f
                .debug_struct("Answered")
                .field("notice", notice)
                .field("yes", yes)
                .finish(),
            Self::SetValues { owner, values } => f
                .debug_struct("SetValues")
                .field("owner", owner)
                .field("keys", &values.keys().collect::<Vec<_>>())
                .finish_non_exhaustive(),
            Self::SetEnabled { module, on } => f
                .debug_struct("SetEnabled")
                .field("module", module)
                .field("on", on)
                .finish(),
            Self::Alive => f.write_str("Alive"),
            Self::Quit => f.write_str("Quit"),
        }
    }
}
