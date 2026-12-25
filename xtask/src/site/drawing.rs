//! Drawings (SVG): how a value of one is read, and the check of a drawing kept in a file, which may hold no more than one
//! in a page: no script, handler, address or words.

use std::collections::BTreeSet;

use super::faults::{self, Faults};
use super::html::{self, Attr, Piece};
use super::names::{self, Kind, Place, SVG};

/// What starts the name of a place in the page, and what wraps one in a drawing's value.
pub(super) const HERE: char = '#';
const URL: [&str; 2] = ["url(", ")"];
/// The marks a size, a colour, a path or a move may hold.
const MARKS: &str = "#.,-+%() \n\t";

/// The place in the page that `value` names, if any; a value that holds anything but numbers, names and marks is refused.
pub(super) fn value(value: &str) -> Result<Option<&str>, String> {
    if let Some(inner) = value.trim().strip_prefix(URL[0]) {
        let place = inner.strip_suffix(URL[1]);
        return place.ok_or_else(elsewhere).and_then(here).map(Some);
    }
    let fits = |c: char| c.is_ascii_alphanumeric() || MARKS.contains(c);
    if value.contains(URL[0]) || !value.chars().all(fits) {
        return Err(elsewhere());
    }
    Ok(None)
}

/// The id that `address`, written `#id`, names.
pub(super) fn here(address: &str) -> Result<&str, String> {
    let id = address.strip_prefix(HERE).filter(|id| !id.is_empty());
    id.ok_or_else(elsewhere)
}

/// Refuses an `id` of anything but letters, digits, `-` and `_`, as another mark could name a second address.
pub(super) fn id(id: &str) -> Result<(), String> {
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if id.is_empty() || !id.chars().all(fits) {
        return Err(format!(
            "“{id}” is no id, which holds only letters, digits, - and _"
        ));
    }
    Ok(())
}

/// Why any other address stops the build.
fn elsewhere() -> String {
    "a drawing names only a place in the same page, as #id or url(#id), sizes and colours"
        .to_owned()
}

/// The ids a file's elements give, and those others name, each with its place.
#[derive(Default)]
struct Ids {
    given: BTreeSet<String>,
    named: Vec<(String, String)>,
}

/// Refuses the drawing `body` of the file `name` unless it holds only a drawing.
pub(super) fn check(name: &str, body: &str, faults: &mut Faults) {
    let tokens = match html::read(body) {
        Ok(tokens) => tokens,
        Err((line, why)) => return faults.add(faults::line(name, line), why),
    };
    let mut ids = Ids::default();
    let mut root = false;
    for token in &tokens {
        let at = faults::line(name, token.line);
        match &token.piece {
            Piece::Open { name: element, .. } if !root && element != SVG => {
                return faults.add(at, "is no drawing, as it starts with no svg");
            }
            Piece::Open { name, attrs, .. } => {
                root = true;
                element(name, attrs, &at, &mut ids, faults);
            }
            Piece::Words(words) if !words.trim().is_empty() => {
                let words = words.trim();
                faults.add(
                    at,
                    format!("“{words}” is typed here; words stand in the texts"),
                );
            }
            Piece::Words(_) | Piece::Close(_) | Piece::Data(_) => {}
            Piece::Doctype => faults.add(at, "a drawing declares nothing"),
        }
    }
    for (id, at) in ids.named {
        if !ids.given.contains(&id) {
            faults.add(at, format!("no element has the id {id}"));
        }
    }
}

/// Reads the element `name` with `attrs` at `at` into `ids`, and refuses what a drawing may not hold.
fn element(name: &str, attrs: &[Attr], at: &str, ids: &mut Ids, faults: &mut Faults) {
    if !names::element(name, Place::Drawing) {
        return faults.add(at, format!("<{name}> may not stand in a drawing"));
    }
    for attr in attrs {
        if let Err(why) = attribute(name, attr, at, ids) {
            faults.add(at, why);
        }
    }
}

/// Reads the attribute `attr` of `element` at `at` into `ids`, or says why a drawing may not hold it.
fn attribute(element: &str, attr: &Attr, at: &str, ids: &mut Ids) -> Result<(), String> {
    let (name, raw) = (&attr.name, attr.value.as_deref().unwrap_or_default());
    let kind = names::kind(element, name, Place::Drawing, None);
    if let Some(mark) = raw.chars().find(|c| "{}<>&".contains(*c)) {
        return Err(format!("a {mark} is left over in “{raw}”"));
    }
    let named = match kind {
        Some(Kind::Drawing) => value(raw)?,
        Some(Kind::Place) => Some(here(raw)?),
        Some(Kind::Id) => {
            id(raw)?;
            if !ids.given.insert(raw.to_owned()) {
                return Err(format!("two elements have the id {raw}"));
            }
            None
        }
        Some(Kind::Plain) => None,
        _ => return Err(format!("{name} may not stand on <{element}> in a drawing")),
    };
    let named = named.map(|id| (id.to_owned(), at.to_owned()));
    ids.named.extend(named);
    Ok(())
}
