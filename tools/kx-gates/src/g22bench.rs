//! G22's bench (`g22 bench`, risk 7): each check clip's default model reads that clip through the gate worker and the
//! product's speech host, normal then as the roadmap's weak PC, and one table of numbers prints, never the text. Weak
//! mode is `[weak]`'s few slow cores (the job's cap), no AVX (a worker folder with only the plain processor parts) and
//! its memory (the product's own fit rule); the bench starts no screen and moves nothing. With `--model`, it runs the
//! model trial (`trial`) in its place.
#![cfg(windows)]

pub(crate) mod clip;
mod rig;
mod spawn;
mod table;
mod take;
mod trial;

use std::path::PathBuf;
use std::time::Duration;

use kx_mod_voice::VoiceSettings;
use kx_mod_voice::models::{Row as ModelRow, table as models};
use kx_module_api::ports::{Memory, ModelState};
use kx_platform_windows::WinSpawner;
use kx_platform_windows::worker::CpuCap;
use serde_json::{Value, json};

use crate::apps::Ctx;
use crate::config::GatesConfig;
use crate::g22::BENCH;
use crate::g22cfg::Clip;
use crate::out;
use crate::weakcfg::Weak;
use rig::{Case, NOT_ENDED, Rig};
use spawn::lock;
use table::{Miss, Row, Rule, Timed, mode};

/// Why a row has no numbers, beside a take's own fault.
const NO_DEFAULT: &str = "no default model";

/// What the bench reads beside the rig: the weak PC, its worker and the models folder.
struct Bench<'a> {
    rig: Rig<'a>,
    weak: Weak,
    weak_worker: PathBuf,
    models: PathBuf,
}

/// Runs the bench: both modes of each clip, then the table on stdout and the numbers in the result line; or the
/// trial the command line asks for.
pub fn run(ctx: &Ctx) -> Result<Value, String> {
    if let Some(asked) = &ctx.cfg.g22_bench.asked {
        return trial::run(ctx, asked);
    }
    let bench = Bench::of(ctx.cfg)?;
    let rule = bench.rule();
    let mut rows = Vec::new();
    for (lang, clip) in &bench.rig.g.clips {
        for weak in [false, true] {
            eprintln!("g22 bench: {lang}, {}", mode(weak));
            rows.push(bench.row(lang, clip, weak));
        }
    }
    let mut text = vec![bench.lead(&rule)];
    text.extend(table::lines(&rows, &rule));
    for line in &text {
        out::say!("{line}");
    }
    let pass = table::pass(&rows, &rule);
    let rows: Vec<Value> = rows.iter().map(|r| r.json(&rule)).collect();
    Ok(json!({ "gate": "G22", "name": BENCH, "pass": pass, "rows": rows, "table": text }))
}

impl<'a> Bench<'a> {
    /// The bench `cfg` describes, with its weak PC and its paths from the settings folder; a missing file is an error
    /// naming it.
    fn of(cfg: &'a GatesConfig) -> Result<Self, String> {
        let rig = Rig::of(cfg)?;
        let (g, card) = (rig.g, &cfg.g22_staged.card_part);
        let parts = &g.weak_parts;
        let weak_worker = out::plain(&cfg.dir.join(&g.weak_worker)).map_err(|e| {
            format!("{e}; copy the gate worker's folder there with only {parts:?} and no {card}")
        })?;
        spawn::plain_parts(&weak_worker, &g.part_prefix, &g.weak_parts, card)?;
        let models = rig::models(g)?;
        Ok(Self {
            rig,
            weak: cfg.weak,
            weak_worker,
            models,
        })
    }

    /// The pass rule: the settings' rates (weak's only marks a row slow), and `[voice] card_diff` words wrong.
    fn rule(&self) -> Rule {
        let g = self.rig.g;
        Rule {
            rtf: g.max_rtf,
            weak_rtf: g.max_weak_rtf,
            wrong: u16::from(self.rig.settings.card_diff),
        }
    }

    /// The table's first line: weak mode and the pass rule.
    fn lead(&self, rule: &Rule) -> String {
        let w = self.weak;
        format!(
            "G22 bench: weak mode is {} cores at {} % each, {} MB and only {:?}; RTF is the warm wait over the \
             clip; {}",
            w.cores,
            w.core_pct,
            w.mem_mb,
            self.rig.g.weak_parts,
            rule.text()
        )
    }

    /// The row of `lang`'s clip in one mode.
    fn row(&self, lang: &str, clip: &Clip, weak: bool) -> Row {
        let cores = if weak {
            usize::from(self.weak.cores)
        } else {
            self.rig.real
        };
        let default = models().ok().and_then(|t| t.default_for(lang));
        let mut row = Row {
            lang: lang.to_owned(),
            model: default.map(|r| r.name.clone()).unwrap_or_default(),
            weak,
            cores,
            cap: None,
            clip_ms: 0,
            got: Err(Miss::Fault(NO_DEFAULT.into())),
        };
        if let Some(default) = default {
            match self.case(lang, clip, default, weak, cores) {
                Ok(case) => (row.clip_ms, (row.cap, row.got)) = (case.clip_ms, self.timed(&case)),
                Err(miss) => row.got = Err(miss),
            }
        }
        row
    }

    /// The case of `lang`'s clip: its default model, which must fit the mode's PC and be in the folder, and the clip.
    fn case<'c>(
        &self,
        lang: &'c str,
        clip: &'c Clip,
        default: &ModelRow,
        weak: bool,
        cores: usize,
    ) -> Result<Case<'c>, Miss> {
        self.fits(default, weak)?;
        let fault = |e: &str| Miss::Fault(e.to_owned());
        let model = default
            .model(&self.models, lang)
            .ok_or_else(|| fault("the default does not know it"))?;
        if !model.file.expose().is_file() {
            return Err(fault(&format!(
                "{} is not in the models folder",
                default.file
            )));
        }
        let (path, clip_ms) = self.rig.clip(clip)?;
        Ok(Case {
            lang,
            clip,
            model,
            path,
            clip_ms,
            weak,
            cores,
        })
    }

    /// In weak mode, the product's own rule on the weak PC's memory: `NotHere` when it would mark the default so.
    fn fits(&self, default: &ModelRow, weak: bool) -> Result<(), Miss> {
        if !weak {
            return Ok(());
        }
        let total_mb = self.weak.mem_mb;
        let memory = Memory {
            total_mb,
            free_mb: total_mb,
        };
        match default.not_here(&memory, self.rig.settings.job_mb) {
            Some(ModelState::NotHere {
                need_mb, have_mb, ..
            }) => Err(Miss::NotHere { need_mb, have_mb }),
            _ => Ok(()),
        }
    }

    /// Both takes of `case` in one fresh job, then its end: the cap read back from the job and what was measured.
    fn timed(&self, case: &Case) -> (Option<u32>, Result<Timed, Miss>) {
        let spawner = if case.weak {
            let cap = CpuCap {
                cores: case.cores,
                pct: self.weak.core_pct,
            };
            WinSpawner::at(self.weak_worker.clone()).capped(cap)
        } else {
            self.rig.spawner()
        };
        let gate = match self.rig.gate(spawner, &case.path) {
            Ok(gate) => gate,
            Err(e) => return (None, Err(Miss::Fault(e))),
        };
        let (cap, alive) = (gate.cap(), gate.alive());
        let got = (self.rig.host(gate, case.cores)).and_then(|s| self.rig.takes(&s, case, None));
        let ended = alive.none_within(self.rig.let_go());
        let got = got.and_then(|t| if ended { Ok(t) } else { Err(NOT_ENDED.into()) });
        (*lock(&cap), got.map_err(Miss::Fault))
    }
}

/// The longest wait for a clip to be heard, or for text after Stop: the host's own for a load, a warm-up and a piece,
/// and one answer, from the product's settings `s`.
pub(crate) fn within(s: &VoiceSettings) -> Duration {
    let secs = u64::from(s.load_s) + u64::from(s.warm_s) + u64::from(s.piece_wait_s);
    Duration::from_secs(secs) + Duration::from_millis(u64::from(s.ask_ms))
}

#[cfg(test)]
mod tests;
