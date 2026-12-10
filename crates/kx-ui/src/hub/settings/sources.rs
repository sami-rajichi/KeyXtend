//! Where a sourced choice row's values come from: the themes `kx-theme` ships, and the lists the row's owner offers
//! through the desk (ADR-0063), as the selection helper's sites. A source its owner offers nothing for shows its value
//! alone.

use kx_module_api::Offered;
use kx_module_api::page::{ChoiceSource, Choices, Control, Row};
use kx_theme::Themes;
use std::borrow::Cow;
use toml::Value;

/// The values `source` offers, an owner's list from `offered`; with none, `now` alone, so its row shows and keeps its
/// value.
#[must_use]
pub(super) fn choices(
    source: ChoiceSource,
    themes: &Themes,
    offered: &Offered,
    now: Option<&Value>,
) -> Vec<Value> {
    let listed: Vec<Value> = match source {
        ChoiceSource::Themes => themes
            .list
            .iter()
            .map(|t| Value::String(t.look.id.clone()))
            .collect(),
        ChoiceSource::Sites | ChoiceSource::Langs => offered
            .get(source)
            .iter()
            .map(|o| Value::String(o.value.clone()))
            .collect(),
    };
    if listed.is_empty() {
        return now.cloned().into_iter().collect();
    }
    listed
}

/// `row` with its source's values listed, so the page's helpers step, pick and check it as a listed choice.
#[must_use]
pub(super) fn listed<'a>(
    row: &'a Row,
    themes: &Themes,
    offered: &Offered,
    now: Option<&Value>,
) -> Cow<'a, Row> {
    let Control::Choice(Choices::From(source)) = &row.control else {
        return Cow::Borrowed(row);
    };
    let listed = Choices::Listed(choices(*source, themes, offered, now));
    Cow::Owned(Row {
        control: Control::Choice(listed),
        ..row.clone()
    })
}

/// The source of `row`'s choices, if they come from one.
#[must_use]
pub(super) const fn source(row: &Row) -> Option<ChoiceSource> {
    match &row.control {
        Control::Choice(Choices::From(source)) => Some(*source),
        _ => None,
    }
}
