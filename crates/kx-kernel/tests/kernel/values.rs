//! `Kernel::set_values`: several values checked and saved once, announced, then a restart of the owner and its
//! dependents, or none for a live section; the disabled list keeps its own path.

#![allow(
    clippy::unwrap_used,
    reason = "these fixture helpers run only in tests, where a failed setup should fail the test"
)]

use crate::desk_check::{A as PAIRED, paired, table};
use crate::record::{Did, Mode, Switch};
use crate::rig::{Rig, Seen};
use crate::samples::{Alpha, LEVEL_KEY, LEVEL_SPEC, LOOSE_SPEC, MAX_LEVEL, NEW_LEVEL, sample};
use kx_kernel::{KEPT_KEY, KERNEL, KernelError, Phase};
use kx_module_api::ModuleState::{self, Active, Failed, Starting, Stopped, Stopping};
use kx_module_api::{ModuleId, ServiceKey, SettingsChanged, SettingsSpec, keys};
use kx_settings::StoreError;
use std::fs;
use toml::{Table, Value};

const A: ModuleId = ModuleId::new("a");
const B: ModuleId = ModuleId::new("b");
const C: ModuleId = ModuleId::new("c");
/// A package folder's name, as `kept_copies` holds it.
const PACKAGE: &str = "Pkg_x";

/// The level spec, re-read by its module on `SettingsChanged`.
static LIVE_SPEC: SettingsSpec = SettingsSpec {
    live: true,
    ..LEVEL_SPEC
};

/// A on `spec` providing Alpha, B needing it, and C on its own, booted.
fn running(spec: &'static SettingsSpec, a: &Switch) -> Rig {
    let mut rig = Rig::new();
    rig.add(sample(A).provides(&[Alpha::ID]).settings(spec).switch(a));
    rig.add(sample(B).requires(&[Alpha::ID]));
    rig.add(sample(C));
    rig.kernel.boot().unwrap();
    rig.log.clear();
    rig
}

/// The level `level` as a write.
fn level(level: i64) -> Table {
    Table::from_iter([(LEVEL_KEY.to_owned(), Value::Integer(level))])
}

/// The kernel's section with the log level and a kept copy, two values in one write.
fn two_kernel_values() -> Table {
    let kept = Value::Array(vec![Value::from(PACKAGE)]);
    let mut values = Table::from_iter([(KEPT_KEY.to_owned(), kept)]);
    values.insert("log_level".to_owned(), Value::from("debug"));
    values
}

#[test]
fn several_values_are_checked_together_saved_once_and_restart_their_owner_once() {
    let (mut rig, _desk) = paired(None);
    let seen = rig.moves().len();
    rig.kernel
        .set_values(PAIRED, table("low = 6\nhigh = 8"))
        .unwrap();
    let moves = rig.moves().split_off(seen);
    let states: Vec<ModuleState> = moves
        .into_iter()
        .filter(|(m, _)| *m == PAIRED)
        .map(|(_, s)| s)
        .collect();
    assert_eq!(states, [Stopping, Stopped, Starting, Active], "one restart");
    let files = rig.files();
    let text = fs::read_to_string(&files.settings).unwrap();
    assert!(
        text.contains("low = 6") && text.contains("high = 8"),
        "{text}"
    );
    assert!(
        !files.previous.exists(),
        "one save: a second keeps the first as the previous copy"
    );
}

#[test]
fn the_kernels_values_are_saved_and_restart_nothing() {
    let mut rig = running(&LEVEL_SPEC, &Switch::new(Mode::Succeed));
    rig.kernel.set_values(KERNEL, two_kernel_values()).unwrap();
    assert_eq!(rig.log.all(), [], "they apply at the next start");
    let own = rig.kernel.kernel_settings().unwrap();
    let want = (vec![PACKAGE.to_owned()], "debug".to_owned());
    assert_eq!((own.kept_copies, own.log_level), want);
    assert!(!rig.files().previous.exists(), "one save");
}

#[test]
fn a_write_is_announced_once_and_restarts_the_owner_and_its_dependents_once() {
    let mut rig = running(&LEVEL_SPEC, &Switch::new(Mode::Succeed));
    let (changed, _watch) = Seen::<SettingsChanged>::watch(&rig.kernel.bus());
    rig.kernel.set_values(A, level(NEW_LEVEL)).unwrap();
    assert_eq!(changed.all(), [SettingsChanged { module: A }]);
    assert_eq!(rig.log.stops(), [B, A], "C keeps running");
    assert_eq!(rig.log.starts(), [A, B]);
    assert!(rig.log.all().contains(&Did::Saw(A, NEW_LEVEL)));
    assert!([A, B, C].iter().all(|&m| rig.state(m) == Some(Active)));
}

#[test]
fn a_live_section_is_saved_and_announced_but_never_restarted() {
    let mut rig = running(&LIVE_SPEC, &Switch::new(Mode::Succeed));
    let (changed, _watch) = Seen::<SettingsChanged>::watch(&rig.kernel.bus());
    let moves = rig.moves().len();
    rig.kernel.set_values(A, level(NEW_LEVEL)).unwrap();
    assert_eq!(changed.all(), [SettingsChanged { module: A }]);
    assert_eq!(rig.log.all(), [], "the module re-reads itself");
    assert_eq!(rig.moves().len(), moves, "no state moved");
    let text = fs::read_to_string(rig.files().settings).unwrap();
    assert!(
        text.contains(&format!("{LEVEL_KEY} = {NEW_LEVEL}")),
        "{text}"
    );
}

#[test]
fn a_failed_live_module_is_tried_again_with_the_new_values() {
    let a = Switch::new(Mode::Fail);
    let mut rig = running(&LIVE_SPEC, &a);
    assert_eq!([A, B].map(|m| rig.state(m)), [Some(Failed), Some(Failed)]);
    a.set(Mode::Succeed);
    rig.kernel.set_values(A, level(NEW_LEVEL)).unwrap();
    assert_eq!([A, B].map(|m| rig.state(m)), [Some(Active), Some(Active)]);
    assert!(rig.log.all().contains(&Did::Saw(A, NEW_LEVEL)));
}

#[test]
fn an_equal_write_saves_announces_and_restarts_nothing() {
    let mut rig = running(&LEVEL_SPEC, &Switch::new(Mode::Succeed));
    let (changed, _watch) = Seen::<SettingsChanged>::watch(&rig.kernel.bus());
    let defaults: Table = LEVEL_SPEC.defaults.parse().unwrap();
    rig.kernel.set_values(A, defaults).unwrap();
    rig.kernel.set_values(A, Table::new()).unwrap();
    assert_eq!((rig.log.all(), changed.all()), (vec![], vec![]));
    assert!(!rig.files().settings.exists(), "nothing saved");
}

#[test]
fn the_disabled_list_is_refused_even_beside_another_value_and_nothing_changes() {
    let mut rig = running(&LEVEL_SPEC, &Switch::new(Mode::Succeed));
    let mut values = two_kernel_values();
    values.insert("disabled".to_owned(), Value::Array(vec![A.as_str().into()]));
    let refused = rig.kernel.set_values(KERNEL, values);
    assert!(
        matches!(refused, Err(KernelError::SwitchKey)),
        "{refused:?}"
    );
    let high = rig.kernel.set_values(A, level(MAX_LEVEL + 1));
    assert!(matches!(
        high,
        Err(KernelError::Settings(StoreError::Settings(_)))
    ));
    assert_eq!(rig.log.all(), [], "nothing restarted");
    assert!(!rig.files().settings.exists(), "nothing saved");
}

#[test]
fn a_write_before_the_kernel_runs_is_refused() {
    let mut rig = Rig::new();
    rig.add(sample(A).settings(&LEVEL_SPEC));
    let early = rig.kernel.set_values(A, level(NEW_LEVEL));
    assert!(matches!(early, Err(KernelError::WrongPhase(Phase::Setup))));
}

#[test]
fn a_write_whose_save_fails_holds_for_the_run_and_tells_once() {
    let mut rig = Rig::new();
    rig.add(sample(A).settings(&LOOSE_SPEC));
    fs::write(rig.data(), "a file where the data folder should be").unwrap();
    rig.kernel.boot().unwrap();
    rig.kernel.set_values(A, level(NEW_LEVEL)).unwrap();
    rig.kernel.set_values(A, level(NEW_LEVEL + 1)).unwrap();
    assert!(
        rig.log.all().contains(&Did::Saw(A, NEW_LEVEL + 1)),
        "it holds"
    );
    let unsaved = rig
        .notice_keys()
        .into_iter()
        .filter(|&k| k == keys::SETTINGS_UNSAVED);
    assert_eq!(unsaved.count(), 1, "{:?}", rig.notices());
}
