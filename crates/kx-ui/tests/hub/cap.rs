//! The guard's lift-back cap on the `[ui]` values the hub hands it (ADR-0064): past `lift_max` lifts within
//! `lift_window_s` it pauses for one window and logs once, then lifts again.

use crate::logs::{lines_of, warnings_of};
use crate::{FakeFace, Rig};
use kx_module_api::{Clock, Mono};
use kx_platform::ui::{LiftCap, Pause};
use kx_platform_fake::{FakeClock, GuardCall};
use kx_test_support::host::FakeHost;
use kx_ui::{MANIFEST, UiSettings};
use std::sync::Arc;
use std::time::Duration;

/// The clock's least step: a window less this has not passed yet.
const TICK: Duration = Duration::from_micros(1);

/// A cap on the values the hub last handed the guard, and a clock that moves only when told.
struct Lifts {
    cap: LiftCap,
    clock: FakeClock,
    max: u32,
    window: Duration,
}

impl Lifts {
    /// The cap `rig`'s hub set last.
    fn of(rig: &Rig) -> Self {
        let (max, window) = handed(rig);
        let mut cap = LiftCap::default();
        cap.set(max, window);
        let clock = FakeClock::new(Mono::default());
        Self {
            cap,
            clock,
            max,
            window,
        }
    }

    /// Takes the values the hub handed last, as the guard does.
    fn follow(&mut self, rig: &Rig) {
        (self.max, self.window) = handed(rig);
        self.cap.set(self.max, self.window);
    }

    /// One lift back now, logging a pause that starts as the guard does: true when it passes.
    fn lift(&mut self) -> bool {
        self.cap
            .allow(self.clock.now())
            .inspect_err(Pause::warn)
            .is_ok()
    }

    /// `n` lifts back now, and how many passed.
    fn lifts(&mut self, n: u32) -> u32 {
        (0..n).map(|_| u32::from(self.lift())).sum()
    }
}

/// The last cap the hub handed the guard, as (lifts, window).
fn handed(rig: &Rig) -> (u32, Duration) {
    let calls = rig.guard.calls();
    let last = calls.iter().rev().find_map(|c| match *c {
        GuardCall::CapLifts(max, window) => Some((max, window)),
        _ => None,
    });
    last.expect("the hub hands the guard its cap")
}

/// `s` whole seconds.
fn secs(s: u32) -> Duration {
    Duration::from_secs(u64::from(s))
}

/// Attaches the defaults with `max` lifts within `window_s` seconds, as a `[ui]` change restarts the module.
fn attach(rig: &Rig, max: u32, window_s: u32) {
    let ui = UiSettings::from_defaults().unwrap();
    let settings = UiSettings {
        lift_max: max,
        lift_window_s: window_s,
        ..ui
    };
    let mut host = FakeHost::new(&MANIFEST);
    rig.hub
        .attach(settings, Arc::new(FakeFace::default()), host.handle());
}

#[test]
fn guard_cap_the_hub_hands_the_ui_values_from_its_start_and_again_on_each_attach() {
    let rig = Rig::new();
    let ui = UiSettings::from_defaults().unwrap();
    let defaults = (ui.lift_max, secs(ui.lift_window_s));
    assert_eq!(handed(&rig), defaults, "before the module starts");
    let (more, longer) = (ui.lift_max + 1, ui.lift_window_s + 1);
    attach(&rig, more, longer);
    assert_eq!(handed(&rig), (more, secs(longer)), "a [ui] change");
}

#[test]
fn guard_cap_under_the_cap_every_lift_passes_and_each_leaves_the_count_a_window_later() {
    let mut cap = Lifts::of(&Rig::new());
    let step = cap.window / cap.max;
    for n in 0..cap.max {
        assert!(cap.lift(), "lift {n} is under the cap");
        cap.clock.advance(step);
    }
    cap.clock.set(Mono::default().saturating_add(cap.window));
    assert!(cap.lift(), "the first lift is a window old");
    assert!(!cap.lift(), "the second is still inside it");
}

#[test]
fn guard_cap_the_lift_past_lift_max_is_refused_and_one_warning_is_logged() {
    let mut cap = Lifts::of(&Rig::new());
    let max = cap.max;
    let warned = warnings_of(|| {
        assert_eq!(cap.lifts(max), max, "every lift up to the cap");
        assert!(!cap.lift(), "the lift past it");
        cap.clock.advance(cap.window.saturating_sub(TICK));
        assert_eq!(cap.lifts(max), 0, "the pause holds for the window");
    });
    assert_eq!(warned.len(), 1, "{warned:?}");
}

#[test]
fn guard_cap_the_warning_names_the_cap_alone() {
    let mut cap = Lifts::of(&Rig::new());
    let max = cap.max;
    let lines = lines_of(|| assert_eq!(cap.lifts(max + 1), max));
    assert_eq!(lines.len(), 1, "{lines:?}");
    let fields = format!(" max={max} window_s={}", cap.window.as_secs());
    assert!(
        lines[0].ends_with(&fields),
        "no window, title or handle: {lines:?}"
    );
}

#[test]
fn guard_cap_lifting_starts_again_once_the_window_has_passed() {
    let mut cap = Lifts::of(&Rig::new());
    let max = cap.max;
    let warned = warnings_of(|| {
        assert_eq!(cap.lifts(max + 1), max, "a pause starts");
        cap.clock.advance(cap.window);
        assert_eq!(cap.lifts(max), max, "a full count again");
        assert!(!cap.lift(), "and a new pause");
    });
    assert_eq!(warned.len(), 2, "one warning per pause: {warned:?}");
}

#[test]
fn guard_cap_new_values_end_a_pause_and_count_from_the_next_lift() {
    let rig = Rig::new();
    let mut cap = Lifts::of(&rig);
    let (old, ui) = (cap.max, rig.hub.settings());
    assert_eq!(cap.lifts(old + 1), old, "a pause on the old values");
    attach(&rig, ui.lift_max / 2, ui.lift_window_s / 2);
    cap.follow(&rig);
    cap.clock.advance(cap.window.saturating_sub(TICK));
    assert!(!cap.lift(), "the shorter window has not passed");
    cap.clock.advance(TICK);
    assert_eq!(
        cap.lifts(old),
        cap.max,
        "the smaller cap after the shorter window"
    );
}

#[test]
fn guard_cap_a_refusal_says_when_its_pause_ends_and_a_lift_then_passes() {
    let mut cap = Lifts::of(&Rig::new());
    let max = cap.max;
    assert_eq!(cap.lifts(max), max);
    let first = cap.cap.allow(cap.clock.now()).unwrap_err();
    assert_eq!(
        first,
        Pause {
            left: cap.window,
            reached: Some((max, cap.window))
        },
        "it starts the pause"
    );
    let step = cap.window / 4;
    cap.clock.advance(step);
    let later = cap.cap.allow(cap.clock.now()).unwrap_err();
    let left = cap.window.saturating_sub(step);
    assert_eq!(
        later,
        Pause {
            left,
            reached: None
        },
        "inside the pause, quietly"
    );
    cap.clock.advance(later.left.saturating_sub(TICK));
    assert!(!cap.lift(), "a tick before it ends");
    cap.clock.advance(TICK);
    assert!(cap.lift(), "the lift as it ends passes");
}

#[test]
fn guard_cap_a_cap_of_none_still_lets_one_lift_through() {
    let mut cap = LiftCap::default();
    cap.set(0, secs(1));
    assert!(
        cap.allow(Mono::default()).is_ok(),
        "the cap is at least one"
    );
    assert!(cap.allow(Mono::default()).is_err());
}

#[test]
fn guard_cap_before_any_values_every_lift_passes_quietly() {
    let mut cap = LiftCap::default();
    let most = UiSettings::from_defaults().unwrap().lift_max;
    let warned = warnings_of(|| assert!((0..=most).all(|_| cap.allow(Mono::default()).is_ok())));
    assert!(warned.is_empty(), "{warned:?}");
}
