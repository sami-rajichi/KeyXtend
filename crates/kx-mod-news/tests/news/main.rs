//! The news module through the kernel's parts: its start and stop over the shared fake host, its thread on the bus, and
//! the repair of a bad `[news]` value.

#![allow(
    clippy::unwrap_used,
    reason = "these helpers run only in tests, where a failed setup should fail the test"
)]

mod module;
mod rig;
mod settings;
mod thread;
