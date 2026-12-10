//! Qt's variables after the clear: the adapter, drawing, garbage collection and frame timing values the app pins reach
//! Qt in place of outside ones of the same name, and no other Qt variable from outside came back.

use crate::Outcome;
use kx_ui::UiSettings;
use kx_ui::harden::{DRAW_VARS, GC_VARS, LATENCY_VAR, POOL_VAR, is_qt, swap_interval, timing_vars};
use std::env;

/// The adapter the child pins, as the app pins the lowest-power one.
const ADAPTER: u32 = 1;
/// A render loop another program chose, which the app's own value must replace (ADR-0021).
const OUTSIDE: (&str, &str) = ("QSG_RENDER_LOOP", "threaded");
/// A frame latency another program chose, unlike the default, which the `[ui]` setting must replace.
const LATE: (&str, &str) = (LATENCY_VAR, "3");
/// A buffer pool another program chose, which the `[ui]` setting must replace (ADR-0028).
const POOL: (&str, &str) = (POOL_VAR, "65536");
/// Step-by-step garbage collection another program chose, which the app's whole runs must replace (ADR-0071).
const STEPS: (&str, &str) = (GC_VARS[0].0, "5");
/// Another scene graph variable from outside; nothing of ours sets it, so it must stay cleared.
const STRAY: (&str, &str) = ("QSG_VISUALIZE", "overdraw");
/// The values another program chose, which the child starts with.
pub const FROM_OUTSIDE: [(&str, &str); 5] = [OUTSIDE, LATE, POOL, STEPS, STRAY];

/// Pins the adapter, the drawing, the garbage collection and the frame timing in the app's order, checking each.
pub fn pin_all() -> Outcome {
    adapter()?;
    drawing()?;
    gc()?;
    timing()
}

/// After the clear, Qt reads the adapter the app pins, and only that.
fn adapter() -> Outcome {
    if !kx_ui::pin_adapter(ADAPTER) {
        return Err("the adapter was not pinned".into());
    }
    let read = env::var(kx_ui::ADAPTER_VAR).ok();
    if !kx_ui::qt_sees(kx_ui::ADAPTER_VAR) || read != Some(ADAPTER.to_string()) {
        return Err(format!("Qt's adapter is {read:?}, not {ADAPTER}"));
    }
    Ok(())
}

/// Qt's ASCII variables are exactly the adapter and `names`, so no other one from outside came back.
fn exactly(names: &[&str]) -> Outcome {
    let mut want: Vec<String> = names
        .iter()
        .chain([&kx_ui::ADAPTER_VAR])
        .map(|n| n.to_uppercase())
        .collect();
    // Qt's text read matches only its own ASCII names; a planted non-ASCII alias stays in the wide copy, unread.
    let mut set: Vec<String> = env::vars_os()
        .filter_map(|(name, _)| name.into_string().ok())
        .filter(|name| name.is_ascii() && is_qt(name.as_bytes()))
        .map(|name| name.to_uppercase())
        .collect();
    want.sort();
    set.sort();
    if set != want {
        return Err(format!("Qt reads {set:?}, not {want:?}"));
    }
    Ok(())
}

/// Sets `vars` with `pin`; then Qt reads exactly the adapter and `names`, and each of `vars` with its value, in place
/// of the `outside` one.
fn pinned(
    pin: fn() -> bool,
    vars: &[(&'static str, &str)],
    outside: (&str, &str),
    names: &[&str],
) -> Outcome {
    if !pin() {
        return Err(format!("{vars:?} were not set"));
    }
    exactly(names)?;
    let wrong = unread(vars);
    let replaced = vars
        .iter()
        .any(|(name, value)| *name == outside.0 && *value != outside.1);
    if !wrong.is_empty() || !replaced {
        return Err(format!(
            "{wrong:?} hold other values, or {} was not replaced",
            outside.0
        ));
    }
    Ok(())
}

/// After the clear and the pins, Qt reads exactly the adapter and the drawing variables, with the app's values, so the
/// outside render loop is replaced.
fn drawing() -> Outcome {
    let names = DRAW_VARS.map(|(name, _)| name);
    pinned(kx_ui::pin_drawing, &DRAW_VARS, OUTSIDE, &names)?;
    if !kx_ui::drawing_pinned() {
        return Err("Qt's byte read of the drawing variables differs".into());
    }
    Ok(())
}

/// After the drawing pins, Qt reads the app's garbage collection variables in place of an outside one, and only those
/// beside the drawing ones.
fn gc() -> Outcome {
    pinned(kx_ui::pin_gc, &GC_VARS, STEPS, &ours())
}

/// The names of the drawing and garbage collection variables the app sets.
fn ours() -> Vec<&'static str> {
    DRAW_VARS
        .iter()
        .chain(&GC_VARS)
        .map(|(name, _)| *name)
        .collect()
}

/// The names in `vars` that Qt does not read with their value.
fn unread<V: AsRef<str>>(vars: &[(&'static str, V)]) -> Vec<&'static str> {
    vars.iter()
        .filter(|(name, value)| {
            env::var(name).ok().as_deref() != Some(value.as_ref()) || !kx_ui::qt_sees(name)
        })
        .map(|(name, _)| *name)
        .collect()
}

/// After the drawing pins, Qt reads the frame timing and buffer pool of the `[ui]` defaults in place of outside ones,
/// every window asks for the defaults' swap interval, and no other Qt variable from outside, as `STRAY`, came back.
fn timing() -> Outcome {
    let s = UiSettings::from_defaults().map_err(|e| e.to_string())?;
    if !kx_ui::pin_timing(&s) {
        return Err("the frame timing was not set".into());
    }
    let vars = timing_vars(&s);
    let wrong = unread(&vars);
    let interval = kx_ui::swap_interval_set();
    let kept: Vec<&str> = [LATE, POOL]
        .into_iter()
        .filter(|(out, planted)| !vars.iter().any(|(name, v)| name == out && v != planted))
        .map(|(out, _)| out)
        .collect();
    if !wrong.is_empty() || !kept.is_empty() || interval != swap_interval(&s) {
        return Err(format!(
            "{wrong:?} hold other values, {kept:?} were not replaced, or the swap interval is {interval}"
        ));
    }
    let names = ours().into_iter().chain(vars.iter().map(|(name, _)| *name));
    exactly(&names.collect::<Vec<_>>())
}
