//! Helpers for tests and test tools: what Cargo built, golden files, temp folders, file locks, picture noise,
//! percentiles, a Windows program's resources, a source walk, example paths for every system, a fake kernel host for
//! module tests and a check of an owner's Settings page.
//! Shipped code never depends on this crate.

#![forbid(unsafe_code)]

pub mod built;
pub mod golden;
pub mod host;
#[cfg(windows)]
pub mod lock;
pub mod noise;
pub mod page;
pub mod paths;
pub mod pct;
pub mod pe;
pub mod source;
pub mod tempdir;
