//! The pointer device's trips to a scroll target and back, and when it makes none.

use super::FakeWire;
use crate::wayland::pointer::{Live, Pointer, Trip};
use kx_module_api::ports::Dir;
use std::sync::Arc;

/// The device's name.
const ID: u32 = 4;
/// From the pad to the target.
const AWAY: [f64; 2] = [-260.0, -208.5];

/// A trip of `notches` towards `dir`, `away` from here.
const fn trip(away: [f64; 2], dir: Dir, notches: u32) -> Trip {
    Trip {
        away,
        dir,
        notches,
        nudge: false,
    }
}

/// A pointer over `wire` that may send.
fn pointer(wire: FakeWire) -> Pointer<FakeWire> {
    let p = Pointer::new(Arc::default());
    p.set(Live {
        id: ID,
        resumed: false,
        wire,
    });
    p.resume(&ID, true);
    p
}

#[test]
fn a_trip_goes_turns_and_comes_back_in_one_write() {
    let wire = FakeWire::default();
    assert!(pointer(wire.clone()).turn(trip(AWAY, Dir::Down, 2)));
    let want = [
        "start",
        "go -260 -208.5",
        "notch 0 120",
        "notch 0 120",
        "go 260 208.5",
        "stop",
        "flush",
    ];
    assert_eq!(wire.noted(), want);
}

#[test]
fn an_x11_app_gets_a_nudge_the_same_way_before_the_first_notch() {
    for (dir, nudge) in [(Dir::Down, "nudge 0 0.1"), (Dir::Left, "nudge -0.1 0")] {
        let wire = FakeWire::default();
        let nudged = Trip {
            nudge: true,
            ..trip(AWAY, dir, 1)
        };
        assert!(pointer(wire.clone()).turn(nudged));
        assert_eq!(wire.noted()[1..3], ["go -260 -208.5", nudge]);
        assert!(wire.noted()[3].starts_with("notch"), "{:?}", wire.noted());
    }
}

#[test]
fn over_the_target_only_the_wheel_turns() {
    let wire = FakeWire::default();
    assert!(pointer(wire.clone()).turn(trip([0.0; 2], Dir::Left, 1)));
    assert_eq!(wire.noted(), ["start", "notch -120 0", "stop", "flush"]);
}

#[test]
fn with_no_device_a_paused_one_or_one_that_went_nothing_is_sent() {
    let wire = FakeWire::default();
    let none = Pointer::<FakeWire>::new(Arc::default());
    assert!(!none.turn(trip(AWAY, Dir::Up, 1)));
    let paused = pointer(wire.clone());
    paused.resume(&ID, false);
    assert!(!paused.turn(trip(AWAY, Dir::Up, 1)));
    let other = pointer(wire.clone());
    other.resume(&(ID + 1), false);
    other.gone(&(ID + 1));
    let here = trip([0.0; 2], Dir::Up, 1);
    assert!(other.turn(here), "another device's news");
    let sent = wire.noted().len();
    let ends: [fn(&Pointer<FakeWire>); 2] = [|p| p.gone(&ID), |p| p.clear()];
    for gone in ends {
        let p = pointer(wire.clone());
        gone(&p);
        assert!(!p.turn(trip(AWAY, Dir::Up, 1)));
    }
    assert_eq!(wire.noted().len(), sent);
}

#[test]
fn a_trip_the_compositor_did_not_take_shuts_the_link() {
    let wire = FakeWire {
        refuse: true,
        ..FakeWire::default()
    };
    let p = pointer(wire.clone());
    assert!(!p.turn(trip(AWAY, Dir::Down, 1)));
    assert_eq!(wire.noted().last().map(String::as_str), Some("close"));
    let sent = wire.noted().len();
    assert!(!p.turn(trip(AWAY, Dir::Down, 1)));
    assert_eq!(wire.noted().len(), sent, "the device is forgotten");
}
