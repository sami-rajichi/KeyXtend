//! G22 bench's model trial (`g22 bench --model`): the model it runs, a table row by its id or a model file by its full
//! path, the device it runs on, and its rule (`[g22_bench.trial]`), which turns a run's peaks into a row's memory.
#![cfg(windows)]
#![cfg_attr(
    not(feature = "voice"),
    allow(dead_code, reason = "Only the voice gates run a trial.")
)]

use std::path::{Path, PathBuf};

use kx_mod_voice::models::table;
use kx_module_api::ports::{DevicePick, SpeechModel, path_ok};
use serde::Deserialize;

use crate::g22::{DEVICE_FLAG, MODEL_FLAG};

/// Hundredths in one, as a percent counts.
const PER_CENT: u64 = 100;

/// The model a trial runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrialModel {
    /// A models table row, by its id.
    Row(String),
    /// A model file, by its full path.
    File(PathBuf),
}

/// A trial: its model, on the processor or one card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trial {
    /// The model it runs.
    pub model: TrialModel,
    /// The processor or one card, never Automatic.
    pub device: DevicePick,
}

/// The trial's memory rule, as `models.toml`'s header states it, and the room its job gives the model.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrialRule {
    /// The margin a peak gets, in percent.
    pub margin_pct: u32,
    /// The need is rounded up to a multiple of this, in MB.
    pub step_mb: u32,
    /// The memory the model may take in its job beside `[voice] job_mb`, in MB, so the cap never cuts a measure.
    pub cap_mb: u32,
}

impl TrialRule {
    /// `peak_mb` plus the margin, rounded up to a multiple of the step; held at the top of a `u32`.
    pub fn need_mb(&self, peak_mb: u32) -> u32 {
        let with =
            (u64::from(peak_mb) * (PER_CENT + u64::from(self.margin_pct))).div_ceil(PER_CENT);
        let step = u64::from(self.step_mb.max(1));
        u32::try_from(with.div_ceil(step) * step).unwrap_or(u32::MAX)
    }

    /// A row's `cpu_mb`: the larger of peak working set `set_mb` and peak commit `commit_mb`, by the rule.
    pub fn cpu_mb(&self, set_mb: u32, commit_mb: u32) -> u32 {
        self.need_mb(set_mb.max(commit_mb))
    }

    /// Refuses a rule the trial could not run by, naming the first bad key.
    pub fn check(&self) -> Result<(), String> {
        if self.step_mb == 0 {
            return Err("g22_bench.trial.step_mb must be above 0".into());
        }
        if !SpeechModel::CPU_MB.contains(&self.cap_mb) {
            return Err(format!(
                "g22_bench.trial.cap_mb must be within {:?}, the speech port's model memory",
                SpeechModel::CPU_MB
            ));
        }
        Ok(())
    }
}

/// The model `--model`'s `value` names: a table row's id, else a model file's full path; anything else is refused.
pub fn model_arg(value: &str) -> Result<TrialModel, String> {
    let rows = table().map_err(|e| format!("the models table: {e}"))?;
    if rows.get(value).is_some() {
        return Ok(TrialModel::Row(value.to_owned()));
    }
    let path = Path::new(value);
    let name = path.file_name().and_then(|n| n.to_str());
    if path_ok(path) && name.is_some_and(|n| rows.is_model_file(n)) {
        return Ok(TrialModel::File(path.to_path_buf()));
    }
    Err(format!(
        "{MODEL_FLAG} takes a models table row's id or a model file's full path"
    ))
}

/// The trial `model` and `device` ask for, on the processor unless a card is named; none without a model. A device
/// without a model, or Automatic, is refused, as a trial measures one device.
pub fn trial_of(
    model: Option<TrialModel>,
    device: Option<DevicePick>,
) -> Result<Option<Trial>, String> {
    let device = match device {
        Some(DevicePick::Auto) => {
            let cpu = DevicePick::CPU;
            return Err(format!(
                "a trial's {DEVICE_FLAG} takes {cpu} or one card's id, as it measures one device"
            ));
        }
        other => other,
    };
    match (model, device) {
        (None, None) => Ok(None),
        (None, Some(_)) => Err(format!(
            "{DEVICE_FLAG} on the bench needs {MODEL_FLAG}, the model it runs"
        )),
        (Some(model), device) => Ok(Some(Trial {
            model,
            device: device.unwrap_or(DevicePick::Cpu),
        })),
    }
}

#[cfg(test)]
mod tests;
