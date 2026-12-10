//! Tests of G8's churn tail: growth judged on the last rounds alone, the whole run's growth a reading only.

use super::*;

/// The Settings churn's climb a round in P13's live runs, in MB.
const CLIMB_MB: f64 = 1.5;

/// The shipped settings with `rounds` measured rounds, the last `tail` judged by medians of `median` readings.
fn tailed(rounds: usize, tail: usize, median: usize) -> G8 {
    let mut g = shipped();
    (g.churn_rounds, g.churn_tail_rounds, g.churn_median_rounds) = (rounds, tail, median);
    g
}

/// `rounds` readings that climb `CLIMB_MB` of working set a round from `from` for `climbing` rounds, then stay flat.
fn climb_then_flat(from: Memory, rounds: usize, climbing: usize) -> Vec<Memory> {
    let up = |r: usize| u32::try_from(r.min(climbing)).expect("few rounds");
    let at = |r| {
        mem(
            from.working_mb + CLIMB_MB * f64::from(up(r)),
            from.commit_mb,
        )
    };
    (1..=rounds).map(at).collect()
}

/// `g`'s whole churn read as `per_round` from `before`, and the names of the parts it failed.
fn judged(g: &G8, before: Memory, per_round: Vec<Memory>) -> (Churn, Vec<&'static str>) {
    let c = whole_of(g, before, per_round);
    let names = parts(g, &c)
        .iter()
        .filter(|p| !p.pass)
        .map(|p| p.name)
        .collect();
    (c, names)
}

#[test]
fn the_tail_judge_passes_a_run_that_climbs_then_flattens_and_still_shows_the_whole_runs_growth() {
    let (g, before) = (tailed(40, 20, 5), mem(98.0, 138.0));
    let each = climb_then_flat(before, g.churn_rounds, g.churn_rounds - g.churn_tail_rounds);
    let (c, failed) = judged(&g, before, each);
    assert!(failed.is_empty(), "the growth stopped");
    let grown = c.run_growth.working_mb;
    assert!(grown > g.churn_growth_mb, "{grown} MB over the run");
    let shown = serde_json::to_value(&c).expect("serialises");
    assert_eq!(shown["run_growth"]["working_mb"].as_f64(), Some(grown));
}

#[test]
fn the_tail_judge_fails_a_run_that_still_climbs_at_the_end() {
    let (g, before) = (tailed(40, 20, 5), mem(98.0, 138.0));
    let opens = g.churn_rounds - g.churn_tail_rounds;
    let mut each = vec![before; opens];
    each.extend(climb(before, g.churn_tail_rounds, CLIMB_MB));
    assert_eq!(judged(&g, before, each).1, ["churn_working_mb"]);
    let steady = climb(before, g.churn_rounds, CLIMB_MB);
    assert_eq!(judged(&g, before, steady).1, ["churn_working_mb"]);
}

#[test]
fn a_tail_as_long_as_the_rounds_judges_the_whole_run_without_a_panic() {
    let (g, before) = (tailed(40, 40, 5), mem(98.0, 138.0));
    let (c, failed) = judged(&g, before, climb_then_flat(before, g.churn_rounds, 0));
    assert!(failed.is_empty(), "flat");
    assert_eq!(c.tail_median, c.first_median, "the tail opens the run");
    let each = climb_then_flat(before, g.churn_rounds, g.churn_rounds / 2);
    assert_eq!(judged(&g, before, each).1, ["churn_working_mb"]);
}

#[test]
fn the_tail_runs_from_the_median_that_opens_its_rounds_to_the_last_rounds_median() {
    let g = tailed(40, 20, 5);
    let before = mem(0.0, 0.0);
    let c = whole_of(&g, before, climb(before, g.churn_rounds, 1.0));
    let shown = serde_json::to_value(&c).expect("serialises");
    let at = |mb: f64| json!({ "working_mb": mb, "commit_mb": 0.0 });
    // Rounds 1-5 have the median 3, rounds 21-25 open the tail with 23, and rounds 36-40 end it with 38.
    assert_eq!(shown["first_median"], at(3.0));
    assert_eq!(shown["tail_median"], at(23.0));
    assert_eq!(shown["last_median"], at(38.0));
    assert_eq!(shown["run_growth"], at(35.0), "a reading only");
    assert_eq!(shown["tail_rounds"], json!(g.churn_tail_rounds));
}
