//! The side block's gear key over the bus (P13): each click asks the ui to open the Settings window, or bring it
//! forward when it shows (edge 8). It sends nothing to the app and is never dimmed.

#![allow(
    clippy::unwrap_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

use crate::assist::{Bench, ear};
use kx_module_api::ports::{FaceReply, SettingsOpen};
use std::sync::{Arc, Mutex, PoisonError};

/// The gear key.
const KEY: &str = "settings";

/// The module on a bus that counts the asks to open Settings.
fn bench() -> (Bench, Arc<Mutex<Vec<()>>>) {
    let asks = Arc::default();
    let a = Arc::clone(&asks);
    let b = Bench::after(None, move |bus| vec![ear(bus, &a, |_: &SettingsOpen| ())]);
    (b, asks)
}

#[test]
fn each_gear_click_asks_the_ui_to_open_settings() {
    let (b, asks) = bench();
    for _ in 0..2 {
        assert_eq!(b.rig.tap(KEY), Ok(FaceReply::default()));
    }
    let asks = asks.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(asks.len(), 2, "a second click brings the window forward");
}

#[test]
fn the_gear_key_is_live_and_sends_nothing_to_the_app_and_keeps_the_latches() {
    let (b, _) = bench();
    assert_eq!(b.key(KEY)["dim"], false);
    b.rig.tap("shift").unwrap();
    b.rig.tap(KEY).unwrap();
    assert_eq!(b.key("shift")["on"], true);
    assert!(b.rig.fakes.injector.strokes().is_empty());
    assert!(b.rig.fakes.shortcuts.sent().is_empty());
}
