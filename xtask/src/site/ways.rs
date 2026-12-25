//! The page of the book that shows the way to each key, page and row of the app a text names, from `ways.toml`: the name
//! as a text writes it, without `app-`, and the page.

use std::collections::{BTreeMap, BTreeSet};

use super::faults::Faults;
use super::sources::File;

/// The table's file, under the sources' folder.
pub(super) const WAYS: &str = "ways.toml";

/// The pages by the names that lead to them.
#[derive(Debug, Default)]
pub(super) struct Ways {
    file: String,
    pages: BTreeMap<String, String>,
}

impl Ways {
    /// Reads the table `file`; a site without one has no ways.
    pub(super) fn read(file: &File, faults: &mut Faults) -> Self {
        let pages = toml::from_str(&file.body).unwrap_or_else(|e| {
            faults.add(&file.name, format!("did not read: {}", e.message()));
            BTreeMap::new()
        });
        Self {
            file: file.name.clone(),
            pages,
        }
    }

    /// The page that shows the way to `name`.
    pub(super) fn to(&self, name: &str) -> Result<&str, String> {
        let page = self.pages.get(name).map(String::as_str);
        page.ok_or_else(|| {
            format!("the app's {name} leads nowhere; site/{WAYS} names the page that shows it")
        })
    }

    /// Refuses each way that no text of the site `used`.
    pub(super) fn unused(&self, used: &BTreeSet<String>, faults: &mut Faults) {
        for name in self.pages.keys().filter(|n| !used.contains(*n)) {
            faults.add(&self.file, format!("{name} is named by no text"));
        }
    }
}
