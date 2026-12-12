//! What every run of G22's bench reads and does, the bench's and the trial's alike: the gate worker, the shipped voice
//! files, the product's `[voice]` defaults and the real cores; a clip's path and length; and one case's takes on the
//! product's speech host.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use kx_mod_voice::VoiceSettings;
use kx_module_api::MS_PER_S;
use kx_module_api::ports::{CardUse, Speech, SpeechModel};
use kx_platform::speech::{Assets, Hardware, WorkerSpeech};
use kx_platform_windows::{QpcClock, WinHardware, WinSpawner};

use super::clip;
use super::spawn::{Cores, GateWorker};
use super::table::{Miss, Timed};
use super::take::{Script, Take, take};
use super::within;
use crate::config::GatesConfig;
use crate::g22;
use crate::g22cfg::{Clip, G22Bench};
use crate::out;

/// Why a case has no numbers, beside a take's own fault.
pub(super) const NOT_ENDED: &str = "the worker did not end in time";
const RELOADED: &str = "the warm take loaded the model again";
const TOO_LONG: &str = "the clip and its tail pass [voice] record_max_s";
const NOT_UTF8: &str = "the clip's path is not UTF-8";

/// One clip in one mode: its model, its plain path and length, and the cores the host counts.
pub(super) struct Case<'c> {
    pub(super) lang: &'c str,
    pub(super) clip: &'c Clip,
    pub(super) model: SpeechModel,
    pub(super) path: PathBuf,
    pub(super) clip_ms: u32,
    pub(super) weak: bool,
    pub(super) cores: usize,
}

/// What a run reads once: the resolved worker and voice files, the product's `[voice]` defaults and the real cores.
pub(super) struct Rig<'a> {
    pub(super) g: &'a G22Bench,
    pub(super) worker: PathBuf,
    voice: PathBuf,
    detector: PathBuf,
    pub(super) settings: VoiceSettings,
    pub(super) real: usize,
}

impl<'a> Rig<'a> {
    /// The rig `cfg` describes, its paths from the settings folder; a missing file is an error naming it.
    pub(super) fn of(cfg: &'a GatesConfig) -> Result<Self, String> {
        let g = &cfg.g22_bench;
        let file = |rel: &str| out::plain(&cfg.dir.join(rel));
        let worker =
            file(&g.worker).map_err(|e| format!("{e}; build it with {}", g22::worker_build()))?;
        let voice = file(&g.voice_dir)?;
        Ok(Self {
            g,
            worker,
            detector: out::plain(&voice.join(&g.detector))?,
            voice,
            settings: VoiceSettings::from_defaults().map_err(|e| e.to_string())?,
            real: WinHardware::new().cores(),
        })
    }

    /// The gate worker's own spawner, in normal mode.
    pub(super) fn spawner(&self) -> WinSpawner {
        WinSpawner::at(self.worker.clone())
    }

    /// `clip`'s plain path and length; refused when it and the tail pass `[voice] record_max_s`.
    pub(super) fn clip(&self, clip: &Clip) -> Result<(PathBuf, u32), Miss> {
        let path = out::plain(&self.voice.join(&clip.file)).map_err(Miss::Fault)?;
        let clip_ms = clip::read_ms(&path).map_err(Miss::Fault)?;
        self.room(clip_ms).map_err(Miss::Fault)?;
        Ok((path, clip_ms))
    }

    /// Refuses a clip of `clip_ms` that, with the tail, passes `[voice] record_max_s`.
    pub(super) fn room(&self, clip_ms: u32) -> Result<(), String> {
        let room = u64::from(self.settings.record_max_s) * u64::from(MS_PER_S);
        if u64::from(clip_ms) + self.g.tail_ms >= room {
            return Err(TOO_LONG.into());
        }
        Ok(())
    }

    /// The gate worker `spawner` starts, playing the clip at `path` after the voice job's words.
    pub(super) fn gate(&self, spawner: WinSpawner, path: &Path) -> Result<GateWorker, String> {
        let clip = path.to_str().ok_or(NOT_UTF8)?;
        Ok(self.worker_with(spawner, vec![g22::sound_flag(), clip.to_owned()]))
    }

    /// The gate worker playing nothing, for a job that hears no sound.
    pub(super) fn quiet(&self) -> GateWorker {
        self.worker_with(self.spawner(), Vec::new())
    }

    /// The gate worker `spawner` starts with `extra` after the voice job's words.
    fn worker_with(&self, spawner: WinSpawner, extra: Vec<String>) -> GateWorker {
        GateWorker::new(spawner, extra, Duration::from_millis(self.g.end_wait_ms))
    }

    /// The product's speech host over `gate`, counting `cores` for its threads.
    pub(super) fn host(
        &self,
        gate: GateWorker,
        cores: usize,
    ) -> Result<WorkerSpeech<GateWorker>, String> {
        let clock = Arc::new(QpcClock::new().map_err(|e| e.to_string())?);
        let assets = Assets {
            detector: self.detector.clone(),
            ..Assets::default()
        };
        let cores: Arc<dyn Hardware> = Arc::new(Cores(cores));
        Ok(WorkerSpeech::new(gate, clock, assets, cores))
    }

    /// The cold take of `case` on `speech`, which loads the model on `card` or the processor, then the warm take on
    /// the loaded model.
    pub(super) fn takes(
        &self,
        speech: &dyn Speech,
        case: &Case,
        card: Option<CardUse>,
    ) -> Result<Timed, String> {
        let (ask, script) = (
            self.settings.ask(Some(case.model.clone()), card),
            self.script(case),
        );
        let cold = take(speech, ask.clone(), &script).map_err(|e| format!("cold: {e}"))?;
        let warm = take(speech, ask, &script).map_err(|e| format!("warm: {e}"))?;
        if warm.load_ms > 0 {
            return Err(RELOADED.into());
        }
        Ok(Timed {
            start_ms: cold.open_ms,
            load_ms: cold.load_ms,
            first_use_ms: cold.total_ms,
            first_ms: warm.first_ms,
            total_ms: warm.total_ms,
            peak_mb: cold.memory_mb.max(warm.memory_mb),
            wrong: warm.wrong,
            card: warm.card,
        })
    }

    /// One take of `case` on `speech`, which loads the model on `card` or the processor.
    pub(super) fn one(
        &self,
        speech: &dyn Speech,
        case: &Case,
        card: Option<CardUse>,
    ) -> Result<Take, String> {
        let ask = self.settings.ask(Some(case.model.clone()), card);
        take(speech, ask, &self.script(case))
    }

    /// What a take of `case` hears and judges by: the clip and the tail in level notes, the host's wait, the sentence.
    fn script<'c>(&self, case: &'c Case) -> Script<'c> {
        let sound_ms = u64::from(case.clip_ms).saturating_add(self.g.tail_ms);
        let levels = sound_ms.saturating_mul(u64::from(self.settings.level_hz));
        Script {
            levels: u32::try_from(levels.div_ceil(u64::from(MS_PER_S))).unwrap_or(u32::MAX),
            within: within(&self.settings),
            sentence: &case.clip.sentence,
            also: &case.clip.also,
            lang: case.lang,
        }
    }

    /// The longest wait for a worker let go to end: the host's goodbye within one answer, then the end's own wait.
    pub(super) fn let_go(&self) -> Duration {
        Duration::from_millis(u64::from(self.settings.ask_ms).saturating_add(self.g.end_wait_ms))
    }
}

/// The models folder `g` names, which must be a folder.
pub(super) fn models(g: &G22Bench) -> Result<PathBuf, String> {
    let models = PathBuf::from(g.models()?);
    if !models.is_dir() {
        return Err(format!(
            "g22_bench.models_dir {} is no folder",
            models.display()
        ));
    }
    Ok(models)
}
