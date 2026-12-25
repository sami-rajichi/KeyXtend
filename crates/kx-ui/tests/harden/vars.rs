//! Qt's variables after the clear: the adapter, drawing, garbage collection, QML cache and frame timing values the app
//! pins reach Qt in place of outside ones of the same name, software drawing only by its setting, and no other Qt
//! variable from outside came back.

use crate::Outcome;
use kx_ui::UiSettings;
use kx_ui::harden::{
    CACHE_VARS, DRAW_VARS, GC_VARS, LATENCY_VAR, POOL_VAR, SOFTWARE_VARS, is_qt, swap_interval,
    timing_vars,
};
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
/// A cache of compiled QML on the disk another program chose, which the app's own value must replace (ADR-0108).
const CACHE: (&str, &str) = (CACHE_VARS[0].0, "aot,qmlc");
/// The variable that forces that cache on over the one above; nothing of ours sets it, so it must stay cleared.
const FORCED: (&str, &str) = ("QML_FORCE_DISK_CACHE", "1");
/// Software drawing another program chose, which only the `[ui]` setting may (P14).
const BACKEND: (&str, &str) = SOFTWARE_VARS[0];
/// Another scene graph variable from outside; nothing of ours sets it, so it must stay cleared.
const STRAY: (&str, &str) = ("QSG_VISUALIZE", "overdraw");
/// The values another program chose, which the child starts with.
pub const FROM_OUTSIDE: [(&str, &str); 8] =
    [OUTSIDE, LATE, POOL, STEPS, CACHE, FORCED, BACKEND, STRAY];

/// Pins the adapter, the drawing, the garbage collection, the QML cache, the frame timing and software drawing,
/// checking each.
pub fn pin_all() -> Outcome {
    adapter()?;
    drawing()?;
    gc()?;
    cache()?;
    timing()?;
    software()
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
    pinned(
        kx_ui::pin_drawing,
        &DRAW_VARS,
        OUTSIDE,
        &names(&[&DRAW_VARS]),
    )?;
    if !kx_ui::drawing_pinned() {
        return Err("Qt's byte read of the drawing variables differs".into());
    }
    Ok(())
}

/// After the drawing pins, Qt reads the app's garbage collection variables in place of an outside one, and only those
/// beside the drawing ones.
fn gc() -> Outcome {
    let ours = names(&[&DRAW_VARS, &GC_VARS]);
    pinned(kx_ui::pin_gc, &GC_VARS, STEPS, &ours)
}

/// After those pins, Qt uses no compiled QML on the disk, whatever cache an outside variable asked for or forced on.
fn cache() -> Outcome {
    pinned(kx_ui::pin_cache, &CACHE_VARS, CACHE, &names(&FIXED))
}

/// The variables the app sets to fixed values.
const FIXED: [&[(&str, &str)]; 3] = [&DRAW_VARS, &GC_VARS, &CACHE_VARS];

/// The names of the variables in `lists`.
fn names(lists: &[&[(&'static str, &str)]]) -> Vec<&'static str> {
    lists
        .iter()
        .copied()
        .flatten()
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
    let ours = names(&FIXED);
    let all = ours.into_iter().chain(vars.iter().map(|(name, _)| *name));
    exactly(&all.collect::<Vec<_>>())
}

/// With `[ui] software_drawing` off, as it ships, the outside choice stays cleared; on, Qt reads it beside every other
/// pin, the QML cache's among them, and nothing more.
fn software() -> Outcome {
    let mut s = UiSettings::from_defaults().map_err(|e| e.to_string())?;
    if !kx_ui::pin_software(&s) || kx_ui::qt_sees(BACKEND.0) || kx_ui::drawn_by_software() {
        return Err("Qt draws in software with the setting off".into());
    }
    s.software_drawing = true;
    if !kx_ui::pin_software(&s) || !kx_ui::drawn_by_software() {
        return Err("Qt does not read the software choice".into());
    }
    let wrong = [unread(&SOFTWARE_VARS), unread(&CACHE_VARS)].concat();
    if !wrong.is_empty() {
        return Err(format!("{wrong:?} hold other values in software"));
    }
    let timed = timing_vars(&s).map(|(name, _)| name).to_vec();
    exactly(&[names(&FIXED), names(&[&SOFTWARE_VARS]), timed].concat())
}
