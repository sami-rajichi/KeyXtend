//! G8's churn (spec §10, no growth): rounds of key tips, the language list, the bubble, a full theme cycle in Settings
//! and a scroll (`g8pops`), with private memory read before them and after each one and each of its steps; growth is
//! judged on the last rounds alone (`judge`). It runs after `PresentMon`'s capture, so no frame counts.
#![cfg(windows)]

mod judge;

use serde::Serialize;

use crate::apps::{Ctx, Opened};
use crate::g8cfg::G8;
use crate::g8lang::Holds;
use crate::g8pops::{self, Seen, Turn};
use crate::g8scroll::Scroller;
use crate::g8steps::{self, Step, StepGrowth, read_after, slopes};
use crate::g8tips::KeyTips;
use crate::keymap::Reader;
use crate::mouse;
use crate::proc::{Memory, Process};
use crate::setlook::Route;
use crate::win::sleep_ms;
pub(crate) use judge::growth;
use judge::medians;
pub use judge::{check, parts};

/// Decimals of each MB reading in a round's error and in `g8 predict`'s reading: a tenth of an MB, finer than any
/// growth budget.
pub(crate) const MB_DECIMALS: usize = 1;

/// What the churn did, and private memory around its measured rounds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Churn {
    /// Measured rounds.
    pub rounds: usize,
    /// The last measured rounds the growth is judged on, from `[g8] churn_tail_rounds`.
    pub tail_rounds: usize,
    /// Memory before the first measured round.
    pub before: Memory,
    /// Unmeasured rounds run first, from `[g8] churn_warm_rounds`.
    pub warm_rounds: usize,
    /// Memory after each measured round, in order, so a steady climb shows apart from one jump.
    pub per_round: Vec<Memory>,
    /// The median of the first `[g8] churn_median_rounds` readings; `before` when there are none.
    pub first_median: Memory,
    /// The median of as many readings that open the tail, where the judged growth starts.
    pub tail_median: Memory,
    /// The median of the last ones, where the judged growth ends.
    pub last_median: Memory,
    /// `last_median` less `first_median`: the whole run's growth, a reading, never a fail.
    pub run_growth: Memory,
    /// The least-squares slope of `per_round`, in MB per round; evidence only, as the growth decides.
    pub round_slope: Option<Memory>,
    /// What each step of the measured rounds changed, and its slope; the steps' slopes add up to about `round_slope`.
    pub step_growth: Vec<StepGrowth>,
    /// Key hovers in the measured rounds.
    pub hovers: usize,
    /// Hovers that showed a tip.
    pub tips: usize,
    /// Each tip key's hits, tips that hid again and show times in the measured rounds, in `[g8] churn_tips` order.
    pub tip_keys: Vec<KeyTips>,
    /// The same in the first warm-up round, the only round that follows no theme cycle.
    pub first_tip_keys: Vec<KeyTips>,
    /// The same in the later warm-up rounds, each right after a theme cycle.
    pub warm_tip_keys: Vec<KeyTips>,
    /// Rounds that showed the language list; none when the list step was skipped.
    pub lists: Option<usize>,
    /// Rounds whose minimise hid the keyboard and showed the bubble.
    pub bubbles: usize,
    /// Rounds whose bubble brought the keyboard back.
    pub returns: usize,
    /// Why the list step was skipped: not the List design, or one layout installed.
    pub note: Option<&'static str>,
    /// Whether each round was to scroll, as `[g8_scroll] churn` says.
    pub scrolling: bool,
    /// Rounds whose pad scrolled, as its arrow read a speed.
    pub scrolls: usize,
    /// Rounds whose outline showed every edge while it scrolled.
    pub outlines: usize,
}

impl Churn {
    /// `g`'s churn read as `before` and `per_round`, with no pop-up counted yet.
    fn measured(g: &G8, before: Memory, per_round: Vec<Memory>) -> Self {
        let [first_median, tail_median, last_median] = medians(g, before, &per_round);
        Self {
            rounds: g.churn_rounds,
            tail_rounds: g.churn_tail_rounds,
            before,
            warm_rounds: g.churn_warm_rounds,
            first_median,
            tail_median,
            last_median,
            run_growth: last_median.less(first_median),
            round_slope: slopes(&per_round),
            step_growth: Vec::new(),
            per_round,
            hovers: 0,
            tips: 0,
            tip_keys: Vec::new(),
            first_tip_keys: Vec::new(),
            warm_tip_keys: Vec::new(),
            lists: None,
            bubbles: 0,
            returns: 0,
            note: None,
            scrolling: true,
            scrolls: 0,
            outlines: 0,
        }
    }

    /// True when every hover showed a tip and every round showed the bubble, the keyboard again, the list in the List
    /// design, and a scroll with its outline; a control churn that left the scroll out is never whole.
    pub fn whole(&self) -> bool {
        let every = |n: usize| n == self.rounds;
        let pops = self.tips == self.hovers && every(self.bubbles) && every(self.returns);
        let scrolled = self.scrolling && every(self.scrolls) && every(self.outlines);
        pops && scrolled && self.lists.is_none_or(every)
    }
}

/// Round error `e` with the readings taken so far, `before` and then `each`, in MB, so a broken churn still shows them.
fn so_far(e: &str, before: Memory, each: &[Memory]) -> String {
    let mb = |m: &Memory| {
        let (w, c) = (m.working_mb, m.commit_mb);
        format!("{w:.MB_DECIMALS$}/{c:.MB_DECIMALS$}")
    };
    let taken = std::iter::once(&before)
        .chain(each)
        .map(mb)
        .collect::<Vec<_>>()
        .join(", ");
    format!("{e}; working/commit MB before the rounds, then after each: {taken}")
}

/// Memory from `read` before `n` rounds of `round` and after each one, in order; the first error ends it, and a
/// round's error lists the readings taken so far.
fn readings(
    n: usize,
    mut round: impl FnMut() -> Result<(), String>,
    mut read: impl FnMut() -> Result<Memory, String>,
) -> Result<(Memory, Vec<Memory>), String> {
    let before = read()?;
    let mut each = Vec::with_capacity(n);
    for _ in 0..n {
        round().map_err(|e| so_far(&e, before, &each))?;
        each.push(read()?);
    }
    Ok((before, each))
}

/// One measured round with `t` and `scroller`, reading `p`'s memory after each step into a new list of `steps`.
fn stepped(
    t: &Turn,
    scroller: Option<&Scroller>,
    seen: &mut Seen,
    p: &Process,
    steps: &mut Vec<Vec<(Step, Memory)>>,
) -> Result<(), String> {
    let mut now = Vec::new();
    let done = g8pops::round(t, scroller, seen, &mut |s| {
        read_after(s, p.memory()).map(|read| now.push(read))
    });
    steps.push(now);
    done
}

/// Runs `[g8] churn_warm_rounds` unmeasured rounds, which keep each pop-up's one-time first show out of the growth,
/// then `churn_rounds` measured ones, each scrolling once with `scroller` when there is one and `[g8_scroll] churn` is
/// on, reading `p`'s memory before them and after each one and each step. After each theme cycle `hold` brings the
/// run's own window back: the kept scroller's, else a fresh one.
pub fn run(
    ctx: &Ctx,
    p: &Process,
    scroller: Option<&Scroller>,
    hold: &dyn Holds<Opened>,
) -> Result<Churn, String> {
    let (g, scrolling) = (&ctx.cfg.g8, ctx.cfg.g8_scroll.churn);
    // Under `g8 arabic` each hold adds an entry to the result's `layout_behind` list, so each round's Settings close
    // adds one; under plain `g8` the hold is `Free` and Settings' own focus give-back decides what is in front.
    let back = || scroller.map_or_else(|| hold.fresh(), |s| hold.kept(s.window()));
    let scroller = scroller.filter(|_| scrolling);
    let (plan, reader) = (g8pops::plan(ctx)?, Reader::new()?);
    let route = Route::new(ctx, &reader)?;
    let t = Turn {
        g,
        reader: &reader,
        plan: &plan,
        route: &route,
        back: &back,
    };
    mouse::move_to(plan.away)?;
    sleep_ms(g.churn_settle_ms);
    let (mut first, mut warm) = (Seen::default(), Seen::default());
    for r in 0..g.churn_warm_rounds {
        let into = if r == 0 { &mut first } else { &mut warm };
        g8pops::round(&t, scroller, into, &mut |_| Ok(()))?;
    }
    let (mut seen, mut steps) = (Seen::default(), Vec::new());
    let round = || stepped(&t, scroller, &mut seen, p, &mut steps);
    let (before, per_round) = readings(g.churn_rounds, round, || p.memory())?;
    Ok(Churn {
        step_growth: g8steps::growth(before, &per_round, &steps),
        hovers: g.churn_rounds * plan.tips.len(),
        tips: seen.tips,
        tip_keys: seen.keys.report(&g.churn_tips),
        first_tip_keys: first.keys.report(&g.churn_tips),
        warm_tip_keys: warm.keys.report(&g.churn_tips),
        lists: plan.lang.as_ref().map(|_| seen.lists),
        bubbles: seen.bubbles,
        returns: seen.returns,
        note: plan.skip,
        scrolling,
        scrolls: seen.scrolls,
        outlines: seen.outlines,
        ..Churn::measured(g, before, per_round)
    })
}

#[cfg(test)]
mod fake;
#[cfg(test)]
pub use fake::{whole_of, whole_over};
#[cfg(test)]
mod tests;
