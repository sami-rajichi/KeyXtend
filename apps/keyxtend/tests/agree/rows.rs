//! Each settings row a system's ships table hides is a real one, and no row that still shows leans on it.

use crate::fakes::{ports, tray};
use keyxtend::boot::modules;
use keyxtend::hidden::Run;
use kx_module_api::page::Page;
use kx_module_api::{HostOs, ModuleId};
use kx_platform::ships::{MODULES, Ships};
use kx_ui::Hub;
use std::collections::BTreeMap;

/// The ships table of the `$os` adapter, read as text so every system's is checked on each.
macro_rules! table {
    ($os:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../crates/kx-platform-",
            $os,
            "/src/ships.toml"
        ))
    };
}

/// Each system's name with its ships table.
const SHIPS: [(&str, &str); 3] = [
    ("windows", table!("windows")),
    ("linux", table!("linux")),
    ("macos", table!("macos")),
];

/// The settings page of each module this build has.
fn pages() -> BTreeMap<ModuleId, Option<Page>> {
    let (hub, _requests) = Hub::new(ports(tray()), HostOs::Windows).unwrap();
    let all = modules(&hub, &Run::Normal, &Ships::every());
    let page = |m: &dyn kx_module_api::Module| m.manifest().settings?.page().unwrap();
    all.iter()
        .map(|m| (m.manifest().id, page(m.as_ref())))
        .collect()
}

#[test]
fn every_hidden_row_is_a_row_and_no_shown_one_leans_on_it() {
    let pages = pages();
    for (system, table) in SHIPS {
        for (owner, key) in Ships::parse(table).unwrap().hides() {
            let Some(page) = pages.get(&owner) else {
                assert!(MODULES.contains(&owner), "{system}: {owner}");
                continue;
            };
            let rows = &page.as_ref().unwrap().rows;
            assert!(rows.iter().any(|r| r.key == key), "{system}: {owner}.{key}");
            let leans = rows.iter().find(|r| r.under.as_deref() == Some(key));
            assert!(leans.is_none(), "{system}: {leans:?} is under {key}");
        }
    }
}

#[test]
fn windows_hides_no_row() {
    let ships = Ships::parse(SHIPS[0].1).unwrap();
    assert_eq!(ships.hides().count(), 0);
}
