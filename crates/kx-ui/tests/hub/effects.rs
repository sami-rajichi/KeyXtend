//! The effects' switches through the hub: `[ui] hold_ring` keeps the ring and its burst out of the overlay's JSON,
//! `mode_badge` turns its badge flag off while the ring still comes, and `tips` travels beside the tip time. A flip in
//! Settings or a restart applies at once, and a ring or badge flip wakes the overlay.

use crate::assist::{RCLICK, woke};
use crate::settings::{SetRig, quiet};
use crate::{FakeFace, Rig};
use kx_module_api::ports::{AssistNote, Point, PointerMoved};
use kx_module_api::{Bus, Subscription};
use kx_test_support::host::{FakeCore, FakeHost};
use kx_ui::settings_acts as acts;
use kx_ui::{Hub, MANIFEST, UiSettings, Wake};
use serde_json::{Value, json};
use std::sync::Arc;

/// Where a hold began.
const AT: Point = Point { x: 4321, y: 8765 };

/// A hold at `AT`, its ring after 150 ms and its fire at 1.5 s.
fn hold() -> AssistNote {
    AssistNote::HoldStart {
        at: AT,
        ring_after_ms: 150,
        hold_ms: 1_500,
    }
}

/// The overlay's state as QML reads it, which lets the next change wake again.
fn state(hub: &Hub) -> Value {
    serde_json::from_str(&hub.assist_json()).unwrap()
}

/// The ring's and the burst's x, null for none.
fn ring_and_burst(s: &Value) -> (Value, Value) {
    (s["ring"]["x"].clone(), s["burst"]["x"].clone())
}

/// A rig on the `[ui]` defaults that `change` changed, hearing a fresh bus with Right-click on and every wake read.
fn rig_with(change: impl FnOnce(&mut UiSettings)) -> (Rig, Bus, Vec<Subscription>, FakeHost) {
    let rig = Rig::new();
    let mut host = FakeHost::new(&MANIFEST);
    let mut settings = UiSettings::from_defaults().unwrap();
    change(&mut settings);
    rig.hub
        .attach(settings, Arc::new(FakeFace::default()), host.handle());
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let subs = rig.hub.listen(&bus).unwrap();
    bus.publish(&RCLICK).unwrap();
    let _ = state(&rig.hub);
    rig.wakes();
    (rig, bus, subs, host)
}

/// The Settings window over the hub, hearing a fresh bus with Right-click on and a hold under way, every wake read.
fn live() -> (SetRig, Bus, Vec<Subscription>) {
    let rig = SetRig::new();
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let subs = rig.rig.hub.listen(&bus).unwrap();
    bus.publish(&RCLICK).unwrap();
    bus.publish(&hold()).unwrap();
    let _ = state(&rig.rig.hub);
    rig.rig.wakes();
    (rig, bus, subs)
}

/// Flips `[ui]` switch `key` on its Settings page and lets the quiet pass, so it applies.
fn flip(rig: &SetRig, key: &str) {
    rig.find(key);
    assert!(rig.act(acts::FLIP, "ui", key, 0), "{key}");
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
}

#[test]
fn with_the_ring_off_a_whole_hold_and_its_fire_carry_no_ring_or_burst() {
    let (rig, bus, _subs, _host) = rig_with(|s| s.hold_ring = false);
    bus.publish(&PointerMoved { at: AT }).unwrap();
    let fired = AssistNote::Fired { at: AT };
    for note in [hold(), fired, hold(), AssistNote::HoldEnd] {
        bus.publish(&note).unwrap();
        let s = state(&rig.hub);
        assert_eq!(ring_and_burst(&s), (Value::Null, Value::Null), "{note:?}");
        assert_eq!((&s["mode"], &s["badge"]), (&json!("rclick"), &json!(true)));
    }
}

#[test]
fn with_the_badge_off_its_flag_is_off_and_the_ring_and_burst_still_come() {
    let (rig, bus, _subs, _host) = rig_with(|s| s.mode_badge = false);
    bus.publish(&hold()).unwrap();
    let s = state(&rig.hub);
    assert_eq!(s["badge"], json!(false));
    assert_eq!(ring_and_burst(&s), (json!(AT.x), Value::Null), "the ring");
    bus.publish(&AssistNote::Fired { at: AT }).unwrap();
    let s = state(&rig.hub);
    assert_eq!(s["badge"], json!(false));
    assert_eq!(ring_and_burst(&s), (Value::Null, json!(AT.x)), "the burst");
}

#[test]
fn the_tip_times_json_carries_the_tips_switch() {
    let ms = UiSettings::from_defaults().unwrap().tip_ms;
    for tips in [true, false] {
        let (rig, ..) = rig_with(|s| s.tips = tips);
        let v: Value = serde_json::from_str(&rig.hub.settings_json()).unwrap();
        assert_eq!((&v["tips"], &v["tipMs"]), (&json!(tips), &json!(ms)));
    }
}

#[test]
fn turning_the_ring_off_hides_one_mid_hold_and_on_brings_it_from_the_next_hold() {
    let (rig, bus, _subs) = live();
    flip(&rig, "hold_ring");
    assert_eq!(woke(&rig.rig, Wake::Assist), 1, "the overlay wakes");
    let s = state(&rig.rig.hub);
    assert_eq!(ring_and_burst(&s), (Value::Null, Value::Null), "it hides");
    flip(&rig, "hold_ring");
    let s = state(&rig.rig.hub);
    assert_eq!(s["ring"], Value::Null, "the hold under way stays bare");
    bus.publish(&hold()).unwrap();
    let s = state(&rig.rig.hub);
    assert_eq!(
        ring_and_burst(&s),
        (json!(AT.x), Value::Null),
        "the next one rings"
    );
}

#[test]
fn a_fire_while_the_ring_was_off_never_bursts_once_it_is_back_on() {
    let (rig, bus, _subs) = live();
    flip(&rig, "hold_ring");
    bus.publish(&AssistNote::Fired { at: AT }).unwrap();
    flip(&rig, "hold_ring");
    let s = state(&rig.rig.hub);
    assert_eq!(ring_and_burst(&s), (Value::Null, Value::Null));
}

#[test]
fn turning_the_badge_off_and_on_wakes_the_overlay_and_leaves_the_ring_alone() {
    let (rig, _bus, _subs) = live();
    let held = state(&rig.rig.hub)["ring"].clone();
    for on in [false, true] {
        flip(&rig, "mode_badge");
        assert_eq!(woke(&rig.rig, Wake::Assist), 1, "badge {on}");
        let s = state(&rig.rig.hub);
        assert_eq!((&s["badge"], &s["ring"]), (&json!(on), &held), "badge {on}");
    }
}

#[test]
fn turning_tips_off_reaches_qml_with_the_settings_wake_alone() {
    let (rig, _bus, _subs) = live();
    flip(&rig, "tips");
    let wakes = rig.rig.wakes();
    assert!(wakes.contains(&Wake::Settings), "{wakes:?}");
    assert!(!wakes.contains(&Wake::Assist), "{wakes:?}");
    let v: Value = serde_json::from_str(&rig.rig.hub.settings_json()).unwrap();
    assert_eq!(v["tips"], json!(false));
}

#[test]
fn a_change_that_leaves_the_ring_and_badge_alone_wakes_no_overlay() {
    let (rig, _bus, _subs) = live();
    flip(&rig, "sound_key");
    assert_eq!(woke(&rig.rig, Wake::Assist), 0);
}

#[test]
fn a_restart_with_the_ring_off_hides_one_mid_hold_too() {
    let (rig, bus, _subs, mut host) = rig_with(|_| {});
    bus.publish(&hold()).unwrap();
    let _ = state(&rig.hub);
    rig.wakes();
    let mut settings = UiSettings::from_defaults().unwrap();
    settings.hold_ring = false;
    rig.hub
        .attach(settings, Arc::new(FakeFace::default()), host.handle());
    assert_eq!(woke(&rig, Wake::Assist), 1);
    let s = state(&rig.hub);
    assert_eq!(ring_and_burst(&s), (Value::Null, Value::Null));
}
