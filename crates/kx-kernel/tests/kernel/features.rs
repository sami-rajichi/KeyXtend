//! The Features page's states on the desk: on, off, kept off, blocked, waiting for a provider that is off or failed,
//! and failed, as the kernel posts them after each call; an essential module is never listed or switched off.

#![allow(
    clippy::unwrap_used,
    reason = "these fixture helpers run only in tests, where a failed setup should fail the test"
)]

use crate::desk::{CLERK, clerked, desk};
use crate::record::{Mode, Switch};
use crate::samples::{Alpha, BROKEN_SPEC, Beta, Gamma, LEVEL_KEY, LEVEL_SPEC, NEW_LEVEL, sample};
use kx_kernel::KernelError;
use kx_module_api::ModuleState::{Active, Failed, Stopped};
use kx_module_api::ports::{FeatureState, SettingsDesk};
use kx_module_api::{ModuleId, ServiceKey};
use toml::{Table, Value};

const A: ModuleId = ModuleId::new("a");
const B: ModuleId = ModuleId::new("b");
const C: ModuleId = ModuleId::new("c");

/// The feature state of `id` on the desk.
fn state_of(desk: &dyn SettingsDesk, id: ModuleId) -> Option<FeatureState> {
    desk.features()
        .into_iter()
        .find(|f| f.id == id)
        .map(|f| f.state)
}

#[test]
fn features_show_on_off_failed_and_waiting_for_a_switched_off_provider() {
    let ((mut rig, got), c) = (clerked(), Switch::new(Mode::Fail));
    rig.off_in_file(&[A]);
    rig.add(sample(A).provides(&[Alpha::ID]));
    rig.add(sample(B).requires(&[Alpha::ID]));
    rig.add(sample(C).switch(&c));
    rig.kernel.boot().unwrap();
    let desk = desk(&got);
    let all: Vec<ModuleId> = desk.features().iter().map(|f| f.id).collect();
    assert_eq!(all, [CLERK, A, B, C], "every module, in added order");
    let states = [CLERK, A, B, C].map(|m| state_of(&*desk, m));
    let want = [
        FeatureState::On,
        FeatureState::Off,
        FeatureState::Waits(A),
        FeatureState::Failed,
    ];
    assert_eq!(states, want.map(Some));
    rig.kernel.set_enabled(A, true).unwrap();
    assert_eq!(state_of(&*desk, A), Some(FeatureState::On));
    assert_eq!(
        state_of(&*desk, B),
        Some(FeatureState::On),
        "it follows its provider"
    );
    rig.kernel.set_enabled(B, false).unwrap();
    assert_eq!(state_of(&*desk, B), Some(FeatureState::Off));
    c.set(Mode::Succeed);
    rig.kernel.retry(C).unwrap();
    assert_eq!(state_of(&*desk, C), Some(FeatureState::On), "Try again");
}

#[test]
fn an_essential_module_is_never_listed_and_never_switched_off() {
    let (mut rig, got) = clerked();
    rig.off_in_file(&[A]);
    rig.add(sample(A).essential());
    rig.add(sample(B));
    rig.kernel.boot().unwrap();
    assert_eq!(
        rig.state(A),
        Some(Active),
        "a hand-edited file cannot switch it off"
    );
    let all: Vec<ModuleId> = desk(&got).features().iter().map(|f| f.id).collect();
    assert_eq!(all, [CLERK, B], "Settings never offers its switch");
    let refused = rig.kernel.set_enabled(A, false);
    assert!(
        matches!(refused, Err(KernelError::Essential(m)) if m == A),
        "{refused:?}"
    );
    assert_eq!(rig.state(A), Some(Active));
}

#[test]
fn a_module_that_can_never_start_shows_blocked_and_its_dependent_waits_for_it() {
    let (mut rig, got) = clerked();
    rig.add(sample(A).provides(&[Alpha::ID]).settings(&BROKEN_SPEC));
    rig.add(sample(B).requires(&[Gamma::ID]));
    rig.add(sample(C).requires(&[Alpha::ID]));
    rig.kernel.boot().unwrap();
    let desk = desk(&got);
    let states = [A, B, C].map(|m| state_of(&*desk, m));
    let want = [
        FeatureState::Blocked,
        FeatureState::Blocked,
        FeatureState::Waits(A),
    ];
    assert_eq!(
        states,
        want.map(Some),
        "a broken spec, then a missing provider"
    );
    let retry = rig.kernel.retry(A);
    assert!(
        matches!(retry, Err(KernelError::NotStartable(m)) if m == A),
        "{retry:?}"
    );
    assert_eq!(state_of(&*desk, A), Some(FeatureState::Blocked));
}

#[test]
fn a_switched_on_module_stopped_behind_a_failed_provider_waits_for_it() {
    let ((mut rig, got), a) = (clerked(), Switch::new(Mode::Succeed));
    rig.add(sample(A).provides(&[Alpha::ID]).switch(&a));
    rig.add(sample(B).requires(&[Alpha::ID]).provides(&[Beta::ID]));
    rig.add(sample(C).requires(&[Beta::ID]));
    rig.kernel.boot().unwrap();
    rig.kernel.set_enabled(A, false).unwrap();
    a.set(Mode::Fail);
    rig.kernel.set_enabled(A, true).unwrap();
    let moved = [A, B, C].map(|m| rig.state(m));
    assert_eq!(moved, [Some(Failed), Some(Stopped), Some(Stopped)]);
    let desk = desk(&got);
    let states = [A, B, C].map(|m| state_of(&*desk, m));
    let want = [
        FeatureState::Failed,
        FeatureState::Waits(A),
        FeatureState::Waits(A),
    ];
    assert_eq!(states, want.map(Some), "never On while stopped");
    a.set(Mode::Succeed);
    rig.kernel.retry(A).unwrap();
    let states = [A, B, C].map(|m| state_of(&*desk, m));
    assert_eq!(states, [Some(FeatureState::On); 3]);
}

#[test]
fn a_write_whose_restart_fails_shows_the_feature_failed() {
    let ((mut rig, got), a) = (clerked(), Switch::new(Mode::Succeed));
    rig.add(sample(A).settings(&LEVEL_SPEC).switch(&a));
    rig.kernel.boot().unwrap();
    a.set(Mode::Fail);
    let level = Table::from_iter([(LEVEL_KEY.to_owned(), Value::Integer(NEW_LEVEL))]);
    rig.kernel.set_values(A, level).unwrap();
    assert_eq!(state_of(&*desk(&got), A), Some(FeatureState::Failed));
}

#[test]
fn a_feature_kept_off_by_a_fresh_run_shows_kept_off_and_switching_it_on_is_refused() {
    let (mut rig, got) = clerked();
    rig.add(sample(A));
    rig.add(sample(B));
    rig.kernel.fresh(&[A]).unwrap();
    rig.kernel.boot().unwrap();
    let desk = desk(&got);
    assert_eq!(state_of(&*desk, A), Some(FeatureState::KeptOff));
    let refused = rig.kernel.set_enabled(A, true);
    assert!(
        matches!(refused, Err(KernelError::KeptOff(m)) if m == A),
        "{refused:?}"
    );
    assert_eq!(
        state_of(&*desk, A),
        Some(FeatureState::KeptOff),
        "still explained"
    );
    rig.kernel.set_enabled(B, false).unwrap();
    assert_eq!(
        state_of(&*desk, B),
        Some(FeatureState::Off),
        "only the run's list is kept off"
    );
}
