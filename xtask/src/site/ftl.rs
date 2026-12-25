//! Reads Fluent files with the parser of the crate the app uses, and keeps of each text what `fill` writes as that crate
//! does. Whatever it would write otherwise is refused by its line, so no text reads one way here and another in Fluent.

mod escapes;
pub(super) mod fill;
pub(super) mod marks;
pub(super) mod part;
mod plural;

use fluent_syntax::ast;
use fluent_syntax::parser::parse_runtime;

use self::part::{Part, Reading};

/// What starts a term's id and what joins a name under an id to it.
pub(super) const TERM: char = '-';
const DOT: char = '.';

/// One text: its id, its line and its parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    pub id: String,
    pub line: usize,
    /// It is the first one of its message, which a language may write once.
    pub first: bool,
    pub parts: Vec<Part>,
}

/// The message or term that the text `id` belongs to.
pub(super) fn owner(id: &str) -> &str {
    id.split(DOT).next().unwrap_or(id)
}

/// Why a line does not read, with its number.
pub(super) type Broken = (usize, String);

/// Where each line of a file starts.
struct Lines<'a> {
    body: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(body: &'a str) -> Self {
        let ends = body.match_indices('\n').map(|(at, _)| at + 1);
        let starts = std::iter::once(0).chain(ends).collect();
        Self { body, starts }
    }

    /// The number of the line that holds byte `at`.
    fn at(&self, at: usize) -> usize {
        self.starts.partition_point(|&start| start <= at)
    }

    /// The number of the line `part` stands on, a piece of the file's own text.
    fn of(&self, part: &str) -> usize {
        let from = self.body.as_ptr().addr();
        self.at(part.as_ptr().addr().saturating_sub(from))
    }
}

/// The texts of the file `body`, and each line that does not read. With `marks`, a text may hold the site's own marks.
pub(super) fn read(body: &str, marks: bool) -> Vec<Result<Entry, Broken>> {
    let (body, cut) = escapes::mend(body);
    let lines = Lines::new(&body);
    let (file, errors) = match parse_runtime(&*body) {
        Ok(file) => (file, Vec::new()),
        Err((file, errors)) => (file, errors),
    };
    let errors = errors
        .into_iter()
        .map(|e| (e.pos.start, e.kind.to_string()));
    let broken = |(at, why)| Err((lines.at(at), format!("this does not read as Fluent: {why}")));
    let mut found: Vec<_> = cut.into_iter().chain(errors).map(broken).collect();
    for entry in file.body {
        let from = found.len();
        match entry {
            ast::Entry::Message(m) => {
                let name = m.id.name;
                if let Some(value) = &m.value {
                    found.push(text(&lines, name.to_owned(), name, value, marks));
                }
                for a in &m.attributes {
                    let id = format!("{name}{DOT}{}", a.id.name);
                    found.push(text(&lines, id, a.id.name, &a.value, marks));
                }
            }
            ast::Entry::Term(t) => {
                let id = format!("{TERM}{}", t.id.name);
                found.push(match t.attributes.first() {
                    Some(a) => Err((lines.of(a.id.name), format!("{id} takes no name under it"))),
                    None => text(&lines, id, t.id.name, &t.value, marks),
                });
            }
            // Comments are left out by this parser, and what does not read is told above.
            _ => {}
        }
        if let Some(Ok(first)) = found.get_mut(from) {
            first.first = true;
        }
    }
    found
}

/// The text `id`, whose name stands in the file at `name`.
fn text(
    lines: &Lines,
    id: String,
    name: &str,
    value: &ast::Pattern<&str>,
    marks: bool,
) -> Result<Entry, Broken> {
    let line = lines.of(name);
    let term = id.starts_with(TERM);
    let parts = part::read(value, Reading { marks, term });
    let parts = parts.and_then(|parts| marks::check(&parts).map(|()| parts));
    let first = false;
    match parts {
        Ok(parts) => Ok(Entry {
            id,
            line,
            first,
            parts,
        }),
        Err(why) => Err((line, format!("{id}: {why}"))),
    }
}

/// True for a Fluent name: a letter, then letters, digits, dashes and underscores.
pub(super) fn is_name(name: &str) -> bool {
    let rest = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(rest)
}

/// True for a text's id: a term's, or a name alone or with one name under it.
pub(super) fn is_id(id: &str) -> bool {
    if let Some(term) = id.strip_prefix(TERM) {
        return is_name(term);
    }
    let (message, under) = id.split_once(DOT).map_or((id, None), |(m, u)| (m, Some(u)));
    is_name(message) && under.is_none_or(is_name)
}

#[cfg(test)]
mod tests;
