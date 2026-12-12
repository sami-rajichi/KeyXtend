//! G22 bench's model trial (`g22 bench --model`): one table row or model file reads every check clip through the gate
//! worker, on the processor or one card, each clip in a fresh job, then the clip repeated to a whole piece in another.
//! One table prints each clip's words wrong, warm wait, peak memory and the worker's dedicated card memory, then the
//! numbers its memory rule gives; never the text.
#![cfg(windows)]

mod long;
mod model;
mod peaks;
mod table;
mod vram;

use std::path::PathBuf;

use kx_module_api::ports::{CardId, CardUse, DevicePick, ModelFacts, Speech};
use kx_platform::speech::threads;
use serde_json::{Value, json};

use super::rig::{Case, NOT_ENDED, Rig};
use super::table::{Miss, secs};
use crate::apps::Ctx;
use crate::g22::BENCH;
use crate::g22cfg::{Clip, Trial, TrialRule};
use crate::out;
use long::{LongClip, long_ms, suffix};
use model::Tried;
use table::{Measured, Sum, TrialRow, Used, lines, passes};

/// Why a clip on a card has no numbers.
const NO_CARD: &str = "the card did not serve the run to its end";

/// Runs the trial `asked` names: each clip in turn, then the table on stdout and the numbers in the result line.
pub(super) fn run(ctx: &Ctx, asked: &Trial) -> Result<Value, String> {
    let rig = Rig::of(ctx.cfg)?;
    let tried = Tried::of(&rig, &asked.model)?;
    let card = match &asked.device {
        DevicePick::Card(id) => Some(id),
        DevicePick::Cpu | DevicePick::Auto => None,
    };
    let mut rows = Vec::new();
    for (lang, clip) in &rig.g.clips {
        eprintln!("g22 trial: {lang}");
        rows.push(row(
            &rig,
            &tried,
            card,
            (lang, clip),
            ctx.file(&suffix(lang)),
        ));
    }
    let (rule, device) = (&rig.g.trial, asked.device.name());
    let (threads, long_ms) = (
        threads(rig.settings.threads, rig.real),
        long_ms(&rig.settings),
    );
    let lead = lead(&tried.name, device, threads, long_ms, rule.cap_mb);
    let text = text(&lead, tried.facts(), &rows, rule);
    for line in &text {
        out::say!("{line}");
    }
    let (sum, pass) = (Sum::of(&rows), passes(&rows));
    let rows: Vec<Value> = rows.iter().map(TrialRow::json).collect();
    let result = json!({
        "gate": "G22", "name": BENCH, "trial": tried.name, "device": device, "threads": threads,
        "long_ms": long_ms, "pass": pass, "rows": rows, "cpu_mb": sum.map(|s| s.cpu_mb(rule)),
        "card_mb": sum.and_then(|s| s.card_mb(rule)), "table": text,
    });
    Ok(with_facts(result, tried.facts()))
}

/// The table's first line: the model, the device and its threads, the model's room and the long take's length.
fn lead(name: &str, device: &str, threads: u8, long_ms: u32, cap_mb: u32) -> String {
    format!(
        "G22 trial: {name} on {device} with {threads} threads, each clip in a fresh job whose model may take {cap_mb} \
         MB; the wait and words wrong are the warm take's after Stop. A long take of the clip repeated to {}, [voice] \
         piece_s and pad_ms, runs in a job of its own, and the peaks and card are the larger of both jobs.",
        secs(long_ms)
    )
}

/// The printed text: the lead, for a model file one line with the runner and codes its engine lists, in its order,
/// then the table and the rule's numbers.
fn text(
    lead: &str,
    facts: Option<&ModelFacts>,
    rows: &[TrialRow],
    rule: &TrialRule,
) -> Vec<String> {
    let mut text = lines(lead, rows, rule);
    if let Some(f) = facts {
        let (runner, langs) = (&f.runner, f.langs.join(", "));
        let line = format!(
            "The file's facts, as the engine lists them: runner {runner}; languages {langs}."
        );
        // Right after the lead, the first line `lines` gives.
        text.insert(1, line);
    }
    text
}

/// `result` with a model file's `runner` and `langs`, in the engine's order; a table row's is unchanged.
fn with_facts(mut result: Value, facts: Option<&ModelFacts>) -> Value {
    if let Some(f) = facts {
        result["runner"] = json!(f.runner);
        result["langs"] = json!(f.langs);
    }
    result
}

/// The row of `lang`'s clip: the model's case for it, its plain takes and its long take, each in a fresh job; the
/// long clip is written to `to`.
fn row(
    rig: &Rig,
    tried: &Tried,
    card: Option<&CardId>,
    (lang, clip): (&str, &Clip),
    to: PathBuf,
) -> TrialRow {
    let mut row = TrialRow {
        lang: lang.to_owned(),
        clip_ms: 0,
        got: Err(Miss::Unknown),
    };
    let Some(model) = tried.model(lang, rig.g.trial.cap_mb) else {
        return row;
    };
    match rig.clip(clip) {
        Ok((path, clip_ms)) => {
            let cores = rig.real;
            let case = Case {
                lang,
                clip,
                model,
                path,
                clip_ms,
                weak: false,
                cores,
            };
            row.clip_ms = clip_ms;
            row.got = measured(rig, &case, card, to).map_err(Miss::Fault);
        }
        Err(miss) => row.got = Err(miss),
    }
    row
}

/// `case`'s cold and warm takes in one fresh job, then one take of its clip repeated to a whole piece in another.
fn measured(
    rig: &Rig,
    case: &Case,
    card: Option<&CardId>,
    to: PathBuf,
) -> Result<Measured, String> {
    let plain = |s: &dyn Speech, u| rig.takes(s, case, u).map(|t| (t, t.card));
    let (timed, plain) = job(rig, case, card, plain)?;
    let long_ms = long_ms(&rig.settings);
    // The long clip's file is deleted when `file` drops, once its job has ended.
    let file = (rig.room(long_ms))
        .and_then(|()| LongClip::write(&case.path, long_ms, to))
        .map_err(|e| format!("long: {e}"))?;
    let case = Case {
        model: case.model.clone(),
        path: file.path().to_path_buf(),
        clip_ms: long_ms,
        ..*case
    };
    let take = |s: &dyn Speech, u| rig.one(s, &case, u).map(|t| ((), t.card));
    let ((), long) = job(rig, &case, card, take).map_err(|e| format!("long: {e}"))?;
    Ok(Measured { timed, plain, long })
}

/// One fresh job of the gate worker playing `case`'s clip: what `go`'s takes give, and what the job used.
fn job<T>(
    rig: &Rig,
    case: &Case,
    card: Option<&CardId>,
    go: impl FnOnce(&dyn Speech, Option<CardUse>) -> Result<(T, bool), String>,
) -> Result<(T, Used), String> {
    let gate = rig.gate(rig.spawner(), &case.path)?;
    let alive = gate.alive();
    let speech = rig.host(gate, case.cores)?;
    in_job(speech, card, go, used, || alive.none_within(rig.let_go()))
}

/// `go`'s takes on `speech`, the host of one job, then what the job used, which `read` takes while the job still holds
/// the model; the job ends as `speech` drops, and `ended` must see its worker go. `go` tells whether the card served.
fn in_job<T, S: Speech>(
    speech: S,
    card: Option<&CardId>,
    go: impl FnOnce(&dyn Speech, Option<CardUse>) -> Result<(T, bool), String>,
    read: impl FnOnce(bool) -> Result<Used, String>,
    ended: impl FnOnce() -> bool,
) -> Result<(T, Used), String> {
    let on_card = card.is_some();
    let got = go(&speech, card.map(least)).and_then(|(got, served)| {
        if on_card && !served {
            return Err(NO_CARD.into());
        }
        Ok((got, read(on_card)?))
    });
    drop(speech);
    if !ended() {
        return Err(NOT_ENDED.into());
    }
    got
}

/// What the one gate worker running uses now: its peaks and, `on_card`, its dedicated card memory.
fn used(on_card: bool) -> Result<Used, String> {
    let pid = peaks::worker()?;
    let card_mb = on_card.then(|| vram::dedicated_mb(pid)).transpose()?;
    Ok(Used {
        peaks: peaks::of_pid(pid)?,
        card_mb,
    })
}

/// Card `id` asked for the least the speech port takes, so only its own room decides; its need is what is measured.
fn least(id: &CardId) -> CardUse {
    CardUse {
        id: id.clone(),
        need_mb: *CardUse::NEED_MB.start(),
        margin_mb: *CardUse::MARGIN_MB.start(),
    }
}

#[cfg(test)]
mod tests;
