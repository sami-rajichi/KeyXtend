//! The Settings probe over the shipped modules (P13): `Kernel::set_values` on one `[keyboard]` key and one
//! `[clipboard]` key, timed with the real modules' restarts and no windows. Run it with `-- --nocapture` to see
//! `desk_probe_real keyboard=<ms> clipboard=<ms>` and which modules each write restarted; times are never asserted.

use crate::rig::{Rig, hear};
use crate::shipped_ids;
use keyxtend::boot::Boot;
use kx_module_api::ModuleState::Active;
use kx_module_api::{ModuleId, ModuleStateChanged};
use std::time::{Duration, Instant};
use toml::{Table, Value};

/// How many writes each module times; the median is printed.
const RUNS: usize = 7;
/// Milliseconds in a second; the stable `Duration` has no float millisecond reading.
const MS_PER_SEC: f64 = 1000.0;
/// The keyboard's key repeat, on by default.
const KEYBOARD_KEY: &str = "repeat";
/// The clipboard history's own shortcut, on by default.
const CLIPBOARD_KEY: &str = "history_key";

/// Write `n` of a switch that is on by default: off, then on again, so each write changes it.
fn flip(key: &str, n: usize) -> Table {
    Table::from_iter([(key.to_owned(), Value::Boolean(!n.is_multiple_of(2)))])
}

/// One timed write to `module`'s `key`, and the modules it started again; `module` is among them and all run after.
fn write(boot: &mut Boot, module: ModuleId, key: &str, n: usize) -> (Duration, Vec<ModuleId>) {
    let (_ear, moves) = hear::<ModuleStateChanged>(&boot.kernel.bus());
    let start = Instant::now();
    let done = boot.kernel.set_values(module, flip(key, n));
    let spent = start.elapsed();
    done.unwrap();
    let back: Vec<ModuleId> = (moves.try_iter())
        .filter(|m| m.state == Active)
        .map(|m| m.module)
        .collect();
    assert!(back.contains(&module), "{module} runs again: {back:?}");
    let running = shipped_ids()
        .iter()
        .all(|&m| boot.kernel.state(m) == Some(Active));
    assert!(running, "every shipped module runs after the write");
    (spent, back)
}

/// `RUNS` writes to `module`'s `key`: their median in milliseconds, and the modules the first one restarted.
fn timed(boot: &mut Boot, module: ModuleId, key: &str) -> (f64, Vec<ModuleId>) {
    let writes: Vec<_> = (0..RUNS).map(|n| write(boot, module, key, n)).collect();
    let mut times: Vec<Duration> = writes.iter().map(|w| w.0).collect();
    times.sort_unstable();
    let median = times[times.len() / 2].as_secs_f64() * MS_PER_SEC;
    (median, writes[0].1.clone())
}

/// The ids in `list`, joined for the probe's line.
fn names(list: &[ModuleId]) -> String {
    let ids: Vec<&str> = list.iter().copied().map(ModuleId::as_str).collect();
    ids.join(",")
}

#[test]
fn desk_probe_real_times_a_keyboard_and_a_clipboard_write_over_the_shipped_modules() {
    let mut boot = Rig::new().load();
    boot.start().unwrap();
    let (keyboard, by_keyboard) = timed(&mut boot, kx_mod_keyboard::ID, KEYBOARD_KEY);
    let (clipboard, by_clipboard) = timed(&mut boot, kx_mod_clipboard::ID, CLIPBOARD_KEY);
    eprintln!("desk_probe_real keyboard={keyboard:.3} clipboard={clipboard:.3}");
    let (by_keyboard, by_clipboard) = (names(&by_keyboard), names(&by_clipboard));
    eprintln!("desk_probe_real restarted keyboard={by_keyboard} clipboard={by_clipboard}");
}
