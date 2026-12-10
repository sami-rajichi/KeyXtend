//! Whole churns from made-up readings, for the tests of G8's churn and of the parts that judge it.

use super::{Churn, G8, Memory};
use crate::g8tips::{Hover, Keys};

/// A churn of `g`'s rounds read as `before` and `per_round`, in which every pop-up showed.
pub fn whole_of(g: &G8, before: Memory, per_round: Vec<Memory>) -> Churn {
    let hovers = g.churn_rounds * g.churn_tips.len();
    let mut keys = Keys::default();
    let hit = Hover {
        hit: true,
        shown_ms: None,
    };
    for i in (0..g.churn_rounds).flat_map(|_| 0..g.churn_tips.len()) {
        keys.add(i, hit);
    }
    Churn {
        hovers,
        tips: hovers,
        tip_keys: keys.report(&g.churn_tips),
        lists: Some(g.churn_rounds),
        bubbles: g.churn_rounds,
        returns: g.churn_rounds,
        scrolls: g.churn_rounds,
        outlines: g.churn_rounds,
        ..Churn::measured(g, before, per_round)
    }
}

/// A whole churn of `g`'s rounds whose last `churn_median_rounds` read `after` and the rest `before`, so the medians that
/// open the run and its tail are `before` and the last one `after`.
pub fn whole_over(g: &G8, before: Memory, after: Memory) -> Churn {
    let from = g.churn_rounds.saturating_sub(g.churn_median_rounds);
    let each = (0..g.churn_rounds).map(|r| if r < from { before } else { after });
    whole_of(g, before, each.collect())
}
