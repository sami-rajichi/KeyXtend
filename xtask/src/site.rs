//! `cargo xtask site`: joins the website's sources in `site/` into one HTML file that needs no internet, in every
//! language the packages speak. Any fault in the sources stops it, and the last good file stays.

mod address;
mod app;
mod base64;
mod browse;
mod browser;
mod colours;
mod config;
mod drawing;
mod escape;
mod facts;
mod faults;
mod fill;
mod ftl;
mod holes;
mod html;
mod make;
mod names;
mod notices;
mod offers;
mod paper;
mod personal;
mod pictures;
mod png;
mod policy;
mod script;
mod settings;
mod shots;
mod sounds;
mod sources;
mod style;
#[cfg(test)]
mod tests;
mod texts;
mod ways;

use std::fmt;
use std::path::Path;

pub(crate) use self::browse::Job as Browse;
pub(crate) use self::config::SiteConfig;
use self::facts::Project;
use self::faults::Fault;
use self::make::Job;
use self::offers::Offers;
use self::shots::Need;
use crate::devtools::paths::{self, BYTES_PER_KB, join_rel};
use crate::devtools::{DevError, stage};
use crate::dist;
use crate::text::plural;
use crate::workspace::{self, LoadError};

/// The section name under `workspace.metadata`.
const SECTION: &str = "site";
/// What the made file's name ends with until it is whole.
const PART: &str = "part";

/// Why the page was not made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SiteError {
    /// The settings or a file did not read or write.
    Dev(DevError),
    /// A fact did not read; it says which.
    Fact(String),
    /// The sources were refused, for each of these.
    Refused(Vec<Fault>),
    /// The browser did not open the page, or the page is red.
    Browser(String),
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dev(e) => write!(f, "{e}"),
            Self::Fact(why) => write!(f, "a fact of the site did not read: {why}"),
            Self::Browser(why) => write!(f, "{why}"),
            Self::Refused(faults) => {
                for fault in faults {
                    writeln!(f, "{fault}")?;
                }
                let n = faults.len();
                write!(f, "site: {n} {}, nothing written", plural(n, "fault"))
            }
        }
    }
}

impl From<DevError> for SiteError {
    fn from(err: DevError) -> Self {
        Self::Dev(err)
    }
}

impl From<LoadError> for SiteError {
    fn from(err: LoadError) -> Self {
        Self::Dev(err.into())
    }
}

/// Loads and validates the site's settings from `cargo metadata` JSON.
pub(crate) fn load(json: &str) -> Result<SiteConfig, LoadError> {
    let (_, config): (_, SiteConfig) = workspace::root_and_section(json, SECTION)?;
    config.validate().map_err(workspace::config_error)?;
    Ok(config)
}

/// What `cargo xtask site` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Action {
    /// Makes the page to be published and writes it, so every picture must be a real one.
    Make,
    /// Only says whether it can be made, with pictures that still stand in for real ones.
    Check,
    /// Makes the test page and opens it for this, in the rooms whose names start with this.
    Browse(Browse, String),
}

/// Makes the page, checks that it can be made, or opens its test page in a browser.
pub(crate) fn run(action: &Action) -> Result<(), SiteError> {
    let json = workspace::metadata_json()?;
    let (root, config) = (workspace::root(&json)?, load(&json)?);
    let packages = dist::load(&json)?;
    let app = stage::load(&json)?.app;
    let project = Project::read(&json, &app).map_err(SiteError::Fact)?;
    let offers = Offers::read(&root, &packages, &config.parts, &project, &app);
    let job = Job {
        root: &root,
        config: &config,
        languages: &packages.languages,
        offers: offers.map_err(SiteError::Fact)?,
        project,
        tests: matches!(action, Action::Browse(..)),
        shots: match action {
            Action::Make => Need::Real,
            Action::Browse(Browse::StandIns, _) => Need::None,
            Action::Check | Action::Browse(..) => Need::Any,
        },
    };
    let warns = no_release(&job.project.version);
    let told = match action {
        Action::Make => put(job, &config.out_dir, &config.file)?,
        Action::Check => check(job)?,
        Action::Browse(what, only) => {
            let browser = &config.browser;
            println!("site: {}", put(job, &browser.dir, &browser.page)?);
            let dirs = [&browser.dir, &config.from].map(|d| join_rel(root.clone(), d));
            browse::run(*what, only, browser, (&dirs[0], &dirs[1])).map_err(SiteError::Browser)?
        }
    };
    println!("site: {told}");
    if let (Action::Make | Action::Check, Some(why)) = (action, warns) {
        println!("site: {why}");
    }
    Ok(())
}

/// What to know of a page whose `version` no release has.
fn no_release(version: &str) -> Option<String> {
    let why = dist::unreleased(version)?;
    Some(format!("its downloads are only to look at: {why}"))
}

/// The page of `job`, and how big it is.
fn made(job: Job) -> Result<(String, String), SiteError> {
    let limit = job.config.limit_mb;
    let page = make::page(job)?.map_err(SiteError::Refused)?;
    let bytes = u64::try_from(page.len()).unwrap_or(u64::MAX);
    let size = format!("{} KB of {limit} MB", bytes.div_ceil(BYTES_PER_KB));
    Ok((page, size))
}

/// Makes the page of `job` in memory only, and says how big it is.
fn check(job: Job) -> Result<String, SiteError> {
    let (_, size) = made(job)?;
    Ok(format!("in order, {size}"))
}

/// Makes the page of `job` and writes it as `file` in the folder `dir` of the project once it is whole; says where and
/// how big it is.
fn put(job: Job, dir: &str, file: &str) -> Result<String, SiteError> {
    let dir = join_rel(job.root.to_path_buf(), dir);
    let (page, size) = made(job)?;
    write(&dir, file, &page)?;
    Ok(format!("{} ({size})", paths::text(&dir.join(file))))
}

/// Writes `page` as `file` in `dir`, whole or not at all.
fn write(dir: &Path, file: &str, page: &str) -> Result<(), DevError> {
    std::fs::create_dir_all(dir)?;
    let (whole, part) = (dir.join(file), dir.join(format!("{file}.{PART}")));
    let done = std::fs::write(&part, page).and_then(|()| std::fs::rename(&part, &whole));
    done.map_err(|e| {
        // The half-made file is worth nothing, and the write's own error is the one to tell.
        let _ = std::fs::remove_file(&part);
        DevError::Io(format!("{}: {e}", paths::text(&whole)))
    })
}
