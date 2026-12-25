//! The app's own texts, from every folder of its Fluent files. The site quotes each by its id, with a dash for the dot:
//! `key.rclick` is the fact `app-key-rclick`.

use std::collections::BTreeMap;
use std::path::Path;

use kx_module_api::HostOs;

use super::faults::Faults;
use super::ftl::TERM;
use super::ftl::fill::{Give, one_line};
use super::sources;
use super::texts::Texts;
use crate::devtools::DevError;
use crate::devtools::paths::{self, SEP, join_rel};

/// A Fluent file's extension.
const FTL: &str = "ftl";

/// The app's texts and the names the site quotes them by.
#[derive(Debug, Default)]
pub(super) struct App {
    texts: Vec<Texts>,
    /// The ids each name stands for, which should be one.
    ids: BTreeMap<String, Vec<String>>,
}

impl App {
    /// Reads each of `languages` from its files under `folder` in the workspace `root`.
    pub(super) fn read(
        root: &Path,
        folder: &str,
        languages: &[String],
        faults: &mut Faults,
    ) -> Result<Self, DevError> {
        let dir = join_rel(root.to_path_buf(), folder);
        let mut texts: Vec<Texts> = languages.iter().map(|l| Texts::new(l, false)).collect();
        for path in paths::files(&dir)? {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            let ftl = path.extension().is_some_and(|e| e == FTL);
            let Some(texts) = texts.iter_mut().find(|t| ftl && t.lang == stem) else {
                continue;
            };
            let name = format!("{folder}{SEP}{}", sources::slashed(&path));
            match sources::body(&dir.join(&path)) {
                Ok(body) => texts.add(&name, &body, faults),
                Err(why) => faults.add(name, why),
            }
        }
        let mut ids: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for id in texts.iter().take(1).flat_map(|t| t.by_id.keys()) {
            if !id.starts_with(TERM) {
                let name = id.replace('.', "-");
                ids.entry(name).or_default().push(id.clone());
            }
        }
        Ok(Self { texts, ids })
    }

    /// The app's texts in `lang`.
    pub(super) fn texts(&self, lang: &str) -> Result<&Texts, String> {
        let found = self.texts.iter().find(|t| t.lang == lang);
        found.ok_or_else(|| format!("the app has no texts in {lang}"))
    }

    /// The text quoted as `name`, in `lang` and on one line, with a value it needs by `fact`; a plain one that Windows
    /// has its own words for is refused, as few readers would find it in their app.
    pub(super) fn say(&self, lang: &str, name: &str, fact: Give) -> Result<String, String> {
        let id = match self.ids.get(name).map(Vec::as_slice) {
            Some([id]) => id,
            Some([a, b, ..]) => {
                return Err(format!("{name} names two texts of the app, {a} and {b}"));
            }
            _ => return Err(format!("no text of the app is named {name}")),
        };
        let own = HostOs::Windows.own(id);
        if self.texts.iter().any(|t| t.by_id.contains_key(&own)) {
            return Err(format!(
                "the app's {id} is {own} on Windows; name that one, with a dash for each dot"
            ));
        }
        let needs = |fact: &str| format!("the app's {id} needs ${fact}, which no fact here gives");
        let given = |name: &str| fact(name).map_err(|_| needs(name));
        let words = self.texts(lang)?.words(id, &given)?;
        Ok(one_line(&words))
    }
}
