//! What every system's packages start from: the settings and the facts, and the checked stage, whose program says it was
//! built at the workspace's version.

use std::path::{Path, PathBuf};

use kx_platform::stamp;

use super::config::{DistConfig, PRODUCT, VERSION};
use super::facts::Facts;
use super::fill::template;
use super::licence::Licence;
use super::tree::{self, Commit};
use super::{DistError, version};
use crate::devtools::config::{self as dev, DevSetup};
use crate::devtools::stage::{self, Format, Host, OsStage, StageConfig};
use crate::devtools::{DevError, own, paths};
use crate::workspace;

/// The extensions of the agreement's drafts and of their made texts.
pub(super) const DRAFT: &str = "md";
const TXT: &str = "txt";

/// What one build reads first.
pub(super) struct Job {
    pub(super) json: String,
    pub(super) setup: DevSetup,
    pub(super) stage: StageConfig,
    pub(super) config: DistConfig,
    pub(super) facts: Facts,
    /// The stage folder.
    pub(super) folder: PathBuf,
}

/// Reads the settings and the facts.
pub(super) fn read() -> Result<Job, DistError> {
    let json = workspace::metadata_json()?;
    let (setup, stage, config) = (dev::load(&json)?, stage::load(&json)?, super::load(&json)?);
    let facts = Facts::read(&json, &setup.root, &stage.app, &config)?;
    let folder = setup.path(&stage.out_dir).join(&stage.app);
    Ok(Job {
        json,
        setup,
        stage,
        config,
        facts,
        folder,
    })
}

/// The stage's files, once it passed its own check and its program says it was built at the workspace's version.
pub(super) fn staged(job: &Job) -> Result<Vec<PathBuf>, DistError> {
    if !own::check(&job.folder)? {
        return Err(DevError::NotAFolder(paths::text(&job.folder)).into());
    }
    stage::verify(&job.setup, &job.stage, &job.folder, env)?;
    let os = job.stage.os().map_err(DevError::from)?;
    let program = job.folder.join(os.bin()).join(job.stage.program());
    let got = stamp(os.format, &std::fs::read(program)?);
    let want = &job.facts.version.text;
    if got.as_ref() != Some(want) {
        return Err(DistError::Stamp {
            want: want.clone(),
            got,
        });
    }
    Ok(paths::files(&job.folder)?)
}

/// What the Linux packages start from, all of one checked stage.
pub(super) struct LinuxJob {
    pub(super) job: Job,
    /// The stage's files, each by its path in it.
    pub(super) files: Vec<PathBuf>,
    pub(super) commit: Commit,
    pub(super) licence: Licence,
}

/// Reads what the Linux packages start from; they are built on Linux alone.
pub(super) fn linux() -> Result<LinuxJob, DistError> {
    let job = read()?;
    if job.stage.host != Some(Host::Linux) {
        return Err(DistError::System(Host::Linux.name()));
    }
    Ok(LinuxJob {
        files: staged(&job)?,
        commit: tree::commit(&job.setup.root)?,
        licence: Licence::read(&job.json, &job.stage.app)?,
        job,
    })
}

/// Says where the made file `path` is and how big.
pub(super) fn tell(path: &Path) -> Result<(), DistError> {
    let size = std::fs::metadata(path)?.len();
    println!("{} ({} MB)", paths::text(path), paths::mb(size));
    Ok(())
}

/// The version the program `bytes` tells: in its version facts on Windows, by its stamp elsewhere.
fn stamp(format: Format, bytes: &[u8]) -> Option<String> {
    match format {
        Format::Pe => version::stamped(bytes),
        Format::Elf => stamp::read(bytes),
    }
}

/// A package's name from the table's `pattern`.
pub(super) fn named(pattern: &str, facts: &Facts) -> String {
    pattern
        .replace(PRODUCT, &facts.product)
        .replace(VERSION, &facts.version.text)
}

/// `name` with the extension `ext`.
pub(super) fn ext(name: &str, ext: &str) -> PathBuf {
    PathBuf::from(format!("{name}.{ext}"))
}

/// The name of `lang`'s made agreement among the notices, from the drafts' `stem`.
pub(super) fn agreement(stem: &str, lang: &str) -> String {
    format!("{stem}-{lang}.{TXT}")
}

/// Each language's agreement as the Linux packages keep it: its name among the notices, and its text.
pub(super) fn agreements(
    root: &Path,
    config: &DistConfig,
) -> Result<Vec<(String, String)>, String> {
    let one = |lang: &String| {
        let draft = format!("{}/{lang}.{DRAFT}", config.agreement);
        let name = agreement(config.agreement_stem(), lang);
        Ok((name, template(root, &draft)?))
    };
    config.languages.iter().map(one).collect()
}

/// The staged files that run, the app and its worker, by their paths in the stage of the system `os`.
pub(super) fn programs(stage: &StageConfig, os: &OsStage) -> [PathBuf; 2] {
    [&stage.app, &stage.worker].map(|n| os.bin().join(n))
}

/// The process environment.
pub(super) fn env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dist::facts::tests::sample;

    #[test]
    fn a_package_is_named_by_the_product_and_the_version() {
        assert_eq!(
            named("{product}-Setup-{version}", &sample()),
            "KeyXtend-Setup-0.9.11-test"
        );
        assert_eq!(
            ext("KeyXtend-0.9.11-test-portable", "zip"),
            PathBuf::from("KeyXtend-0.9.11-test-portable.zip")
        );
    }

    #[test]
    fn each_systems_program_tells_its_version_its_own_way() {
        let windows = version::tests::program("0.9.11-test", 512);
        let linux = b"\x7fELF KeyXtend program version 0.9.11-test; more";
        let version = Some("0.9.11-test".to_owned());
        assert_eq!(stamp(Format::Pe, &windows), version);
        assert_eq!(stamp(Format::Elf, linux), version);
        assert_eq!(stamp(Format::Elf, &windows), None);
    }
}
