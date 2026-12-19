//! The settings rows the app hides because they do nothing on its system: gone from the desk's page, their value kept.

#![allow(
    clippy::unwrap_used,
    reason = "these fixture helpers run only in tests, where a failed setup should fail the test"
)]

use crate::desk::{PAGED_SPEC, clerked, desk};
use crate::rig::Rig;
use crate::samples::{LEVEL_KEY, NEW_LEVEL, sample};
use kx_kernel::{KernelError, Phase};
use kx_module_api::ModuleId;
use kx_module_api::ports::OwnerSection;
use toml::Value;

const A: ModuleId = ModuleId::new("a");
const B: ModuleId = ModuleId::new("b");

/// A and B with the level's one-row page, `hidden` hidden, booted: what the clerk reads on the desk.
fn sections(hidden: &[(ModuleId, &str)]) -> (Rig, Vec<OwnerSection>) {
    let (mut rig, got) = clerked();
    for id in [A, B] {
        rig.add(sample(id).settings(&PAGED_SPEC));
    }
    for &(owner, key) in hidden {
        rig.kernel.hide_row(owner, key).unwrap();
    }
    rig.kernel.boot().unwrap();
    (rig, desk(&got).sections())
}

/// The row keys of `owner`'s page in `sections`.
fn rows(sections: &[OwnerSection], owner: ModuleId) -> Vec<String> {
    let section = sections.iter().find(|s| s.owner == owner).unwrap();
    let page = section.page.as_ref().unwrap();
    page.rows.iter().map(|r| r.key.clone()).collect()
}

#[test]
fn a_hidden_row_leaves_only_its_owners_page() {
    let (_rig, shown) = sections(&[(A, LEVEL_KEY)]);
    assert_eq!(rows(&shown, A), [""; 0]);
    assert_eq!(rows(&shown, B), [LEVEL_KEY]);
}

#[test]
fn a_hidden_rows_setting_still_reads_and_saves() {
    let (mut rig, _) = sections(&[(A, LEVEL_KEY)]);
    let level = Value::Integer(NEW_LEVEL);
    rig.kernel.set_setting(A, LEVEL_KEY, level).unwrap();
}

#[test]
fn a_key_no_row_has_hides_nothing() {
    let (_rig, shown) = sections(&[(A, "other")]);
    assert_eq!(rows(&shown, A), [LEVEL_KEY]);
}

#[test]
fn a_row_is_hidden_only_in_setup() {
    let mut rig = Rig::new();
    rig.kernel.load().unwrap();
    let late = rig.kernel.hide_row(A, LEVEL_KEY);
    assert!(
        matches!(late, Err(KernelError::WrongPhase(Phase::Loaded))),
        "{late:?}"
    );
}
