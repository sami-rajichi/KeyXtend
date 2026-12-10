//! Tests of G8's settings: the shipped budgets against spec §10, the product's log lines, and what a check refuses.

use super::*;

/// The product's code that writes the start line and the guard line G8 waits for.
// Workspace paths from `tools/kx-gates/src/g8cfg`; a moved crate breaks the build here, never silently.
const RUN_RS: &str = include_str!("../../../../apps/keyxtend/src/run.rs");
const FACE_RS: &str = include_str!("../../../../crates/kx-ui/src/hub/face.rs");
/// The spec, whose §10 sets the budgets G8 holds the product to.
const SPEC: &str =
    include_str!("../../../../docs/superpowers/specs/2026-09-26-accessible-keyboard-design.md");
/// How many times the start's limit weak mode's start may take, as spec §10 says.
const WEAK_TIMES: f64 = 2.0;

fn shipped() -> G8 {
    crate::config::load().expect("kx-gates.toml loads").g8
}

/// The number after each `≤ ` in spec §10's row for `metric`.
fn spec_limits(metric: &str) -> Vec<f64> {
    let head = format!("| {metric} |");
    let row = SPEC.lines().find(|l| l.starts_with(&head));
    let row = row.unwrap_or_else(|| panic!("spec §10 has no {metric} row"));
    let numbers = row.split("≤ ").skip(1);
    numbers
        .filter_map(|n| n.split_whitespace().next()?.parse().ok())
        .collect()
}

/// Spec §10's limits for `metric`, split after the first `n`: version 1's, then the goals (ADR-0070).
fn v1_then_goals(metric: &str, n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut v1 = spec_limits(metric);
    let goals = v1.split_off(n.min(v1.len()));
    (v1, goals)
}

/// True when `goals` hold limits, in turns of `ours.len()`, and each is at most ours at its place.
fn within(goals: &[f64], ours: &[f64]) -> bool {
    let fits =
        |turn: &[f64]| turn.len() == ours.len() && turn.iter().zip(ours).all(|(g, o)| g <= o);
    !goals.is_empty() && goals.chunks(ours.len()).all(fits)
}

#[test]
fn the_v1_start_memory_and_idle_limits_are_spec_10s_and_its_goals_stay_within_them() {
    let g = shipped();
    let memory = [g.memory_mb, g.commit_mb];
    let (v1, goals) = v1_then_goals("Main process memory, idle", memory.len());
    assert_eq!(v1, memory, "working set, then commit");
    assert!(within(&goals, &memory), "{goals:?}");
    let (v1, goals) = v1_then_goals("Cold start to visible keyboard", 1);
    assert_eq!(v1, [g.start_ms]);
    assert!(within(&goals, &[g.start_ms]), "{goals:?}");
    assert_eq!(spec_limits("CPU while idle"), [g.idle_core_pct]);
    let weak = WEAK_TIMES * g.start_ms;
    assert!(
        (g.weak_start_ms - weak).abs() < f64::EPSILON,
        "weak mode may take twice the start, as spec §10 says"
    );
}

#[test]
fn a_weak_start_limit_below_the_start_limit_is_refused() {
    let g = shipped();
    let even = G8 {
        weak_start_ms: g.start_ms,
        ..g.clone()
    };
    assert_eq!(even.check(), Ok(()));
    let short = G8 {
        weak_start_ms: g.start_ms - 1.0,
        ..g
    };
    let e = short
        .check()
        .expect_err("weak mode would have to start faster");
    assert!(e.contains("weak_start_ms"), "{e}");
}

#[test]
fn the_shipped_click_and_highlight_budgets_are_spec_10s() {
    let g = shipped();
    assert_eq!(
        spec_limits("Key click to character in target app"),
        [g.char_ms]
    );
    assert_eq!(
        spec_limits("Key click to key highlight"),
        [g.highlight_frames, g.highlight_worst_frames],
        "the median press, then the slowest (ADR-0025)"
    );
}

#[test]
fn the_shipped_settings_pass_their_check_and_name_no_presentmon() {
    let g = shipped();
    assert_eq!(g.check(), Ok(()));
    assert!(
        g.presentmon_exe.is_empty(),
        "each PC names its own PresentMon"
    );
}

#[test]
fn the_hook_budget_is_spec_10s() {
    let hook = crate::config::load().expect("kx-gates.toml loads").g8_hook;
    assert_eq!(spec_limits("Mouse hook callback"), [hook.p99_ms]);
}

#[test]
fn the_log_lines_g8_waits_for_are_the_ones_the_product_writes() {
    let g = shipped();
    let quoted = |s: &str| format!("\"{s}\"");
    assert!(RUN_RS.contains(&quoted(&g.log_start)), "{}", g.log_start);
    assert!(
        FACE_RS.contains(&quoted(&g.log_guarded)),
        "{}",
        g.log_guarded
    );
}

#[test]
fn the_bus_budget_is_a_share_of_click_to_character_in_microseconds() {
    let g = G8 {
        char_ms: 30.0,
        bus_share: 0.01,
        ..shipped()
    };
    assert!((g.bus_p99_us() - 300.0).abs() < 1e-9, "{}", g.bus_p99_us());
}

#[test]
fn a_g8_table_without_a_commit_budget_is_refused() {
    let file: toml::Table = include_str!("../../kx-gates-p3.toml")
        .parse()
        .expect("is TOML");
    let mut g8 = file["g8"].as_table().expect("a [g8] table").clone();
    let read = |t: toml::Table| toml::Value::Table(t).try_into::<G8>();
    assert!(read(g8.clone()).is_ok(), "the shipped table reads");
    g8.remove("commit_mb");
    let e = read(g8).expect_err("commit_mb is needed");
    assert!(e.to_string().contains("commit_mb"), "{e}");
}

#[test]
fn a_run_that_could_pass_with_nothing_measured_is_refused() {
    let bad: [fn(&mut G8); 14] = [
        |g| g.highlight_worst_frames = f64::NAN,
        |g| g.rise_ms = 0,
        |g| g.rise_wait_ms = g.rise_ms - 1,
        |g| g.churn_rounds = 0,
        |g| g.memory_mb = 0.0,
        |g| g.commit_mb = f64::NAN,
        |g| g.warm_ms = 0,
        |g| g.bus_share = f64::NAN,
        |g| g.presses = 0,
        |g| g.publishes = 0,
        |g| g.quit_tries = 0,
        |g| g.resize_slack_px = -1,
        |g| g.press_key = "c-0xFFFF".into(),
        |g| g.presentmon_secs = 0,
    ];
    for f in bad {
        let mut g = shipped();
        f(&mut g);
        assert!(g.check().is_err());
    }
}

#[test]
fn the_slowest_light_may_take_no_fewer_frames_than_the_median() {
    let g = shipped();
    let even = G8 {
        highlight_worst_frames: g.highlight_frames,
        ..g.clone()
    };
    assert_eq!(even.check(), Ok(()));
    let short = G8 {
        highlight_worst_frames: g.highlight_frames / 2.0,
        ..g
    };
    let e = short
        .check()
        .expect_err("a slowest budget under the median's");
    assert!(e.contains("highlight_worst_frames"), "{e}");
}
