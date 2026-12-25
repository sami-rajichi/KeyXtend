//! The files a release offers people, named as the packages' table names them, and the address of each, by the rule
//! winget's listing and Linux's one command follow; the website takes both from here. Below it, the steps of the release
//! workflow (ADR-0120).

mod files;
mod newest;
mod notes;

use super::config::{DistConfig, PRODUCT, VERSION};
use super::version::Release;
use super::{DistError, deb, fill, job, windows};
use crate::cli::ReleaseStep;
use crate::devtools::stage::Host;

/// The portable folder's extension.
const ZIP: &str = "zip";

/// One file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Download {
    /// Its name in the packages' table.
    pub id: &'static str,
    /// The system it is for.
    pub host: Host,
    pub file: String,
    pub address: String,
}

/// The files of the release `version` of `product`, in the project's `repository`.
pub(crate) fn downloads(
    config: &DistConfig,
    product: &str,
    version: &str,
    repository: &str,
) -> Vec<Download> {
    let one = |id, host, pattern: &str, ext: &str| {
        let name = pattern.replace(PRODUCT, product).replace(VERSION, version);
        let file = format!("{name}.{ext}");
        let address = config.download(repository, version, &file);
        Download {
            id,
            host,
            file,
            address,
        }
    };
    let (w, l) = (&config.windows, &config.linux);
    vec![
        one("installer", Host::Windows, &w.installer, windows::EXE),
        one("portable", Host::Windows, &w.portable, ZIP),
        one("deb", Host::Linux, &l.name(&l.deb), deb::DEB),
    ]
}

/// Does one `step` of a release.
pub(super) fn run(step: &ReleaseStep) -> Result<(), DistError> {
    let job = job::read()?;
    match step {
        ReleaseStep::Tag(tag) => named(&job.config, &job.facts.version, tag),
        ReleaseStep::Files => files::gather(&job),
        ReleaseStep::Notes => {
            let template = fill::template(&job.setup.root, &job.config.release.notes);
            let text = template.and_then(|t| notes::text(&t, &job.config, &job.facts));
            print!("{}", text.map_err(DistError::Release)?);
            Ok(())
        }
        ReleaseStep::Newest => newest::write(&job),
    }
}

/// Refuses a `tag` but the one of this very `version`, and a version that is not three plain numbers, as people get no
/// other.
fn named(config: &DistConfig, version: &Release, tag: &str) -> Result<(), DistError> {
    if !version.plain() {
        let why = format!("{} is no version people get", version.text);
        return Err(DistError::Tag(why));
    }
    let want = config.tag(&version.text);
    if tag != want {
        let why = format!("{tag} is pushed, but this version's tag is {want}");
        return Err(DistError::Tag(why));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
