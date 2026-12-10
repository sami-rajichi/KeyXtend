//! The Settings probe (P13): a `[keyboard]` restart through the kernel timed against a `[ui]` live write.
//! Run it with `-- --nocapture` to see `desk_probe restart=<ms> live=<ms>`; times are printed, never asserted.

#![allow(
    clippy::unwrap_used,
    reason = "these probe helpers run only in tests, where a failed write should fail the test"
)]

use crate::record::{Did, Grab};
use crate::rig::Rig;
use crate::samples::{Alpha, LEVEL_KEY, LEVEL_SPEC, NEW_LEVEL, sample};
use kx_module_api::ModuleState::Active;
use kx_module_api::{ModuleId, ServiceKey};
use std::fs;
use std::time::{Duration, Instant};
use toml::{Table, Value};

/// Stands for the keyboard module, which provides the face the UI draws.
const KEYBOARD: ModuleId = ModuleId::new("keyboard");
/// Stands for the `ui` module, which needs the face and saves its look through its own handle.
const UI: ModuleId = ModuleId::new("ui");
/// How many writes each path times; the median is printed.
const RUNS: usize = 7;
/// Milliseconds in a second; the stable `Duration` has no float millisecond reading.
const MS_PER_SEC: f64 = 1000.0;

/// The keyboard providing the face and the UI needing it, both running, the UI's handle in the grab.
fn desk() -> (Rig, Grab) {
    let (mut rig, ui) = (Rig::new(), Grab::default());
    let keyboard = sample(KEYBOARD).provides(&[Alpha::ID]);
    let ui_shape = sample(UI).requires(&[Alpha::ID]);
    rig.add(keyboard.settings(&LEVEL_SPEC));
    rig.add(ui_shape.settings(&LEVEL_SPEC).grab(&ui));
    rig.kernel.boot().unwrap();
    (rig, ui)
}

/// The level write `n` sets: it alternates, as an equal value changes nothing, and is never the default, which the
/// file leaves out.
fn level(n: usize) -> i64 {
    if n.is_multiple_of(2) {
        NEW_LEVEL
    } else {
        NEW_LEVEL + 1
    }
}

/// Module `id`'s level as the settings file holds it.
fn saved(rig: &Rig, id: ModuleId) -> Option<i64> {
    let text = fs::read_to_string(rig.files().settings).ok()?;
    let file: Table = toml::from_str(&text).ok()?;
    file.get(id.as_str())?.get(LEVEL_KEY)?.as_integer()
}

/// One kernel write: it saves the keyboard's level and restarts it with the UI before it returns.
fn restart(rig: &mut Rig, n: usize) -> Duration {
    let (want, seen) = (level(n), rig.moves().len());
    rig.log.clear();
    let start = Instant::now();
    let done = rig
        .kernel
        .set_setting(KEYBOARD, LEVEL_KEY, Value::Integer(want));
    let spent = start.elapsed();
    done.unwrap();
    let moves = &rig.moves()[seen..];
    let back = [KEYBOARD, UI].map(|m| moves.contains(&(m, Active)));
    assert_eq!(back, [true; 2], "both run again: {moves:?}");
    assert!(rig.log.all().contains(&Did::Saw(KEYBOARD, want)));
    assert_eq!(saved(rig, KEYBOARD), Some(want));
    spent
}

/// One live write: the UI saves its level through its own handle, as it saves its theme; nothing restarts.
fn live(rig: &Rig, ui: &Grab, n: usize) -> Duration {
    let (want, seen) = (level(n), rig.moves().len());
    let handle = ui.get();
    let start = Instant::now();
    let done = handle.set(LEVEL_KEY, Value::Integer(want));
    let spent = start.elapsed();
    done.unwrap();
    assert_eq!(rig.moves().len(), seen, "nothing restarted");
    assert_eq!(saved(rig, UI), Some(want));
    spent
}

/// The median of `times`, in milliseconds.
fn median_ms(mut times: Vec<Duration>) -> f64 {
    times.sort_unstable();
    times[times.len() / 2].as_secs_f64() * MS_PER_SEC
}

#[test]
fn desk_probe_times_a_keyboard_restart_against_a_ui_live_write() {
    let (mut rig, ui) = desk();
    let restarts = (0..RUNS).map(|n| restart(&mut rig, n)).collect();
    let lives = (0..RUNS).map(|n| live(&rig, &ui, n)).collect();
    let (restart_ms, live_ms) = (median_ms(restarts), median_ms(lives));
    eprintln!("desk_probe restart={restart_ms:.3} live={live_ms:.3}");
    assert!([KEYBOARD, UI].iter().all(|&m| rig.state(m) == Some(Active)));
}
