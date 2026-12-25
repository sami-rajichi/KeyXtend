//! The page model: parsing and its refusals, the check against an owner's defaults, liveness and the moves.

use super::*;
use toml::Table;

mod about;
mod check;
mod named;
mod names;
mod parse;
mod props;
mod shown;
mod styles;
mod walk;

/// `fields` as the one row of a page.
fn page_of(fields: &str) -> Result<Page, SettingsError> {
    Page::parse(&format!("[[rows]]\n{fields}"))
}

/// The one row `fields` describe; panics when they do not parse.
fn row(fields: &str) -> Row {
    let page = page_of(fields).unwrap();
    page.rows.into_iter().next().unwrap()
}

/// Why `fields` do not parse as a row; panics when they do.
fn refusal(fields: &str) -> String {
    match page_of(fields) {
        Err(SettingsError::Parse(why)) => why,
        other => panic!("parsed: {other:?}"),
    }
}

/// A row of `kind` keyed `a` in the Look section with `rest`.
fn kind_with(kind: &str, rest: &str) -> String {
    format!("key = \"a\"\nkind = \"{kind}\"\nsection = \"look\"\norder = 1\n{rest}")
}

/// `text` as a table of values.
fn table(text: &str) -> Table {
    text.parse().unwrap()
}
