//! The model a trial runs, resolved once: a table row in the models folder, or a model file and the facts the engine
//! reads from it, as the product reads a file no row names. Either way its job gives it the trial's room.
#![cfg(windows)]

use std::path::{Path, PathBuf};

use kx_mod_voice::models::{Other, Row, table};
use kx_module_api::ports::{ModelFacts, Speech, SpeechModel};

use super::super::rig::{self, NOT_ENDED, Rig};
use crate::g22cfg::TrialModel;

/// Why a model file cannot be tried.
const NO_FILE: &str = "the model file is not there";
const NO_SIZE: &str = "the model file is empty or past the speech port's size";

/// Where the model comes from.
enum Source {
    /// A table row, in the models folder.
    Row { row: &'static Row, folder: PathBuf },
    /// A file in `folder`, with the languages and runner its facts name.
    File {
        other: Other,
        folder: PathBuf,
        facts: ModelFacts,
    },
}

/// The model a trial runs, and its shown name: the row's, or the file's.
pub(super) struct Tried {
    pub(super) name: String,
    from: Source,
}

impl Tried {
    /// The model `asked` names, its file found; a file's facts are read through the gate worker.
    pub(super) fn of(rig: &Rig, asked: &TrialModel) -> Result<Self, String> {
        match asked {
            TrialModel::Row(id) => {
                let rows = table().map_err(|e| format!("the models table: {e}"))?;
                let row = rows
                    .get(id)
                    .ok_or_else(|| format!("no models table row is {id}"))?;
                let folder = rig::models(rig.g)?;
                if !folder.join(&row.file).is_file() {
                    return Err(format!("{} is not in the models folder", row.file));
                }
                Ok(Self::row(row, folder))
            }
            TrialModel::File(path) => file(rig, path),
        }
    }

    /// Row `row` in `folder`.
    pub(super) fn row(row: &'static Row, folder: PathBuf) -> Self {
        let name = row.name.clone();
        Self {
            name,
            from: Source::Row { row, folder },
        }
    }

    /// File `other` in `folder`, whose facts are `facts`.
    pub(super) fn file(other: Other, folder: PathBuf, facts: ModelFacts) -> Self {
        let name = other.name.clone();
        let from = Source::File {
            other,
            folder,
            facts,
        };
        Self { name, from }
    }

    /// The runner and language codes the engine lists for a model file, in its order; none for a table row.
    pub(super) fn facts(&self) -> Option<&ModelFacts> {
        match &self.from {
            Source::File { facts, .. } => Some(facts),
            Source::Row { .. } => None,
        }
    }

    /// The model a job loads for `lang`, which may take `cap_mb`; none when it does not know the language.
    pub(super) fn model(&self, lang: &str, cap_mb: u32) -> Option<SpeechModel> {
        let model = match &self.from {
            Source::Row { row, folder } => row.model(folder, lang),
            Source::File {
                other,
                folder,
                facts,
            } => other.model(folder, facts, lang),
        }?;
        Some(SpeechModel {
            cpu_mb: cap_mb,
            ..model
        })
    }
}

/// The model file at `path`, its facts read in a job of its own that must end before the clips.
fn file(rig: &Rig, path: &Path) -> Result<Tried, String> {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name().and_then(|n| n.to_str()))
    else {
        return Err(NO_FILE.into());
    };
    let bytes = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)
        .ok_or(NO_FILE)?
        .len();
    let other = Other {
        name: name.to_owned(),
        bytes,
    };
    let ask = other.facts(folder, rig.settings.job()).ok_or(NO_SIZE)?;
    let gate = rig.quiet();
    let alive = gate.alive();
    let facts = rig.host(gate, rig.real)?.facts(&ask);
    if !alive.none_within(rig.let_go()) {
        return Err(NOT_ENDED.into());
    }
    let facts = facts.map_err(|e| format!("the model file's facts: {e}"))?;
    Ok(Tried::file(other, folder.to_path_buf(), facts))
}
