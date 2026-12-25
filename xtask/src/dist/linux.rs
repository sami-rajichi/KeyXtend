//! `cargo xtask dist linux`: everything a Linux PC gets, from one checked stage (ADR-0112). That is the `.deb`, the
//! folder for every other Linux, and the script of the one command, which holds both files' SHA-256. The website serves
//! the script and the project's release the files, so a swapped file is caught by a value from another place.

mod folder;
mod script;
mod words;

use std::path::{Path, PathBuf};

use self::script::Brought;
pub(crate) use self::script::commands;
use super::DistError;
use super::config::{DistConfig, Install};
use super::deb;
use super::facts::Facts;
use super::job::{self, LinuxJob, ext, named};
use crate::devtools::stage::{OsStage, StageConfig};
use crate::devtools::{own, paths};

/// The archive's extension: every Linux of the base opens it, and `xz` makes the smallest one.
const ARCHIVE: &str = "tar.xz";

/// What the script and the folder are made from, all read before.
struct Parts<'a> {
    /// The workspace's root.
    root: &'a Path,
    stage: &'a StageConfig,
    config: &'a DistConfig,
    facts: &'a Facts,
}

impl Parts<'_> {
    /// The one command's own table.
    fn install(&self) -> &Install {
        &self.config.linux.install
    }

    /// Linux's stage table.
    fn os(&self) -> &OsStage {
        &self.stage.linux
    }
}

/// Makes the package, the folder and the script, and says where they are and what a person copies in each language.
pub(super) fn run() -> Result<(), DistError> {
    let from = job::linux()?;
    let job = &from.job;
    let install = &job.config.linux.install;
    let out = job.setup.path(&job.config.out_dir);
    let names = [
        deb::name(&job.config, &job.facts),
        archive(&job.config, &job.facts),
        install.file(),
    ];
    own::begin(&out, names.iter())?;
    std::fs::create_dir_all(&out)?;
    let [deb, archive, script] = names.map(|n| out.join(n));
    deb::make(&from, &deb)?;
    let parts = Parts {
        root: &job.setup.root,
        stage: &job.stage,
        config: &job.config,
        facts: &job.facts,
    };
    let text = text(&from, &parts, &deb, &archive)?;
    std::fs::write(&script, text)?;
    job::tell(&deb)?;
    job::tell(&archive)?;
    println!("{}", paths::text(&script));
    let (config, site) = (&job.config, &job.facts.website);
    let commands = commands(&job.setup.root, config, &job.stage.app, site);
    for (lang, command) in commands.map_err(DistError::Command)? {
        println!("{lang}: {command}");
    }
    Ok(())
}

/// The archive's file name.
pub(super) fn archive(config: &DistConfig, facts: &Facts) -> PathBuf {
    let install = &config.linux.install;
    ext(&install.name(&named(&install.folder, facts)), ARCHIVE)
}

/// Makes the archive, and the script's text for it and for the made package `deb`.
fn text(from: &LinuxJob, p: &Parts, deb: &Path, archive: &Path) -> Result<String, DistError> {
    let kept = script::text(p, None).map_err(DistError::Command)?;
    let items = folder::items(p, &from.job.folder, &from.files, kept);
    let items = items.map_err(DistError::Command)?;
    folder::pack(&items, p, archive, &from.commit)?;
    let brought = [
        Brought::read(deb, 0)?,
        Brought::read(archive, deb::size(&items)?)?,
    ];
    script::text(p, Some(&brought)).map_err(DistError::Command)
}

#[cfg(test)]
mod tests;
