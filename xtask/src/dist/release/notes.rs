//! The text beside a release's files, from its template and the tables: its first line is the release's title.

use super::super::config::DistConfig;
use super::super::facts::Facts;
use super::super::fill::{Values, fill};
use super::super::linux;
use super::super::script::agreements;
use super::downloads;
use crate::devtools::paths;

/// What parts a project's address into its host, its owner and its name.
const SLASH: char = '/';
/// How the first line, the title, starts.
const TITLE: &str = "# ";

/// The notes that `template` gives for the release of `facts`, or why it gives none.
pub(super) fn text(template: &str, config: &DistConfig, facts: &Facts) -> Result<String, String> {
    if !template.starts_with(TITLE) {
        return Err("the notes start with no title".into());
    }
    let version = &facts.version.text;
    let first = config.languages.first().ok_or("no language")?;
    let pages = agreements(config, &facts.repository, version);
    let agreement = pages.get(first).ok_or("no agreement")?;
    let mut values = Values::from([
        ("product", facts.product.clone()),
        ("version", version.clone()),
        ("tag", config.tag(version)),
        ("website", facts.website.clone()),
        ("repository", facts.repository.clone()),
        ("repo", owned(&facts.repository)),
        ("agreement", agreement.clone()),
        ("folder", paths::text(&linux::archive(config, facts))),
    ]);
    let files = downloads(config, &facts.product, version, &facts.repository);
    values.extend(files.into_iter().map(|d| (d.id, d.file)));
    fill(template, &values)
}

/// The owner and the name of the project at `address`, as GitHub's own tool takes them.
fn owned(address: &str) -> String {
    let mut parts: Vec<&str> = address.rsplitn(3, SLASH).take(2).collect();
    parts.reverse();
    parts.join(&SLASH.to_string())
}
