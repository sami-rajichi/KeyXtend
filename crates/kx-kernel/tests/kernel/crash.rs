//! A module whose own thread panics: it tells the user, as each module with an actor does, and Try again starts it
//! again although its start once succeeded.

#![allow(
    clippy::unwrap_used,
    reason = "these fixture helpers run only in tests, where a failed setup should fail the test"
)]

use crate::desk::{CLERK, clerked, desk};
use crate::record::{Log, Mode, SamplePanic, Switch};
use crate::rig::{Rig, failed};
use crate::samples::{Alpha, Beta, LEVEL_KEY, LEVEL_SPEC, NEW_LEVEL, sample, service};
use kx_kernel::KernelError;
use kx_module_api::ModuleState::{Active, Failed};
use kx_module_api::ports::FeatureState;
use kx_module_api::{
    Bus, Manifest, Module, ModuleCx, ModuleError, ModuleId, Notice, ServiceKey, SettingsSpec, keys,
};
use std::panic::resume_unwind;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use toml::Value;

const A: ModuleId = ModuleId::new("a");
const B: ModuleId = ModuleId::new("b");
const C: ModuleId = ModuleId::new("c");

/// The level spec of a module that reads its own changes while it runs.
static LIVE_SPEC: SettingsSpec = SettingsSpec {
    live: true,
    ..LEVEL_SPEC
};

/// A module's running thread, which a message on its channel ends in a panic.
type Run = Arc<Mutex<Option<(Sender<()>, JoinHandle<()>)>>>;

/// A module with an actor thread, as the clipboard's: a panic there tells `module-failed`, then ends the thread.
struct Acting {
    manifest: &'static Manifest,
    run: Run,
}

impl Acting {
    /// Ends the thread, crashed or not, and waits for it.
    fn halt(&self) {
        let run = self.run.lock().unwrap().take();
        if let Some((tx, thread)) = run {
            drop(tx);
            let _ = thread.join();
        }
    }
}

impl Module for Acting {
    fn manifest(&self) -> &'static Manifest {
        self.manifest
    }

    fn start(&mut self, cx: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        cx.provide::<Alpha>(service(Alpha::ID, A.as_str(), &Log::default()))?;
        let ((tx, crash), bus) = (mpsc::channel(), cx.bus());
        let thread = thread::spawn(move || {
            if crash.recv().is_ok() {
                tell(&bus, A);
                resume_unwind(Box::new(SamplePanic));
            }
        });
        *self.run.lock().unwrap() = Some((tx, thread));
        Ok(())
    }

    fn stop(&mut self) {
        self.halt();
    }
}

/// What a module's thread tells as it panics.
fn tell(bus: &Bus, id: ModuleId) {
    bus.publish(&Notice::about(keys::MODULE_FAILED, id))
        .unwrap();
}

/// Adds A, acting with `spec`, to `rig`, and B, which needs A's service; gives A's thread.
fn acting(rig: &mut Rig, spec: &'static SettingsSpec) -> Run {
    acting_for(rig, spec, &Switch::new(Mode::Succeed))
}

/// As `acting`, with B steered by `b`.
fn acting_for(rig: &mut Rig, spec: &'static SettingsSpec, b: &Switch) -> Run {
    let run = Run::default();
    let manifest = Box::leak(Box::new(Manifest {
        id: A,
        version: env!("CARGO_PKG_VERSION"),
        requires: &[],
        provides: &[Alpha::ID],
        capabilities: &[],
        settings: Some(spec),
        essential: false,
    }));
    let module = Acting {
        manifest,
        run: Arc::clone(&run),
    };
    rig.kernel.add(Box::new(module)).unwrap();
    let b_shape = sample(B).requires(&[Alpha::ID]).provides(&[Beta::ID]);
    rig.add(b_shape.switch(b));
    run
}

/// Ends A's thread in a panic and waits until it is gone.
fn crash(run: &Run) {
    let (tx, thread) = run.lock().unwrap().take().unwrap();
    tx.send(()).unwrap();
    assert!(thread.join().is_err(), "the thread panicked");
}

/// True while A's thread runs.
fn runs(run: &Run) -> bool {
    run.lock().unwrap().is_some()
}

#[test]
fn try_again_starts_a_module_whose_own_thread_crashed() {
    let mut rig = Rig::new();
    let run = acting(&mut rig, &LEVEL_SPEC);
    rig.kernel.boot().unwrap();
    crash(&run);
    assert_eq!(rig.notices(), [failed(A)], "the banner offers Try again");
    let again = rig.kernel.retry(A);
    assert!(again.is_ok(), "{again:?}");
    assert!(runs(&run), "its thread runs again");
    assert_eq!([A, B].map(|m| rig.state(m)), [Some(Active), Some(Active)]);
    assert_eq!(rig.log.starts(), [B, B], "its dependent took the new one");
}

#[test]
fn try_again_after_a_crash_also_starts_the_dependents_that_had_failed() {
    let (mut rig, b) = (Rig::new(), Switch::new(Mode::Fail));
    let run = acting_for(&mut rig, &LEVEL_SPEC, &b);
    rig.add(sample(C).requires(&[Beta::ID]));
    rig.kernel.boot().unwrap();
    let states = |rig: &Rig| [A, B, C].map(|m| rig.state(m));
    assert_eq!(states(&rig), [Some(Active), Some(Failed), Some(Failed)]);
    crash(&run);
    b.set(Mode::Succeed);
    rig.kernel.retry(A).unwrap();
    assert_eq!(states(&rig), [Some(Active); 3]);
    assert_eq!(rig.log.starts(), [B, B, C], "each started once");
}

#[test]
fn a_module_that_came_back_is_not_tried_again_until_it_crashes_again() {
    let mut rig = Rig::new();
    let run = acting(&mut rig, &LEVEL_SPEC);
    rig.kernel.boot().unwrap();
    for _ in 0..2 {
        crash(&run);
        rig.kernel.retry(A).unwrap();
        let again = rig.kernel.retry(A);
        assert!(
            matches!(again, Err(KernelError::NotFailed(m)) if m == A),
            "{again:?}"
        );
    }
}

#[test]
fn settings_shows_a_crashed_module_as_failed_until_it_runs_again() {
    let (mut rig, got) = clerked();
    let run = acting(&mut rig, &LEVEL_SPEC);
    rig.kernel.boot().unwrap();
    let desk = desk(&got);
    let states = || desk.features().iter().map(|f| (f.id, f.state)).collect();
    let on = [CLERK, A, B].map(|m| (m, FeatureState::On));
    let shown: Vec<_> = states();
    assert_eq!(shown, on);
    crash(&run);
    let shown: Vec<_> = states();
    assert_eq!(shown, [on[0], (A, FeatureState::Failed), on[2]]);
    rig.kernel.retry(A).unwrap();
    let shown: Vec<_> = states();
    assert_eq!(shown, on);
}

#[test]
fn a_crashed_module_that_reads_its_own_changes_starts_again_at_one() {
    let mut rig = Rig::new();
    let run = acting(&mut rig, &LIVE_SPEC);
    rig.kernel.boot().unwrap();
    let level = |rig: &mut Rig, to| {
        let set = rig.kernel.set_setting(A, LEVEL_KEY, Value::Integer(to));
        assert!(set.is_ok(), "{set:?}");
    };
    level(&mut rig, NEW_LEVEL);
    assert_eq!(rig.log.starts(), [B], "a running one is left alone");
    crash(&run);
    level(&mut rig, NEW_LEVEL + 1);
    assert!(runs(&run), "its thread runs again");
    assert_eq!(rig.log.starts(), [B, B]);
}

#[test]
fn switching_a_crashed_module_off_and_on_also_clears_the_crash() {
    let mut rig = Rig::new();
    let run = acting(&mut rig, &LEVEL_SPEC);
    rig.kernel.boot().unwrap();
    crash(&run);
    rig.kernel.set_enabled(A, false).unwrap();
    rig.kernel.set_enabled(A, true).unwrap();
    assert!(runs(&run));
    let again = rig.kernel.retry(A);
    assert!(matches!(again, Err(KernelError::NotFailed(_))), "{again:?}");
}
