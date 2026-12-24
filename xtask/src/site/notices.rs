//! What the makers of the page's letters and signs ask to be said, from the app's own table of notices.

use std::path::Path;

use super::config::SiteConfig;
use super::faults::Faults;
use super::fill::Written;
use crate::licences::{LicenceError, Notice, Table, notices};

/// Where a fault in them stands.
const AT: &str = "xtask/notices.toml";

/// The notices of all that the page takes from elsewhere in the project.
pub(super) fn read(root: &Path, config: &SiteConfig, faults: &mut Faults) -> Vec<Notice> {
    let found = Table::load().and_then(|table| notices(&table, root, config.pictures.values()));
    found.unwrap_or_else(|e| {
        let why = match e {
            LicenceError::Table(why) => why,
            other => other.to_string(),
        };
        faults.add(AT, why);
        Vec::new()
    })
}

/// Refuses a page `made` that holds parts by others and none of their `notices`.
pub(super) fn said(notices: &[Notice], made: &Written, faults: &mut Faults) {
    // A page that stopped halfway may not have come to them.
    if faults.none() && !notices.is_empty() && !made.noticed {
        let why = "the page holds parts by others and no {{ @notices }}";
        faults.add(AT, why);
    }
}
