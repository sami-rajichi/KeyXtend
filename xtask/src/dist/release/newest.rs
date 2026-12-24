//! The website's small file that names the newest version, which the app's daily look reads (ADR-0111).

use std::path::PathBuf;

use super::super::DistError;
use super::super::facts::Facts;
use super::super::job::Job;
use crate::devtools::{own, paths};
use crate::site;

/// The file's name and text for the release of `facts`; the app reads three plain numbers, so nothing else is written.
pub(super) fn file(facts: &Facts) -> Result<(PathBuf, String), String> {
    let version = &facts.version;
    if !version.plain() {
        return Err(format!("{} is no version people get", version.text));
    }
    let text = serde_json::json!({ "version": version.text });
    Ok((PathBuf::from(&facts.newest), format!("{text}\n")))
}

/// Writes the file beside the made website, and says where it is.
pub(super) fn write(job: &Job) -> Result<(), DistError> {
    let (name, text) = file(&job.facts).map_err(DistError::Release)?;
    let folder = job.setup.path(&site::load(&job.json)?.out_dir);
    own::add(&folder, std::iter::once(&name))?;
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join(&name), text)?;
    println!("{}", paths::text(&folder.join(name)));
    Ok(())
}
