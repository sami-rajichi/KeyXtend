//! The notices of the parts inside Qt's files, from the lists (SPDX) Qt ships with its libraries: for each staged
//! library, every part it holds, with its licence, source and copyright.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

use super::LicenceError;
use super::table::QtRules;
use super::texts::Texts;

/// How a list says that a module holds a file, and that a thing needs another.
const CONTAINS: &str = "CONTAINS";
const NEEDS: &str = "DEPENDS_ON";
/// What a package's comment writes before its name in words.
const CALLED: &str = "Name: ";
/// The kinds of a part's outside names: a package's address, and its name in the list of known faults.
const PURL: &str = "purl";
const CPE: &str = "cpe23Type";
/// What an expression that offers a choice holds.
const CHOICE: &str = " OR ";

/// One of Qt's lists.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct List {
    packages: Vec<Package>,
    #[serde(default)]
    files: Vec<File>,
    relationships: Vec<Relation>,
    #[serde(default)]
    has_extracted_licensing_infos: Vec<Extracted>,
}

/// A module, a part or a system library in a list.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Package {
    #[serde(rename = "SPDXID")]
    id: String,
    name: String,
    #[serde(default)]
    version_info: String,
    #[serde(default)]
    license_concluded: String,
    #[serde(default)]
    copyright_text: String,
    #[serde(default)]
    download_location: String,
    #[serde(default)]
    comment: String,
    #[serde(default)]
    external_refs: Vec<Outside>,
}

/// A part's name outside the list.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Outside {
    reference_type: String,
    reference_locator: String,
}

/// A part inside Qt's files, as the list of parts tells it; what Qt's lists do not know is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Inside {
    /// Its own name in the lists, and its name in words.
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub licence: String,
    pub source: Option<String>,
    pub copyright: Option<String>,
    pub purl: Option<String>,
    pub cpe: Option<String>,
}

/// A file in a list.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    #[serde(rename = "SPDXID")]
    id: String,
    file_name: String,
}

/// How two things in a list belong together.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Relation {
    spdx_element_id: String,
    relationship_type: String,
    related_spdx_element: String,
}

/// A licence text a list carries itself.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Extracted {
    license_id: String,
    extracted_text: String,
}

/// Reads every list in Qt's folder `prefix`; one that does not read is refused, and so is a Qt without any.
pub(super) fn lists(prefix: &Path, rules: &QtRules) -> Result<Vec<List>, LicenceError> {
    let folder = prefix.join(&rules.lists);
    let refused = |why: String| {
        let part = format!("Qt ({})", folder.display());
        LicenceError::NoText { part, why }
    };
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(|e| refused(e.to_string()))? {
        let path = entry.map_err(|e| refused(e.to_string()))?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name.ends_with(&rules.ending) {
            let text = std::fs::read_to_string(&path).map_err(|e| refused(e.to_string()))?;
            let list = serde_json::from_str(&text);
            found.push(list.map_err(|e| refused(format!("{name}: {e}")))?);
        }
    }
    if found.is_empty() {
        return Err(refused(format!(
            "it holds no list ending in {}",
            rules.ending
        )));
    }
    Ok(found)
}

impl List {
    /// The parts by others, named by `marks`, that the file at `path` in Qt's folder holds, through every module and
    /// part it needs; none when the list does not name the file.
    fn inside(&self, path: &str, marks: &[String]) -> Option<BTreeMap<&str, &Package>> {
        // A Linux library's own name ends with its whole version.
        let named = format!("./{path}");
        let longer = format!("{named}.");
        let same = |f: &&File| f.file_name == named || f.file_name.starts_with(&longer);
        let file = self.files.iter().find(same)?;
        let ids = self.packages.iter().map(|p| (p.id.as_str(), p));
        let ids: BTreeMap<&str, &Package> = ids.collect();
        let mut left: Vec<&str> = self.related(CONTAINS, |r| r.related_spdx_element == file.id);
        let (mut seen, mut parts) = (BTreeSet::new(), BTreeMap::new());
        while let Some(id) = left.pop() {
            let Some(package) = ids.get(id).filter(|_| seen.insert(id)) else {
                continue;
            };
            if marks.iter().any(|m| package.name.contains(m.as_str())) {
                parts.insert(package.name.as_str(), *package);
            }
            let needs = self.relationships.iter();
            let needs = needs.filter(|r| r.spdx_element_id == id && r.relationship_type == NEEDS);
            left.extend(needs.map(|r| r.related_spdx_element.as_str()));
        }
        Some(parts)
    }

    /// What relates as `kind` to what `to` picks.
    fn related(&self, kind: &str, to: impl Fn(&Relation) -> bool) -> Vec<&str> {
        let all = self.relationships.iter();
        let found = all.filter(|r| r.relationship_type == kind && to(r));
        found.map(|r| r.spdx_element_id.as_str()).collect()
    }
}

/// The parts that the `files` hold, by their path in Qt's folder, each once and by name; a file no list names is refused.
fn found<'a>(
    lists: &'a [List],
    files: &[String],
    rules: &QtRules,
) -> Result<BTreeMap<&'a str, &'a Package>, LicenceError> {
    let mut parts = BTreeMap::new();
    for file in files {
        let found = lists.iter().find_map(|l| l.inside(file, &rules.marks));
        parts.extend(found.ok_or_else(|| LicenceError::NoText {
            part: file.clone(),
            why: "Qt's lists do not name it".to_string(),
        })?);
    }
    Ok(parts)
}

/// Those parts as the list of parts tells them.
pub(super) fn inside(
    lists: &[List],
    files: &[String],
    rules: &QtRules,
) -> Result<Vec<Inside>, LicenceError> {
    let parts = found(lists, files, rules)?.into_values();
    Ok(parts.map(|p| p.told(&rules.unknown)).collect())
}

/// The file of Qt's parts: those the `files` hold, by their path in Qt's folder, then the texts they need, from the
/// `lists` or by `standard`. A file no list names, a part without a licence and an expression `rules` lack are refused.
pub(super) fn write(
    lists: &[List],
    files: &[String],
    rules: &QtRules,
    standard: impl Fn(&str) -> Result<String, LicenceError>,
) -> Result<String, LicenceError> {
    let parts = found(lists, files, rules)?;
    let own = lists.iter().flat_map(|l| &l.has_extracted_licensing_infos);
    let own: BTreeMap<&str, &str> = own.map(|e| (&*e.license_id, &*e.extracted_text)).collect();
    let (mut file, mut texts) = (rules.intro.clone(), Texts::default());
    for part in parts.into_values() {
        let needs = rules.takes.get(&part.license_concluded);
        let needs = needs.ok_or_else(|| LicenceError::NoText {
            part: format!("{} in Qt", part.name),
            why: format!("{} is not in the table of notices", part.license_concluded),
        })?;
        file.push_str(&part.shown(needs, &rules.unknown));
        for id in needs {
            match own.get(id.as_str()) {
                Some(text) => texts.named(id, text),
                None => texts.named(id, &standard(id)?),
            }
        }
    }
    Ok(file + &texts.write())
}

impl Package {
    /// Its name in words, where its comment tells one.
    fn called(&self) -> &str {
        let mut lines = self.comment.lines();
        let called = lines.find_map(|l| l.trim().strip_prefix(CALLED));
        called.unwrap_or(&self.name)
    }

    /// This part as the list of parts tells it, without the `unknown` words.
    fn told(&self, unknown: &[String]) -> Inside {
        let known = |v: &str| is_known(v, unknown).then(|| v.to_owned());
        let named = |kind: &str| {
            let mut names = self.external_refs.iter();
            let name = names.find(|r| r.reference_type == kind);
            name.map(|r| r.reference_locator.clone())
        };
        Inside {
            id: self.name.clone(),
            name: self.called().to_owned(),
            version: known(&self.version_info),
            licence: self.license_concluded.clone(),
            source: known(&self.download_location),
            copyright: known(self.copyright_text.trim()),
            purl: named(PURL),
            cpe: named(CPE),
        }
    }

    /// This part as the file shows it, with the licences `taken`; `unknown` words are left out.
    fn shown(&self, taken: &[String], unknown: &[String]) -> String {
        let known = |v: &&str| is_known(v, unknown);
        let name = [self.called(), &self.version_info];
        let name: Vec<&str> = name.into_iter().filter(known).collect();
        let mut licence = format!("  Licence: {}", self.license_concluded);
        if self.license_concluded.contains(CHOICE) {
            licence = format!("{licence}; we take {}", taken.join(" and "));
        }
        let mut lines = vec![String::new(), name.join(" "), licence];
        let source = Some(self.download_location.as_str()).filter(known);
        lines.extend(source.map(|s| format!("  Source: {s}")));
        let rights = Some(self.copyright_text.as_str()).filter(known);
        let rights = rights.into_iter().flat_map(str::lines);
        lines.extend(rights.map(|line| format!("  {}", line.trim())));
        lines.join("\n") + "\n"
    }
}

/// True if `value` says something, and none of the `unknown` words.
fn is_known(value: &str, unknown: &[String]) -> bool {
    !value.is_empty() && !unknown.iter().any(|u| u == value)
}
