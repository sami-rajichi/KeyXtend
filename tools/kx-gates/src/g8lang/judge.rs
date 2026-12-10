//! `g8 lang`'s readings and judgement: each reading as a JSON line, then one summary line with the Arabic cold start,
//! the first switch to each language, the growth after the first round (edge 19, judged), the look change, the
//! clipboard panel and the checks whose keyboard showed another layout.

use serde_json::{Map, Value, json};

use super::LANG;
use super::check::{self, Checked};
use super::plan::Switched;
use crate::budget::Part;
use crate::out::{pass, shown};
use crate::p13cfg::G8Lang;
use crate::proc::Memory;

/// The reading after the Arabic cold start, as G8 reads memory once warm.
pub const COLD: &str = "arabic_cold";
/// The reading before the first switch.
pub const BEFORE: &str = "before_switches";
/// The readings around the look change: before it, with Settings open on Look before the first pick, after the change,
/// and after the give-back wait.
pub const LOOK: [&str; 4] = [
    "look_before",
    "look_settings_open",
    "look_changed",
    "look_given_back",
];
/// The readings around the clipboard panel: before it, open, and after its close and the give-back wait.
pub const CLIP: [&str; 3] = ["clip_before", "clip_open", "clip_given_back"];
/// The summary line's step.
pub const SUMMARY: &str = "summary";
/// Edge 19's part: the commit growth over the switches after the first round.
pub const PART: &str = "lang_growth_commit_mb";

/// What `g8 lang` read.
#[derive(Debug, Clone, PartialEq)]
pub struct Ran {
    /// Memory once warm after the Arabic cold start.
    pub cold: Memory,
    /// Memory before the first switch.
    pub before: Memory,
    /// Each switch, in order.
    pub switches: Vec<Switched>,
    /// The readings in `LOOK`'s order, or why the look change broke off.
    pub look: Result<[Memory; 4], String>,
    /// Whether the running copy was on the owner's theme after the look change; true when Settings never opened.
    pub theme_back: bool,
    /// The readings in `CLIP`'s order, or why the panel step broke off.
    pub clip: Result<[Memory; 3], String>,
    /// What the keyboard showed after each check switch, or why the check pass broke off.
    pub checks: Result<Vec<Checked>, String>,
}

/// The first switch to one language.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct First {
    /// The switch.
    pub at: usize,
    /// Its language, as an index into `[g8_lang] langs`.
    pub lang: usize,
    /// Its reading less the one just before it.
    pub cost: Memory,
}

/// Each language's first switch, in switch order.
pub fn firsts(r: &Ran) -> Vec<First> {
    let mut last = r.before;
    let mut got = Vec::new();
    for s in &r.switches {
        if !got.iter().any(|f: &First| f.lang == s.lang) {
            let cost = s.memory.less(last);
            got.push(First {
                at: s.at,
                lang: s.lang,
                cost,
            });
        }
        last = s.memory;
    }
    got
}

/// The growth from the reading after the first round of `langs` switches to the last; none when no switch follows it.
pub fn growth(switches: &[Switched], langs: usize) -> Option<Memory> {
    let round = switches.get(langs.checked_sub(1)?)?;
    let last = switches.last().filter(|_| switches.len() > langs)?;
    Some(last.memory.less(round.memory))
}

/// Edge 19: the commit growth after the first round, at most `[g8_lang] growth_mb`.
pub fn part(l: &G8Lang, switches: &[Switched]) -> Part {
    let grown = growth(switches, l.langs.len()).map(|g| g.commit_mb);
    Part::at_most(PART, grown, l.growth_mb)
}

/// One reading's JSON line.
pub fn reading(step: &str, memory: Memory) -> Value {
    json!({ "gate": "G8", "part": LANG, "step": step, "memory": memory })
}

/// Readings `got` as an object keyed by `names`, or its error.
fn keyed<const N: usize>(names: [&str; N], got: &Result<[Memory; N], String>) -> Value {
    let pairs = |m: &[Memory; N]| {
        let each = names
            .iter()
            .zip(m)
            .map(|(s, m)| ((*s).to_string(), json!(m)));
        each.collect::<Map<_, _>>()
    };
    shown(&got.as_ref().map(pairs).map_err(Clone::clone))
}

/// The summary line of run `r` with `l`'s languages.
pub fn summary(l: &G8Lang, r: &Ran) -> Value {
    let code = |lang: usize| l.langs.get(lang).cloned();
    let first: Vec<Value> = firsts(r)
        .into_iter()
        .map(|f| json!({ "lang": code(f.lang), "at": f.at, "cost": f.cost }))
        .collect();
    let row = |s: &Switched| json!({ "at": s.at, "lang": code(s.lang), "memory": s.memory });
    let each: Vec<Value> = r.switches.iter().map(row).collect();
    let (grown, lags) = (
        growth(&r.switches, l.langs.len()),
        r.checks.as_deref().map(check::behind).ok(),
    );
    json!({
        "gate": "G8", "part": LANG, "step": SUMMARY, "langs": l.langs, COLD: r.cold, BEFORE: r.before,
        "first_switch": first, "growth_after_first_round": grown, "parts": [part(l, &r.switches)],
        "switches": each, "look": keyed(LOOK, &r.look), "theme_back": r.theme_back, "clip": keyed(CLIP, &r.clip),
        "checks": shown(&r.checks), "layout_behind": lags.as_ref().map(Vec::len), "behind_at": lags,
    })
}

/// Pass when edge 19 held, the owner's theme is back and `ok`, the copy's end and the owner's layout; partial when the
/// look change, the panel step or the check pass broke off.
pub fn verdict(l: &G8Lang, r: &Ran, ok: bool) -> Value {
    let whole = r.look.is_ok() && r.clip.is_ok() && r.checks.is_ok();
    pass(part(l, &r.switches).pass && r.theme_back && ok, whole)
}

#[cfg(test)]
mod tests;
