//! The trial's rows and the table it prints: each clip's numbers or why none, its peaks the larger of its plain and
//! long jobs, then the numbers its memory rule gives. A row holds numbers and a fault's words only, never a transcript.
#![cfg(windows)]

use serde_json::{Value, json};

use super::peaks::Peaks;
use crate::g22bench::table::{
    Miss, NONE, Timed, Verdict, head, line, rate, ratio, secs, size, words,
};
use crate::g22cfg::TrialRule;

/// The table's head.
const HEAD: [&str; 10] = [
    "Language",
    "Clip",
    "Load",
    "Wait",
    "RTF",
    "Words wrong",
    "Peak set",
    "Peak commit",
    "Card",
    "Result",
];
/// The cells a row without numbers leaves empty, between its clip and its result.
const MEASURED: usize = 7;
/// What a measured row's result says.
const DONE: &str = "measured";
/// What the result of a clip in a language the model does not know says: a skip, never a fail.
const SKIPPED: &str = "skipped";
/// What the rule says when no clip was measured.
const NOTHING: &str = "no clip was measured, so the rule gives no memory.";

/// What one fresh job used: its peaks, and on a card its worker's dedicated card memory.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Used {
    pub(super) peaks: Peaks,
    /// The worker's dedicated card memory while it held the model, in MB; none on the processor.
    pub(super) card_mb: Option<u32>,
}

impl Used {
    /// The job's numbers as the result line carries them.
    fn json(self) -> Value {
        let p = self.peaks;
        json!({ "set_mb": p.set_mb, "commit_mb": p.commit_mb, "card_dedicated_mb": self.card_mb })
    }
}

/// What one clip measured: the plain takes' times and words wrong, and what their job and the long take's used.
#[derive(Clone, Debug)]
pub(super) struct Measured {
    pub(super) timed: Timed,
    pub(super) plain: Used,
    pub(super) long: Used,
}

impl Measured {
    /// The larger peak working set of both jobs, in MB.
    fn set_mb(&self) -> u32 {
        self.plain.peaks.set_mb.max(self.long.peaks.set_mb)
    }

    /// The larger peak commit of both jobs, in MB.
    fn commit_mb(&self) -> u32 {
        self.plain.peaks.commit_mb.max(self.long.peaks.commit_mb)
    }

    /// The larger dedicated card memory of both jobs' workers, in MB; none on the processor.
    fn card_mb(&self) -> Option<u32> {
        self.plain.card_mb.max(self.long.card_mb)
    }
}

/// One clip's row: its language and length, and what was measured or why not.
#[derive(Clone, Debug)]
pub(super) struct TrialRow {
    pub(super) lang: String,
    pub(super) clip_ms: u32,
    pub(super) got: Result<Measured, Miss>,
}

impl TrialRow {
    /// True when the model does not know the clip's language, so the trial skipped it.
    fn skipped(&self) -> bool {
        matches!(self.got, Err(Miss::Unknown))
    }

    /// True when the row lets the run pass: measured, or skipped.
    pub(super) fn passes(&self) -> bool {
        self.got.is_ok() || self.skipped()
    }

    /// The row as the result line carries it.
    pub(super) fn json(&self) -> Value {
        let m = self.got.as_ref().ok();
        let t = m.map(|m| &m.timed);
        let wrong = t.and_then(|t| t.wrong);
        json!({
            "lang": self.lang, "clip_ms": self.clip_ms, "load_ms": t.map(|t| t.load_ms),
            "first_use_ms": t.map(|t| t.first_use_ms), "first_ms": t.and_then(|t| t.first_ms),
            "total_ms": t.map(|t| t.total_ms), "rtf": t.and_then(|t| rate(t.total_ms, self.clip_ms)),
            "words_wrong": wrong.map(|w| w.words), "words": wrong.map(|w| w.total),
            "set_mb": m.map(Measured::set_mb), "commit_mb": m.map(Measured::commit_mb),
            "card_dedicated_mb": m.and_then(Measured::card_mb), "plain": m.map(|m| m.plain.json()),
            "long": m.map(|m| m.long.json()), "skipped": self.skipped(),
            "error": self.got.as_ref().err().filter(|_| !self.skipped()).map(Miss::text),
        })
    }

    /// The row's cells, in the head's order.
    fn cells(&self) -> Vec<String> {
        let mut cells = vec![self.lang.clone(), secs(self.clip_ms)];
        match &self.got {
            Ok(m) => {
                let t = &m.timed;
                cells.extend([
                    secs(t.load_ms),
                    secs(t.total_ms),
                    ratio(rate(t.total_ms, self.clip_ms)),
                    words(t.wrong),
                    size(m.set_mb()),
                    size(m.commit_mb()),
                    m.card_mb().map_or_else(|| NONE.to_owned(), size),
                    DONE.to_owned(),
                ]);
            }
            Err(miss) => {
                cells.extend(std::iter::repeat_n(NONE.to_owned(), MEASURED));
                let word = if self.skipped() {
                    SKIPPED
                } else {
                    Verdict::Failed.word()
                };
                cells.push(format!("{word}: {}", miss.text()));
            }
        }
        cells
    }
}

/// The highest peaks and dedicated card memory over the measured clips and both their jobs: what the rule reads.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Sum {
    pub(super) set_mb: u32,
    pub(super) commit_mb: u32,
    /// The workers' highest dedicated card memory, in MB; none on the processor.
    pub(super) card: Option<u32>,
}

impl Sum {
    /// The highest of `rows`' measures; none when no clip was measured.
    pub(super) fn of(rows: &[TrialRow]) -> Option<Self> {
        let measured: Vec<&Measured> = rows.iter().filter_map(|r| r.got.as_ref().ok()).collect();
        let top = |f: fn(&Measured) -> Option<u32>| measured.iter().filter_map(|m| f(m)).max();
        Some(Self {
            set_mb: top(|m| Some(m.set_mb()))?,
            commit_mb: top(|m| Some(m.commit_mb()))?,
            card: top(Measured::card_mb),
        })
    }

    /// This run's `cpu_mb` by `rule`.
    pub(super) fn cpu_mb(&self, rule: &TrialRule) -> u32 {
        rule.cpu_mb(self.set_mb, self.commit_mb)
    }

    /// This run's `card_mb` by `rule`; none on the processor.
    pub(super) fn card_mb(&self, rule: &TrialRule) -> Option<u32> {
        self.card.map(|t| rule.need_mb(t))
    }
}

/// True when the trial passes: some clip was measured and every row passes, so a trial that skipped them all fails.
pub(super) fn passes(rows: &[TrialRow]) -> bool {
    Sum::of(rows).is_some() && rows.iter().all(TrialRow::passes)
}

/// The table of `rows` under `lead`, then the numbers `rule` gives.
pub(super) fn lines(lead: &str, rows: &[TrialRow], rule: &TrialRule) -> Vec<String> {
    let mut out = vec![lead.to_owned()];
    out.extend(head(&HEAD));
    out.extend(rows.iter().map(|r| line(r.cells())));
    out.extend(said(Sum::of(rows), rule));
    out
}

/// The numbers `rule` gives for `sum`, in words.
fn said(sum: Option<Sum>, rule: &TrialRule) -> Vec<String> {
    let Some(sum) = sum else {
        return vec![NOTHING.to_owned()];
    };
    let how = format!(
        "plus {} %, rounded up to {} MB",
        rule.margin_pct, rule.step_mb
    );
    let (set, commit) = (sum.set_mb, sum.commit_mb);
    let mut out = vec![format!(
        "cpu_mb {}: peak working set {set} MB and peak commit {commit} MB, the larger {how}; a row takes the larger \
         of its processor and card runs.",
        sum.cpu_mb(rule)
    )];
    if let (Some(card), Some(used)) = (sum.card_mb(rule), sum.card) {
        out.push(format!(
            "card_mb {card}: the worker's dedicated card memory while it held the model (Windows' GPU Process Memory \
             counters, as Task Manager shows it), at most {used} MB, {how}."
        ));
    }
    out
}
