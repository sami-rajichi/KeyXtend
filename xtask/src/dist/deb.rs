//! `cargo xtask dist deb`: the checked Linux stage as a package for Ubuntu, Debian and Mint (ADR-0112). Every file, field
//! and script is made here on any system, so every system tests them; only the last step, on Linux, calls `dpkg-deb`.

mod build;
mod control;
mod items;
mod metainfo;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::DistError;
use super::app::{App, ends};
use super::config::{DistConfig, Linux};
use super::facts::Facts;
use super::fill::{Values, fill, template};
use super::job::{self, LinuxJob, ext, named};
use super::licence::Licence;
use super::tree::{Item, What};
use crate::devtools::own;
use crate::devtools::stage::{OsStage, StageConfig};

/// The package's extension.
pub(super) const DEB: &str = "deb";
/// The folder of the control files, the fields' and the two scripts', which run as the administrator.
const CONTROL: &str = "DEBIAN";
const FIELDS: &str = "control";
const SCRIPTS: [&str; 2] = ["postinst", "postrm"];

/// Each language's texts for software centres.
type Texts = BTreeMap<String, Text>;

/// One language's texts for software centres.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    /// The one-line summary.
    summary: String,
    /// The description's paragraphs.
    description: Vec<String>,
}

pub(super) use self::control::{oldest, size};

/// What the package is made from, all read before.
struct Parts<'a> {
    /// The workspace's root.
    root: &'a Path,
    stage: &'a StageConfig,
    config: &'a DistConfig,
    facts: &'a Facts,
    licence: &'a Licence,
    /// The stage folder, and each of its files by its path in it.
    folder: &'a Path,
    files: &'a [PathBuf],
    /// The day of the commit it is made from, as `YYYY-MM-DD`.
    date: &'a str,
}

impl Parts<'_> {
    /// The package's own table.
    fn linux(&self) -> &Linux {
        &self.config.linux
    }

    /// Linux's stage table.
    fn os(&self) -> &OsStage {
        &self.stage.linux
    }

    /// The path from the system's root of `rel` in the stage's folder.
    fn placed(&self, rel: &str) -> String {
        format!("{}/{rel}", self.linux().root)
    }
}

/// The whole package.
#[derive(Debug)]
struct Package {
    items: Vec<Item>,
    /// The package manager's own files.
    control: Vec<Item>,
}

/// Builds the package from the checked stage, and says where it is.
pub(super) fn run() -> Result<(), DistError> {
    let job = job::linux()?;
    let out = job.job.setup.path(&job.job.config.out_dir);
    let name = name(&job.job.config, &job.job.facts);
    own::begin(&out, std::iter::once(&name))?;
    std::fs::create_dir_all(&out)?;
    make(&job, &out.join(&name))?;
    job::tell(&out.join(name))
}

/// The package's file name.
pub(super) fn name(config: &DistConfig, facts: &Facts) -> PathBuf {
    let linux = &config.linux;
    ext(&linux.name(&named(&linux.deb, facts)), DEB)
}

/// Makes the package as the file `deb`.
pub(super) fn make(from: &LinuxJob, deb: &Path) -> Result<(), DistError> {
    let job = &from.job;
    let parts = Parts {
        root: &job.setup.root,
        stage: &job.stage,
        config: &job.config,
        facts: &job.facts,
        licence: &from.licence,
        folder: &job.folder,
        files: &from.files,
        date: &from.commit.date,
    };
    let package = package(&parts).map_err(DistError::Deb)?;
    build::build(&package, deb, &from.commit)
}

/// Everything the package made from `p` holds.
fn package(p: &Parts) -> Result<Package, String> {
    let texts: Texts =
        toml::from_str(&template(p.root, &p.linux().texts)?).map_err(|e| e.to_string())?;
    let app = App::read(&p.linux().command, &p.stage.app)?;
    let mut values = values(p, &texts, &app)?;
    let items = items::all(p, &app, &values)?;
    let size = control::size(&items).map_err(|e| e.to_string())?;
    values.insert("size", size.to_string());
    let one = |name: &str, what: fn(String) -> What| {
        let from = format!("{}/{name}", p.linux().control);
        let text = fill(&template(p.root, &from)?, &values)?;
        let at = format!("{CONTROL}/{name}");
        Ok::<_, String>(Item {
            at,
            what: what(text),
        })
    };
    let mut control = vec![one(FIELDS, What::Text)?];
    for name in SCRIPTS {
        control.push(one(name, What::Script)?);
    }
    Ok(Package { items, control })
}

/// The value of each name the templates hold, but the installed size, which only the whole package tells.
fn values(p: &Parts, texts: &Texts, app: &App) -> Result<Values, String> {
    let (l, f) = (p.linux(), p.facts);
    let first = p.config.languages.first().ok_or("no language")?;
    let first = texts.get(first).ok_or(format!("no texts in {first}"))?;
    let parent = l.root.rsplit_once('/').map_or("", |(parent, _)| parent);
    let mut values = Values::from([
        ("package", p.stage.app.clone()),
        ("version", f.version.debian()),
        ("arch", l.arch.clone()),
        ("maker", f.maker.clone()),
        ("mail", l.mail.clone()),
        ("depends", control::depends(p.os(), &l.oldest)?),
        ("website", f.website.clone()),
        ("summary", first.summary.clone()),
        ("description", control::long(&first.description)),
        ("product", f.product.clone()),
        ("repository", f.repository.clone()),
        ("notices", format!("/{}", p.placed(&items::notices(p)))),
        ("licence", p.licence.text.trim_end().to_owned()),
        ("root", format!("/{}", l.root)),
        ("parent", format!("/{parent}")),
        ("apply", app.apply.clone()),
        ("control", l.udev.clone()),
        ("unrule", app.unrule(p.root, &l.udev, &f.product)?),
        ("ends", ends(p.root)?),
        ("gone", app.gone.clone()),
    ]);
    values.extend(metainfo::values(p, texts)?);
    Ok(values)
}

#[cfg(test)]
pub(super) mod tests;
