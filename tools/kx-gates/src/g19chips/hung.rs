//! A hung app (P10 plan's edge cases): target-window takes the front, then sleeps in its hang mode. A click in its box
//! makes the product look at it, which must end at the look's deadline with no strip; the gate never asks the hung
//! window anything. The gate's Notepad then shows the strip while the target still sleeps, and the time from the last
//! key to the strip is the lock's wait. After the hang, a new selection still shows the strip, and the field watch
//! still hears focus: a password box locks the lane. The z-order is a note, never judged.
#![cfg(windows)]

use std::time::Instant;

use kx_mod_keyboard::Nav;
use serde_json::{Value, json};

use crate::apps::Opened;
use crate::g5play::hang_target;
use crate::g19chips::act::Then;
use crate::g19chips::docs::Line;
use crate::g19chips::gate::{Gate, wait_ms};
use crate::g19chips::kept::{Kept, Target};
use crate::g19chips::notepad::{Lines, by_keys};
use crate::g19chips::ontop;
use crate::g19chips::zread::Notes;
use crate::keymap::centre;
use crate::win::{self, ms_since, sleep_ms};
use crate::{board, launch, probe, typebox};

/// The acts the step pauses after: a selection by keys during the hang and one after it, each ended with our Esc;
/// the click on the hung target and the keys during the hang take no pause.
pub const ACTS: usize = 5;
/// What follows the keys during the hang: no pause, so the lock's wait runs from their input.
const LAST: Then = Then::Watch;
/// What follows the click on the hung target: no pause, so the quiet wait covers the product's look at once.
const POKE: Then = Then::Watch;
/// The hung app's own case, which must show no strip.
const HUNG: &str = "hung";
/// Notepad's case while the target sleeps.
const BESIDE_HUNG: &str = "beside_hung";
/// Notepad's case after the hang.
const AFTER_HUNG: &str = "after_hung";
/// The z-order note once the hang ended, before target-window closes.
const Z_HUNG: &str = "z_after_hang";
/// The z-order note right after target-window closed.
const Z_CLOSED: &str = "z_after_close";
/// The z-order note when our key stayed covered past one follow period, beside the cover note.
const Z_COVERED: &str = "z_at_timeout";

/// True when the strip, first seen `lock_ms` after the act that ended at `sent`, came before the hang from `at` ended.
pub fn in_hang(at: Instant, sent: Instant, lock_ms: Option<u64>, hang_ms: u64) -> bool {
    lock_ms.is_some_and(|ms| wait_ms(at, sent).saturating_add(ms) < hang_ms)
}

/// The parts of the step's verdict that did not hold, by name: no strip on the hung app, one beside it within the
/// hang, one after it, and the field watch.
fn failed<'a>(parts: &[(&'a str, bool)]) -> Vec<&'a str> {
    parts
        .iter()
        .filter(|(_, held)| !held)
        .map(|(name, _)| *name)
        .collect()
}

/// The target brought forward and then hung, as a sleeping window cannot take the front, and clicked in its box with no
/// pause, so the product looks at the hung app as a release in another app makes it; then Notepad's selection while
/// the target sleeps. Whether the strip came within the hang.
fn during(
    gate: &Gate,
    app: &Opened,
    lines: &Lines,
    target: &Opened,
    cases: &mut Vec<Value>,
) -> Result<bool, String> {
    let (ctx, g) = (gate.ctx, gate.g());
    if !win::front(target.hwnd, &ctx.cfg.timing, &ctx.cfg.keys) {
        return Err("could not bring target-window to the front before its hang".into());
    }
    let inside = centre(&win::rect(target.hwnd)?);
    hang_target(target.hwnd, g.hang_ms)?;
    let at = Instant::now();
    sleep_ms(g.hang_lead_ms);
    gate.acts.click_then(target, inside, POKE)?;
    cases.push(gate.quiet_hung(HUNG, target.hwnd)?);
    probe::front(ctx, app)?;
    let before = Gate::before();
    gate.acts.click(app, lines.end(Line::Copy))?;
    gate.acts.keys_then(app, &g.select_home, LAST)?;
    let (mut case, _) =
        gate.case_within(BESIDE_HUNG, &before, &g.editable_chips, g.hung_wait_ms)?;
    let within = in_hang(at, gate.acts.sent(), case["ms"].as_u64(), g.hang_ms);
    case["during_hang"] = json!(within);
    cases.push(case);
    sleep_ms(g.hang_ms.saturating_sub(ms_since(at)));
    Ok(within)
}

/// A password box in a fresh target-window: the lane shows the lock, so the field watch heard its focus.
fn heard(gate: &Gate, left: &mut Vec<String>) -> Value {
    let ctx = gate.ctx;
    let args = typebox::password_args(ctx, true);
    let b = typebox::in_target(ctx, args, |t| Ok(t.lane_until(|l| l.locked).is_some()));
    left.extend(b.left);
    let locked = b.got.as_ref().is_ok_and(|l| *l);
    json!({ "locked": locked, "layout_back": b.back, "error": b.got.err(), "ok": locked && b.back })
}

/// The step's verdict over `cases`, with the strip seen within the hang and after it, and the field watch `field`.
fn verdict(cases: &[Value], (within, after): (bool, bool), field: &Value) -> Value {
    let told = |name: &str| {
        cases
            .iter()
            .any(|c| c["case"] == name && c["chips"] == true)
    };
    let lock_ms = cases
        .iter()
        .find(|c| c["case"] == BESIDE_HUNG)
        .map(|c| c["ms"].clone());
    let parts = [
        ("quiet", told(HUNG)),
        ("beside", told(BESIDE_HUNG)),
        ("during_hang", within),
        ("after", after),
        ("field_watch", field["ok"] == true),
    ];
    let failed = failed(&parts);
    json!({ "lock_ms": lock_ms, "field_watch": field, "failed": failed, "ok": failed.is_empty() })
}

/// After the target closed: our Esc once the key is on top, Notepad's case after the hang, then the field watch. At a
/// cover timeout the z-order is noted beside the cover note, then the keyboard is lifted from outside.
fn after(
    gate: &Gate,
    (app, lines): (&Opened, &Lines),
    within: bool,
    (cases, left): (&mut Vec<Value>, &mut Vec<String>),
    z: &mut Notes,
) -> Result<Value, String> {
    probe::front(gate.ctx, app)?;
    let esc = board::nav_key(Nav::Esc)?;
    let poll = gate.ctx.cfg.timing.poll_ms;
    let covered = ontop::wait(poll, &esc).inspect_err(|_| {
        z.snap(Z_COVERED);
        z.relift(poll, &esc);
    })?;
    gate.acts.key(app, &esc)?;
    let (after, _) = by_keys(gate, app, lines, Line::Copy, AFTER_HUNG)?;
    let shown = after["chips"] == true;
    cases.push(after);
    gate.acts.key(app, &esc)?;
    let field = heard(gate, left);
    let mut v = verdict(cases, (within, shown), &field);
    v["esc_covered_ms"] = json!(covered);
    Ok(v)
}

/// The hung target's look, Notepad beside it and after it, then the field watch; the target closes first. Its close
/// hands the front to Notepad at once, so our Esc first waits for the keyboard on top at its key, and the ms the key
/// stayed covered is a note; so are the z-order after the hang and after the close.
pub fn run(
    gate: &Gate,
    app: &Opened,
    lines: &Lines,
    cases: &mut Vec<Value>,
    left: &mut Vec<String>,
) -> Result<Value, String> {
    let cap = gate.ctx.target.hang_max_ms;
    if gate.g().hang_ms > cap {
        return Err(format!(
            "g19_product.hang_ms passes target-window's hang_max_ms ({cap} ms)"
        ));
    }
    let target = Kept::new(Target::new(gate.ctx, launch::start_target(gate.ctx)?));
    let t = &target.get().app;
    let mut z = Notes::new(app.hwnd, t.hwnd, gate.g());
    let got = launch::park_target(t.hwnd).and_then(|()| during(gate, app, lines, t, cases));
    z.snap(Z_HUNG);
    left.extend(target.close());
    z.snap(Z_CLOSED);
    let rest = got.and_then(|within| after(gate, (app, lines), within, (cases, left), &mut z));
    Ok(z.attach(rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_strip_counts_as_within_the_hang_only_when_first_seen_before_it_ends() {
        let at = Instant::now();
        let sent = at + Duration::from_millis(2_000);
        assert!(in_hang(at, sent, Some(400), 3_000));
        assert!(!in_hang(at, sent, Some(1_000), 3_000), "at its end");
        assert!(!in_hang(at, sent, None, 3_000), "no strip");
    }

    #[test]
    fn the_locks_wait_starts_at_the_last_keys_input() {
        use crate::g19chips::act::pause_ms;
        let settle = crate::config::load().expect("loads").g19_product.settle_ms;
        assert_eq!(pause_ms(LAST, settle), 0, "no settle before the watch");
        assert_eq!(pause_ms(Then::Settle, settle), settle);
    }

    #[test]
    fn the_step_fails_on_a_strip_after_the_hang_or_a_deaf_field_watch() {
        let all = [
            ("quiet", true),
            ("during_hang", true),
            ("field_watch", true),
        ];
        assert_eq!(failed(&all), [""; 0]);
        let late = [
            ("quiet", true),
            ("during_hang", false),
            ("field_watch", true),
        ];
        assert_eq!(
            failed(&late),
            ["during_hang"],
            "the strip came after the hang"
        );
        let deaf = [
            ("quiet", true),
            ("during_hang", true),
            ("field_watch", false),
        ];
        assert_eq!(failed(&deaf), ["field_watch"]);
    }

    #[test]
    fn the_verdict_reads_the_hung_and_beside_cases_by_name() {
        let cases = [
            json!({ "case": HUNG, "chips": true }),
            json!({ "case": BESIDE_HUNG, "chips": true, "ms": 400 }),
        ];
        let field = json!({ "ok": true });
        let v = verdict(&cases, (true, true), &field);
        assert_eq!((&v["ok"], &v["lock_ms"]), (&json!(true), &json!(400)));
        let v = verdict(&cases[..1], (true, true), &field);
        assert_eq!(v["failed"], json!(["beside"]), "no case beside the hang");
        let v = verdict(&cases[1..], (true, false), &field);
        assert_eq!(v["failed"], json!(["quiet", "after"]));
    }
}
