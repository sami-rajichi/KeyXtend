//! G8's churn judge: the medians that open the run and its tail and that end it, the growth between two readings, and
//! the check of the churn's settings.

use super::{Churn, G8, Memory};
use crate::board;
use crate::budget::Part;
use crate::stats;

/// The median working set and the median commit of `readings`, each on its own; none when empty.
fn median(readings: &[Memory]) -> Option<Memory> {
    let of = |mb: fn(&Memory) -> f64| {
        let mut all: Vec<f64> = readings.iter().map(mb).collect();
        all.sort_by(f64::total_cmp);
        stats::median(&all)
    };
    Some(Memory {
        working_mb: of(|m| m.working_mb)?,
        commit_mb: of(|m| m.commit_mb)?,
    })
}

/// The medians of `per_round`'s first `[g8] churn_median_rounds` readings, of as many that open its last
/// `churn_tail_rounds`, and of its last ones; `before` for each when there are none.
pub(super) fn medians(g: &G8, before: Memory, per_round: &[Memory]) -> [Memory; 3] {
    let n = g.churn_median_rounds.min(per_round.len());
    let tail = &per_round[per_round.len().saturating_sub(g.churn_tail_rounds)..];
    let ends = [
        &per_round[..n],
        &tail[..n.min(tail.len())],
        &per_round[per_round.len() - n..],
    ];
    ends.map(|r| median(r).unwrap_or(before))
}

/// The growth of the working set and of the commit from `before` to `after`, named `names` in that order, each against
/// `most`.
pub(crate) fn growth(
    names: [&'static str; 2],
    before: Memory,
    after: Memory,
    most: f64,
) -> [Part; 2] {
    let ([working, commit], grown) = (names, after.less(before));
    [
        Part::at_most(working, Some(grown.working_mb), most),
        Part::at_most(commit, Some(grown.commit_mb), most),
    ]
}

/// The tail's growth, from the median that opens it to the last rounds', each against `[g8] churn_growth_mb`.
pub fn parts(g: &G8, c: &Churn) -> [Part; 2] {
    let names = ["churn_working_mb", "churn_commit_mb"];
    growth(names, c.tail_median, c.last_median, g.churn_growth_mb)
}

/// Refuses churn settings that could pass with nothing churned, or whose medians would share rounds.
pub fn check(g: &G8) -> Result<(), String> {
    check_rounds(g)?;
    if g.churn_tips.is_empty() {
        return Err("g8.churn_tips must name keys".to_string());
    }
    let ids = board::ids()?;
    match g.churn_tips.iter().find(|t| !ids.contains(t)) {
        Some(t) => Err(format!(
            "g8.churn_tips: {t} is no key of the product's board"
        )),
        None => Ok(()),
    }
}

/// Refuses no rounds, a bad growth limit, or a median or tail whose two ends would share rounds.
fn check_rounds(g: &G8) -> Result<(), String> {
    let most = g.churn_growth_mb;
    if g.churn_rounds == 0 || !most.is_finite() || most <= 0.0 {
        return Err(
            "g8.churn_rounds and g8.churn_growth_mb must be above 0 and finite".to_string(),
        );
    }
    if g.churn_median_rounds == 0 || g.churn_median_rounds > g.churn_rounds / 2 {
        return Err(
            "g8.churn_median_rounds must be above 0 and at most half of g8.churn_rounds"
                .to_string(),
        );
    }
    let tail = g.churn_tail_rounds;
    if tail < g.churn_median_rounds.saturating_mul(2) || tail > g.churn_rounds {
        return Err(
            "g8.churn_tail_rounds must be at least twice g8.churn_median_rounds and at most \
             g8.churn_rounds"
                .to_string(),
        );
    }
    Ok(())
}
