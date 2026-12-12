//! The find row (P13.5 design §5): All, This PC, then a chip for each service switched on, and the filter that narrows
//! a page's list, the Models page's rows or Compare's picks, to the chosen chip's rows whose name, maker or service
//! holds the search, folded.

use kx_module_api::ports::{ComparePick, FindRow, ModelChip, ModelRow, ServiceMark, ServiceName};
use kx_module_api::text::{fold_any, fold_any_into};
use kx_module_api::{Redacted, Zeroizing};

use super::Facts;
use crate::models::table;
use crate::panel::{Choice, Find, Key, Panel};

impl Panel {
    /// The chips the find row shows: All, This PC, then each service switched On that the Cloud page offers, in its
    /// order; none of those while cloud is off.
    pub(crate) fn chips(facts: &Facts<'_>) -> Vec<ModelChip> {
        let on = Self::services(facts).into_iter();
        let on = on.filter(|(_, mark)| *mark != ServiceMark::Off);
        let services = on.map(|(row, _)| ModelChip::Service(row.shown()));
        [ModelChip::All, ModelChip::Local]
            .into_iter()
            .chain(services)
            .collect()
    }
}

/// A row the find row narrows: its shown name and, for a cloud model, its service.
pub(crate) trait Findable {
    /// Its shown name.
    fn name(&self) -> &str;
    /// Its service; `None` for a model on this PC.
    fn service(&self) -> Option<&ServiceName>;
}

impl Findable for ModelRow {
    fn name(&self) -> &str {
        self.name.expose()
    }

    fn service(&self) -> Option<&ServiceName> {
        self.cloud.as_ref().map(|c| &c.service)
    }
}

impl Findable for ComparePick {
    fn name(&self) -> &str {
        self.name.expose()
    }

    fn service(&self) -> Option<&ServiceName> {
        self.service.as_ref()
    }
}

/// A page's list as its find row narrows it.
pub(crate) struct Found<T> {
    /// The rows kept, in order.
    pub(crate) list: Vec<(Key, T)>,
    /// The find row as it shows over them: its chips, the chosen one's place, the line, and whether nothing matched.
    pub(crate) row: FindRow,
    /// A search is typed: the line, folded and trimmed, is not empty.
    pub(crate) searched: bool,
}

/// `list` narrowed by `find`, with the find row as it shows over it.
pub(crate) fn found<T: Findable>(find: &Find, list: Vec<(Key, T)>, facts: &Facts<'_>) -> Found<T> {
    let chips = Panel::chips(facts);
    let at = find.place(&chips);
    let chosen = chips.get(at).cloned().unwrap_or(ModelChip::All);
    let query = query(find.text());
    let list = narrow(list, &chosen, &query);
    let searched = !query.is_empty();
    let row = FindRow {
        chips,
        chip: u8::try_from(at).unwrap_or_default(),
        text: Redacted::new(find.text().to_owned()),
        caret: Redacted::new(find.caret()),
        aimed: find.aimed(),
        none: searched && list.is_empty(),
    };
    Found {
        list,
        row,
        searched,
    }
}

/// The rows of `list` that `chip` shows and whose name, maker or service holds the folded search `query`, in their
/// order.
pub(crate) fn narrow<T: Findable>(
    list: Vec<(Key, T)>,
    chip: &ModelChip,
    query: &str,
) -> Vec<(Key, T)> {
    let keeps = |(key, row): &(Key, T)| {
        let service = row.service();
        on_chip(chip, key, service) && holds(key, row.name(), service, query)
    };
    list.into_iter().filter(keeps).collect()
}

/// True when `chip` shows the row of `key` from `service`: All every row, This PC the local ones, a service its own.
fn on_chip(chip: &ModelChip, key: &Key, service: Option<&ServiceName>) -> bool {
    match chip {
        ModelChip::All => true,
        ModelChip::Local => matches!(key, Key::Model(_)),
        ModelChip::Service(name) => service == Some(name),
    }
}

/// True when the folded `query` is empty or lies in the row's shown `name`, its maker or its `service`'s name, folded;
/// Custom is named by the ui alone, so its name is not searched.
fn holds(key: &Key, name: &str, service: Option<&ServiceName>, query: &str) -> bool {
    let service = match service {
        Some(ServiceName::Named(named)) => Some(named.as_str()),
        Some(ServiceName::Custom) | None => None,
    };
    let texts = [Some(name), maker(key), service];
    query.is_empty()
        || texts
            .into_iter()
            .flatten()
            .any(|t| fold_any(t).contains(query))
}

/// `text` folded once for search, without the blanks around it, as the clipboard's search reads its line; it is typed
/// text, so it is wiped once dropped, as the vault's search scratch is.
pub(crate) fn query(text: &str) -> Zeroizing<String> {
    let mut folded = Zeroizing::new(String::new());
    fold_any_into(text, &mut folded);
    let end = folded.trim_end().len();
    folded.truncate(end);
    let start = folded.len() - folded.trim_start().len();
    folded.drain(..start);
    folded
}

/// A local row's maker, its `credit` in the models table; none for an other file or a cloud model.
fn maker(key: &Key) -> Option<&'static str> {
    let Key::Model(Choice::Row(id)) = key else {
        return None;
    };
    table().ok()?.get(id).map(|row| row.credit.as_str())
}

#[cfg(test)]
pub(crate) mod tests;
