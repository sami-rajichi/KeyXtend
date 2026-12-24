//! The prediction module over the shared fake host: its start, and its actor over the fake box, packs, sealed store,
//! clock and day.

#![allow(
    clippy::unwrap_used,
    reason = "these helpers run only in tests, where a failed setup should fail the test"
)]

mod again;
mod blind;
mod boxes;
mod caret;
mod emails;
mod held;
mod lane;
mod lang;
mod leave;
mod line;
mod logs;
mod menu;
mod missed;
mod mode;
mod module;
mod packs;
mod props;
mod rig;
mod room;
mod saved;
mod saves;
mod thread;
