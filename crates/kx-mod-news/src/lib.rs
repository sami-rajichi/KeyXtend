//! The new-version look (P14, ADR-0111): the app asks once a start whether it may look, and with a yes reads one small
//! file a week and tells the person when a newer version exists. It downloads and installs nothing.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod actor;
mod manifest;
mod module;
mod plan;
mod settings;
mod table;

pub use manifest::{ID, MANIFEST};
pub use module::NewsModule;
pub use settings::{
    CHECK_S, EVERY_DAYS, LOOK_KEY, LOOKED_AT, LOOKED_AT_KEY, Look, NewsSettings, RETRY_H, SPEC,
};
pub use table::Table;
