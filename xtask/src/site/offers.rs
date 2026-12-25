//! What the page offers: a release's files, the one command and the agreement in each language, and the parts of the page
//! that wait until their switch is on. All but the parts comes from the packages' own tables.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::address::SCHEME;
use super::facts::Project;
use crate::dist::{self, DistConfig, Download};

/// What stands in a part's words for winget's name of the app, and for the project's owner.
const ID: &str = "{id}";
const OWNER: &str = "{owner}";

/// A part of the page that shows only while its switch is on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Part {
    pub on: bool,
    /// The command or the address it gives, which is a fact by the part's name.
    pub gives: String,
}

/// What the page offers.
#[derive(Debug, Clone)]
pub(super) struct Offers {
    pub files: Vec<Download>,
    /// Each language's command, and the page of its agreement.
    pub commands: BTreeMap<String, String>,
    pub agreements: BTreeMap<String, String>,
    pub parts: BTreeMap<String, Part>,
}

impl Offers {
    /// Reads what the release of `project` gives, whose program is `app`, and the site's `parts`.
    pub(super) fn read(
        root: &Path,
        config: &DistConfig,
        parts: &BTreeMap<String, Part>,
        project: &Project,
        app: &str,
    ) -> Result<Self, String> {
        let p = project;
        let offers = Self {
            files: dist::downloads(config, &p.product, &p.version, &p.repository),
            commands: dist::commands(root, config, app, &p.website)?,
            agreements: dist::agreements(config, &p.repository, &p.version),
            parts: parts.clone(),
        };
        Ok(offers.filled(&dist::winget_id(root, config)?, &p.repository))
    }

    /// The same with winget's name `id` and the owner of the project at `repository` in the parts' words.
    pub(super) fn filled(mut self, id: &str, repository: &str) -> Self {
        let owner = repository.rsplit('/').nth(1).unwrap_or_default();
        for part in self.parts.values_mut() {
            part.gives = part.gives.replace(ID, id).replace(OWNER, owner);
        }
        self
    }

    /// The addresses the page may lead to for them: each file's, and those the parts give.
    pub(super) fn addresses(&self) -> (Vec<String>, Vec<String>) {
        let files = self.files.iter().map(|f| f.address.clone());
        let given = self.parts.values().map(|p| p.gives.clone());
        (
            files.collect(),
            given.filter(|g| g.starts_with(SCHEME)).collect(),
        )
    }
}

#[cfg(test)]
impl Part {
    /// A part that waits, and gives `gives`.
    pub(super) fn off(gives: &str) -> Self {
        Self {
            on: false,
            gives: gives.to_owned(),
        }
    }
}
