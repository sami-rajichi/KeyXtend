//! The modules a system offers: each platform adapter holds a `ships.toml` that lists them, and only modules its
//! owner tested by hand there join it (P15). The app's build features still apply on top. It also names the settings
//! rows that do nothing there, which Settings leaves out.

use kx_module_api::ModuleId;
use serde::Deserialize;
use std::collections::BTreeSet;
use thiserror::Error;

/// The layouts module, essential: every table lists it.
pub const LAYOUTS: ModuleId = ModuleId::new("layouts");
/// The keyboard module, essential: every table lists it.
pub const KEYBOARD: ModuleId = ModuleId::new("keyboard");
/// The modules the app cannot run without, which every table must list.
pub const CORE: [ModuleId; 2] = [LAYOUTS, KEYBOARD];
/// The clipboard history, whose folder the boot makes only where it ships.
pub const CLIPBOARD: ModuleId = ModuleId::new("clipboard");
/// The new-version look, which some copies leave out (ADR-0111).
pub const NEWS: ModuleId = ModuleId::new("news");
/// Snip, whose folder the boot makes only where it ships.
pub const SNIP: ModuleId = ModuleId::new("snip");

/// Every module the app knows, in the order it adds them; a table naming any other is refused.
pub const MODULES: [ModuleId; 12] = [
    LAYOUTS,
    KEYBOARD,
    ModuleId::new("mouse"),
    ModuleId::new("scroll"),
    ModuleId::new("power"),
    NEWS,
    ModuleId::new("predict"),
    CLIPBOARD,
    ModuleId::new("vault"),
    ModuleId::new("selection"),
    ModuleId::new("voice"),
    SNIP,
];

/// Why a ships table was refused; the id it names is ours, from a compiled-in table.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ShipsError {
    /// The text is no table of the expected shape.
    #[error("the ships table does not parse")]
    Parse,
    /// It names a module the app does not know.
    #[error("the ships table names an unknown module: {0}")]
    Unknown(String),
    /// It names a module twice.
    #[error("the ships table names a module twice: {0}")]
    Twice(String),
    /// It leaves out a module of the essential core.
    #[error("the ships table leaves out an essential module: {0}")]
    NoCore(String),
    /// A row to hide names no module the table offers, or no key.
    #[error("the ships table hides a row that names no offered module and key: {0}")]
    NoRow(String),
    /// It hides a row twice.
    #[error("the ships table hides a row twice: {0}")]
    RowTwice(String),
}

/// The table as written: the module ids, one each, and the settings rows to hide, each as `module.key`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    modules: Vec<String>,
    #[serde(default)]
    hides: Vec<String>,
}

/// The modules a system offers, each one the app knows, and their settings rows that do nothing there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ships {
    ids: BTreeSet<ModuleId>,
    hides: BTreeSet<(ModuleId, String)>,
}

impl Ships {
    /// The table `text` lists.
    ///
    /// # Errors
    /// `Parse` for text of another shape, `Unknown` for an id outside `MODULES`, `Twice` for an id listed twice,
    /// `NoCore` when it leaves out a module of `CORE`, and `NoRow` or `RowTwice` for a row it cannot hide.
    pub fn parse(text: &str) -> Result<Self, ShipsError> {
        let table: Table = toml::from_str(text).map_err(|_| ShipsError::Parse)?;
        let mut ids = BTreeSet::new();
        for name in table.modules {
            let known = MODULES.iter().find(|id| id.as_str() == name);
            let id = *known.ok_or_else(|| ShipsError::Unknown(name.clone()))?;
            if !ids.insert(id) {
                return Err(ShipsError::Twice(name));
            }
        }
        if let Some(id) = CORE.iter().find(|id| !ids.contains(id)) {
            return Err(ShipsError::NoCore(id.as_str().to_owned()));
        }
        let hides = hidden(&ids, table.hides)?;
        Ok(Self { ids, hides })
    }

    /// Every module the app knows, with no row hidden.
    #[must_use]
    pub fn every() -> Self {
        Self {
            ids: MODULES.into_iter().collect(),
            hides: BTreeSet::new(),
        }
    }

    /// The same table without module `id` and its hidden rows, for a copy that leaves it out; the core stays.
    #[must_use]
    pub fn without(mut self, id: ModuleId) -> Self {
        if !CORE.contains(&id) {
            self.ids.remove(&id);
            self.hides.retain(|(of, _)| *of != id);
        }
        self
    }

    /// True when the system offers module `id`.
    #[must_use]
    pub fn offers(&self, id: ModuleId) -> bool {
        self.ids.contains(&id)
    }

    /// The settings rows that do nothing on the system, each as its module and key.
    pub fn hides(&self) -> impl Iterator<Item = (ModuleId, &str)> {
        self.hides.iter().map(|(id, key)| (*id, key.as_str()))
    }
}

/// `rows` split into module and key, each module one of `ids`.
fn hidden(
    ids: &BTreeSet<ModuleId>,
    rows: Vec<String>,
) -> Result<BTreeSet<(ModuleId, String)>, ShipsError> {
    let mut hides = BTreeSet::new();
    for row in rows {
        let named = row.split_once('.').filter(|(_, key)| !key.is_empty());
        let split = named.and_then(|(module, key)| {
            let id = ids.iter().find(|id| id.as_str() == module)?;
            Some((*id, key.to_owned()))
        });
        let Some(split) = split else {
            return Err(ShipsError::NoRow(row));
        };
        if !hides.insert(split) {
            return Err(ShipsError::RowTwice(row));
        }
    }
    Ok(hides)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table listing `ids`.
    fn table(ids: &[&str]) -> String {
        let quoted: Vec<String> = ids.iter().map(|id| format!("{id:?}")).collect();
        format!("modules = [{}]", quoted.join(", "))
    }

    #[test]
    fn a_table_offers_only_the_modules_it_lists() {
        let ships = Ships::parse(&table(&["layouts", "keyboard"])).unwrap();
        assert!(ships.offers(MODULES[0]) && ships.offers(MODULES[1]));
        let rest = &MODULES[2..];
        assert!(rest.iter().all(|&id| !ships.offers(id)), "{ships:?}");
    }

    #[test]
    fn an_unknown_module_is_refused() {
        let got = Ships::parse(&table(&["keyboard", "teleport"]));
        assert_eq!(got, Err(ShipsError::Unknown("teleport".to_owned())));
    }

    #[test]
    fn a_module_listed_twice_is_refused() {
        let got = Ships::parse(&table(&["keyboard", "keyboard"]));
        assert_eq!(got, Err(ShipsError::Twice("keyboard".to_owned())));
    }

    #[test]
    fn a_table_without_the_essential_core_is_refused() {
        for (ids, missing) in [
            (&["keyboard"][..], "layouts"),
            (&["layouts", "mouse"][..], "keyboard"),
        ] {
            let got = Ships::parse(&table(ids));
            assert_eq!(got, Err(ShipsError::NoCore(missing.to_owned())), "{ids:?}");
        }
    }

    #[test]
    fn text_of_another_shape_is_refused() {
        for text in [
            "modules = \"keyboard\"",
            "offered = []",
            "modules = [1]",
            "[",
        ] {
            assert_eq!(Ships::parse(text), Err(ShipsError::Parse), "{text}");
        }
    }

    #[test]
    fn every_module_is_offered_and_the_list_names_each_once() {
        let every = Ships::every();
        assert!(MODULES.iter().all(|&id| every.offers(id)));
        let names: Vec<&str> = MODULES.iter().map(|id| id.as_str()).collect();
        assert_eq!(Ships::parse(&table(&names)), Ok(every));
    }

    /// The core's table hiding `rows`.
    fn hiding(rows: &str) -> Result<Ships, ShipsError> {
        Ships::parse(&format!(
            "{}\nhides = [{rows}]",
            table(&["layouts", "keyboard"])
        ))
    }

    #[test]
    fn a_table_hides_the_rows_it_names_and_no_other() {
        let ships = hiding(r#""keyboard.key_apps", "layouts.any_key""#).unwrap();
        let hidden: Vec<(ModuleId, &str)> = ships.hides().collect();
        assert_eq!(hidden, [(KEYBOARD, "key_apps"), (LAYOUTS, "any_key")]);
        let plain = Ships::parse(&table(&["layouts", "keyboard"])).unwrap();
        assert_eq!(plain.hides().count(), 0);
        assert_eq!(Ships::every().hides().count(), 0);
    }

    #[test]
    fn a_row_that_names_no_offered_module_and_key_is_refused() {
        for row in [
            "key_apps",
            "keyboard.",
            ".key_apps",
            "mouse.hold_ms",
            "ui.tips",
            "",
        ] {
            let got = hiding(&format!("{row:?}"));
            assert_eq!(got, Err(ShipsError::NoRow(row.to_owned())), "{row}");
        }
    }

    #[test]
    fn a_row_hidden_twice_is_refused() {
        let got = hiding(r#""keyboard.key_apps", "keyboard.key_apps""#);
        assert_eq!(
            got,
            Err(ShipsError::RowTwice("keyboard.key_apps".to_owned()))
        );
    }

    #[test]
    fn a_copy_may_leave_out_a_module_but_never_the_core() {
        let rows = "hides = [\"news.look\", \"keyboard.key_apps\"]";
        let text = format!("{}\n{rows}", table(&["layouts", "keyboard", "news"]));
        let left = Ships::parse(&text).unwrap().without(NEWS);
        assert!(!left.offers(NEWS) && left.offers(KEYBOARD));
        let hidden: Vec<(ModuleId, &str)> = left.hides().collect();
        assert_eq!(hidden, [(KEYBOARD, "key_apps")], "its rows go with it");
        assert_eq!(left.clone().without(KEYBOARD), left);
    }

    #[test]
    fn the_order_of_a_table_does_not_matter() {
        let one = Ships::parse(&table(&["layouts", "keyboard"]));
        assert_eq!(one, Ships::parse(&table(&["keyboard", "layouts"])));
    }
}
