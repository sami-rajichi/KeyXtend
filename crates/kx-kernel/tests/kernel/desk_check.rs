//! The desk's check answers as the settings file would: each change `try_values` accepts, `set_values` stores, and each
//! one it refuses, `set_values` refuses with the same error; trying changes nothing.

#![allow(
    clippy::unwrap_used,
    reason = "these fixture helpers run only in tests, where a failed setup should fail the test"
)]

use crate::desk::{clerked, desk};
use crate::rig::Rig;
use kx_kernel::{KERNEL, KernelError};
use kx_module_api::ModuleState::Active;
use kx_module_api::ports::SettingsDesk;
use kx_module_api::{
    Manifest, Module, ModuleCx, ModuleError, ModuleId, Settings, SettingsError, SettingsSpec,
    refuse_if, validate_as, within,
};
use kx_settings::StoreError;
use proptest::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Arc;
use toml::{Table, Value};

/// The module on the pair spec.
pub const A: ModuleId = ModuleId::new("a");
/// The highest `high` the pair takes.
const MOST: i64 = 9;
/// How far past the range the property's values reach.
const PAST: i64 = 3;
/// How many writes one property case makes.
const WRITES: usize = 6;
/// How many cases the property runs; each boots a kernel.
const CASES: u32 = 32;

/// A pair whose `low` may not pass `high`, and `high` at most `MOST`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    low: i64,
    high: i64,
}

impl Settings for Pair {
    fn check(&self) -> Result<(), SettingsError> {
        within("high", self.high, &(0..=MOST))?;
        refuse_if(self.low > self.high, "low must not pass high")
    }
}

/// The pair's spec: low 1, high 5.
static PAIR_SPEC: SettingsSpec = SettingsSpec {
    version: 1,
    defaults: "low = 1\nhigh = 5\n",
    migrations: &[],
    validate: validate_as::<Pair>,
    page: "",
    live: false,
    offers: None,
};

/// A's manifest: the pair spec and nothing else.
static PAIRED: Manifest = Manifest {
    id: A,
    version: env!("CARGO_PKG_VERSION"),
    requires: &[],
    provides: &[],
    capabilities: &[],
    settings: Some(&PAIR_SPEC),
    essential: false,
};

/// A module on the pair spec that starts without reading it.
struct Owner;

impl Module for Owner {
    fn manifest(&self) -> &'static Manifest {
        &PAIRED
    }

    fn start(&mut self, _: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        Ok(())
    }
}

/// A running kernel with A on the pair spec, after `file` was saved, and the desk.
pub fn paired(file: Option<&str>) -> (Rig, Arc<dyn SettingsDesk>) {
    let (mut rig, got) = clerked();
    if let Some(text) = file {
        fs::create_dir_all(rig.data()).unwrap();
        fs::write(rig.files().settings, text).unwrap();
    }
    rig.kernel.add(Box::new(Owner)).unwrap();
    rig.kernel.boot().unwrap();
    assert_eq!(rig.state(A), Some(Active));
    (rig, desk(&got))
}

/// `owner`'s values on the desk.
fn values(desk: &dyn SettingsDesk, owner: ModuleId) -> Table {
    let sections = desk.sections();
    sections
        .into_iter()
        .find(|s| s.owner == owner)
        .unwrap()
        .values
}

/// Tries `changes`, then sets them, and checks both answer alike and the try changed nothing.
fn alike(rig: &mut Rig, desk: &dyn SettingsDesk, owner: ModuleId, changes: &Table) {
    let before = values(desk, owner);
    let tried = desk.try_values(owner, changes);
    assert_eq!(values(desk, owner), before, "trying changes nothing");
    let set = rig.kernel.set_values(owner, changes.clone());
    match (&tried, &set) {
        (Ok(()), Ok(())) => {
            let after = values(desk, owner);
            assert!(
                changes.iter().all(|(k, v)| after.get(k) == Some(v)),
                "stored"
            );
        }
        (Err(why), Err(KernelError::Settings(StoreError::Settings(same)))) => {
            assert_eq!(why, same);
            assert_eq!(values(desk, owner), before, "nothing stored");
        }
        (Err(SettingsError::Invalid(why)), Err(refused)) => {
            assert_eq!(why, &refused.to_string(), "the store's own refusal");
            assert_eq!(values(desk, owner), before, "nothing stored");
        }
        _ => panic!("tried {tried:?} but set {set:?}"),
    }
}

/// The table of `text`.
pub fn table(text: &str) -> Table {
    text.parse().unwrap()
}

#[test]
fn try_values_answers_as_the_file_would_in_range_out_of_range_and_for_a_broken_pair() {
    let cases = [
        "high = 7",
        "high = 10",
        "low = 6",
        "low = 6\nhigh = 8",
        "high = \"x\"",
        "stray = 1",
        "version = 1",
    ];
    for text in cases {
        let (mut rig, desk) = paired(None);
        alike(&mut rig, &*desk, A, &table(text));
    }
}

#[test]
fn try_values_refuses_a_broken_pair_and_takes_it_mended_together() {
    let (_rig, desk) = paired(None);
    let why = SettingsError::Invalid("low must not pass high".to_owned());
    assert_eq!(desk.try_values(A, &table("low = 6")), Err(why));
    assert_eq!(desk.try_values(A, &table("low = 6\nhigh = 8")), Ok(()));
}

#[test]
fn try_values_refuses_a_newer_section_an_unknown_owner_and_the_disabled_list() {
    let (mut rig, desk) = paired(Some("[a]\nversion = 2\nlow = 3\n"));
    alike(&mut rig, &*desk, A, &table("high = 7"));
    let nobody = ModuleId::new("nobody");
    let unknown = desk.try_values(nobody, &table("high = 7"));
    let set = rig.kernel.set_values(nobody, table("high = 7"));
    let refused = set.map_err(|e| SettingsError::Invalid(e.to_string()));
    assert_eq!(unknown, refused);
    assert!(unknown.is_err());
    let off = table("disabled = [\"a\"]\nlog_level = \"debug\"");
    alike(&mut rig, &*desk, KERNEL, &off);
    alike(&mut rig, &*desk, KERNEL, &table("log_level = \"debug\""));
}

/// One random change: low, high or both, sometimes past the range.
fn change() -> impl Strategy<Value = Table> {
    let value = || prop::option::of(-PAST..=MOST + PAST);
    (value(), value()).prop_map(|(low, high)| {
        let keys = [("low", low), ("high", high)].into_iter();
        keys.filter_map(|(k, v)| Some((k.to_owned(), Value::Integer(v?))))
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn try_values_accepts_exactly_what_set_values_stores(
        writes in prop::collection::vec(change(), 1..=WRITES)
    ) {
        let (mut rig, desk) = paired(None);
        for changes in &writes {
            alike(&mut rig, &*desk, A, changes);
        }
    }
}
