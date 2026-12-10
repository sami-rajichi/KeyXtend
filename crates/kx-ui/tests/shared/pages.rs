//! Every settings owner's page file, defaults and shipped lists in the workspace, read from disk, shared by the test
//! binaries that check the Settings window against the real pages.

use kx_module_api::page::{ChoiceSource, Page};
use kx_module_api::{Offer, Offered};
use std::path::Path;
use toml::{Table, Value};

/// The folder holding every crate, from this crate's folder.
const CRATES: &str = "..";
/// An owner's page file, beside its defaults.
const PAGE: &str = "settings-page.toml";
/// An owner's defaults.
const DEFAULTS: &str = "defaults.toml";
/// What a crate's folder name starts with before its owner's id, the longest first.
const PREFIXES: [&str; 2] = ["kx-mod-", "kx-"];
/// The lists an owner may ship beside its page, as the selection helper does: the source, its file, the table's list,
/// and each row's value field; each row's own name is `NAME`.
const LISTS: [(ChoiceSource, &str, &str, &str); 2] = [
    (ChoiceSource::Sites, "sites.toml", "sites", "id"),
    (ChoiceSource::Langs, "langs.toml", "langs", "code"),
];
/// A listed row's own name.
const NAME: &str = "name";

/// One settings owner: its id, its page, its defaults and the lists it offers.
pub struct Owner {
    /// The owner's id, from its crate's folder name.
    pub id: String,
    /// Its page file, parsed.
    pub page: Page,
    /// Its defaults.
    pub defaults: Table,
    /// The lists it ships, as its spec offers them.
    pub offers: Offered,
}

/// Every owner with a page file, by its crate's folder name.
pub fn owners() -> Vec<Owner> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join(CRATES);
    let dirs = std::fs::read_dir(crates).expect("the crates folder reads");
    let mut found: Vec<Owner> = dirs.flatten().filter_map(|d| owner(&d.path())).collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// The owner in crate folder `dir`, if it has a page file.
fn owner(dir: &Path) -> Option<Owner> {
    let text = std::fs::read_to_string(dir.join(PAGE)).ok()?;
    let page = Page::parse(&text).expect("a page file parses");
    let defaults = std::fs::read_to_string(dir.join(DEFAULTS)).expect("its defaults read");
    let name = dir.file_name()?.to_string_lossy().into_owned();
    let id = PREFIXES
        .iter()
        .find_map(|p| name.strip_prefix(p))
        .unwrap_or(&name);
    Some(Owner {
        id: id.to_owned(),
        page,
        defaults: toml::from_str(&defaults).expect("its defaults parse"),
        offers: offered(dir),
    })
}

/// The lists the owner in `dir` ships, each row by its value and own name.
fn offered(dir: &Path) -> Offered {
    let list = |(source, file, list, value): (ChoiceSource, &str, &str, &str)| {
        let Ok(text) = std::fs::read_to_string(dir.join(file)) else {
            return (source, Vec::new());
        };
        let table: Table = toml::from_str(&text).expect("a shipped list parses");
        let rows = table.get(list).and_then(Value::as_array).cloned();
        let offer = |row: &Value| {
            let text = |field: &str| row.get(field).and_then(Value::as_str).map(str::to_owned);
            Some(Offer {
                value: text(value)?,
                name: text(NAME)?,
            })
        };
        (
            source,
            rows.unwrap_or_default().iter().filter_map(offer).collect(),
        )
    };
    LISTS.into_iter().map(list).collect()
}
