//! The files one system's machine makes for a release, by the tables, gathered in one folder with their fingerprints
//! for the workflow's later jobs to check (ADR-0120).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::super::config::DistConfig;
use super::super::facts::Facts;
use super::super::job::{self, Job};
use super::super::{DistError, deb, linux, sbom, sha256, winget};
use super::downloads;
use crate::devtools::stage::{self, Host, StageError};
use crate::devtools::{DevError, own, paths};

/// What the list of fingerprints beside the folder is called: the folder's name with this added.
const SUMS: &str = "sha256";

/// What a file is for, by the folder it is gathered in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Group {
    /// What people download.
    Packages,
    /// The list of the packages' parts, beside them.
    Sbom,
    /// What the maker takes from the finished run: the one command's script and winget's listing.
    Kept,
}

impl Group {
    /// The folder's name.
    pub(super) fn folder(self) -> &'static str {
        match self {
            Self::Packages => "packages",
            Self::Sbom => "sbom",
            Self::Kept => "kept",
        }
    }
}

/// Every file that the machine of the system `host` makes, by its path in the packages' folder.
pub(super) fn planned(
    host: Host,
    root: &Path,
    config: &DistConfig,
    facts: &Facts,
) -> Result<Vec<(Group, PathBuf)>, DistError> {
    let mut files = match host {
        Host::Windows => {
            let version = &facts.version.text;
            let packages = downloads(config, &facts.product, version, &facts.repository);
            let packages = packages.into_iter().map(|d| PathBuf::from(d.file));
            let listing = winget::planned(root, config, version)?.into_iter();
            let packages = packages.map(|f| (Group::Packages, f));
            packages.chain(listing.map(|f| (Group::Kept, f))).collect()
        }
        Host::Linux => vec![
            (Group::Packages, deb::name(config, facts)),
            (Group::Packages, linux::archive(config, facts)),
            (Group::Kept, config.linux.install.file()),
        ],
    };
    files.push((Group::Sbom, sbom::name(config, facts, host)));
    Ok(files)
}

/// Gathers this system's files, refuses one that is missing or names this machine, and writes their fingerprints.
pub(super) fn gather(job: &Job) -> Result<(), DistError> {
    let host = job.stage.host.ok_or(DevError::from(StageError::NoTable))?;
    let root = &job.setup.root;
    let files = planned(host, root, &job.config, &job.facts)?;
    let (from, to) = (&job.config.out_dir, &job.config.release.out_dir);
    let (from, to) = (job.setup.path(from), job.setup.path(to));
    let place =
        |(group, file): &(Group, PathBuf)| Path::new(host.name()).join(group.folder()).join(file);
    let places: Vec<PathBuf> = files.iter().map(place).collect();
    own::begin(&to, places.iter())?;
    for ((_, file), place) in files.iter().zip(&places) {
        copy(&from.join(file), &to.join(place))?;
    }
    stage::unnamed(&job.setup, &job.stage, &to, job::env)?;
    let sums = to.with_extension(SUMS);
    std::fs::write(&sums, list(&to, &places)?)?;
    println!("{}\n{}", paths::text(&to), paths::text(&sums));
    Ok(())
}

/// Copies the made file `from` to `to`, or says which one is missing.
fn copy(from: &Path, to: &Path) -> Result<(), DistError> {
    if !from.is_file() {
        let why = format!("{} is missing: make it first", paths::text(from));
        return Err(DistError::Release(why));
    }
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::copy(from, to)?;
    Ok(())
}

/// The fingerprint of each of the `places` in `folder`, as `sha256sum -c` reads them on any system.
pub(super) fn list(folder: &Path, places: &[PathBuf]) -> Result<String, DistError> {
    let mut lines = String::new();
    for place in places {
        let sum = sha256(&std::fs::read(folder.join(place))?);
        // Writing to a String cannot fail.
        let _ = writeln!(lines, "{sum}  {}", paths::text(place).replace('\\', "/"));
    }
    Ok(lines)
}
