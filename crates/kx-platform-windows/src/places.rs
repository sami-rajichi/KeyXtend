//! The backup box's places on Windows (ADR-0038 decision 7), under the port every system shares
//! (`kx_platform::places`): the cloud folders `places.toml` finds, the drives Windows lists, what hides an entry and
//! what an error code means. The table is pure, `win` asks Windows, and no path is ever logged or printed.
#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "Only the Windows places run these rules; tests cover them everywhere."
    )
)]

#[cfg(windows)]
mod drives;
#[cfg(windows)]
mod quiet;
mod table;
#[cfg(test)]
#[cfg(windows)]
mod tests;
#[cfg(windows)]
mod win;

use std::sync::LazyLock;

#[cfg(windows)]
use kx_module_api::ports::PlaceKind;
#[cfg(windows)]
use std::path::PathBuf;
use table::{Table, TableError};
#[cfg(windows)]
pub use win::{WinHost, WinPlaces};

/// The places table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("places.toml");

/// The shipped table, parsed and, when broken, logged once; tests prove it parses.
static SHIPPED: LazyLock<Result<Table, TableError>> = LazyLock::new(|| {
    let parsed = Table::parse(TABLE);
    if let Err(error) = &parsed {
        tracing::warn!(%error, "the places table does not parse");
    }
    parsed
});

/// The shipped table; without one no drive or cloud folder is known and every entry hides.
fn table() -> Option<&'static Table> {
    SHIPPED.as_ref().ok()
}

/// The fixed drives there now, A to Z, each with its root and its name as the folder list shows it; none when the
/// table does not parse.
#[cfg(windows)]
pub(crate) fn fixed_drives() -> Vec<(PathBuf, String)> {
    let Some(table) = table() else {
        return Vec::new();
    };
    let fixed = drives::live(table)
        .into_iter()
        .filter(|d| d.kind == PlaceKind::Drive && !d.remote);
    let named = |d: kx_platform::places::Drive| {
        let name = table.drive_name(&d.root, &d.label);
        (d.root, name)
    };
    fixed.map(named).collect()
}

/// True for file attributes the table hides, such as hidden or system; an unreadable table hides everything.
pub(crate) fn hides(attributes: u32) -> bool {
    table().is_none_or(|t| t.hides(attributes))
}
