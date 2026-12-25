//! One language's texts by their ids, read from its Fluent files.

use std::collections::{BTreeMap, BTreeSet};

use super::faults::{self, Faults};
use super::ftl;
use super::ftl::fill::{self, Bit, Give};
use super::ftl::marks::nested;
use super::ftl::part::Part;

/// One text and the line it stands on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Text {
    pub line: usize,
    pub parts: Vec<Part>,
}

/// One language's texts.
#[derive(Debug, Clone, Default)]
pub(super) struct Texts {
    pub lang: String,
    /// The file they stand in; of several, the last one.
    pub file: String,
    pub by_id: BTreeMap<String, Text>,
    /// A line did not read, which is told; what is missing then is not told again.
    pub broken: bool,
    /// The messages and terms read so far.
    owners: BTreeSet<String>,
    /// They are the site's own, which may hold marks; the app's words are plain.
    marks: bool,
}

impl Texts {
    /// The site's texts of `lang`, or the app's, before any file.
    pub(super) fn new(lang: &str, site: bool) -> Self {
        Self {
            lang: lang.to_owned(),
            marks: site,
            ..Self::default()
        }
    }

    /// Adds the texts of `file`, whose content is `body`.
    pub(super) fn add(&mut self, file: &str, body: &str, faults: &mut Faults) {
        file.clone_into(&mut self.file);
        for entry in ftl::read(body, self.marks) {
            let entry = match entry {
                Ok(entry) => entry,
                Err((line, why)) => {
                    faults.add(faults::line(file, line), why);
                    self.broken = true;
                    continue;
                }
            };
            let (id, line, parts) = (entry.id, entry.line, entry.parts);
            // Fluent keeps only the first of two messages with one id, whatever names stand under each.
            let again = entry.first && !self.owners.insert(ftl::owner(&id).to_owned());
            if again || self.by_id.contains_key(&id) {
                faults.add(faults::line(file, line), format!("{id} is written twice"));
            } else {
                self.by_id.insert(id, Text { line, parts });
            }
        }
    }

    /// The text `id` with its facts by `fact`; no mark in it may hold another, also from a text it names.
    pub(super) fn say(&self, id: &str, fact: Give) -> Result<Vec<Bit>, String> {
        let bits = self.say_in(id, fact, 0)?;
        let mut open = false;
        for bit in &bits {
            match bit {
                Bit::Open(_) if open => return Err(nested()),
                Bit::Open(_) => open = true,
                Bit::Close(_) => open = false,
                Bit::Words(_) | Bit::Name(..) => {}
            }
        }
        Ok(bits)
    }

    /// The text `id` as plain words; one with a mark is refused.
    pub(super) fn words(&self, id: &str, fact: Give) -> Result<String, String> {
        let bits = self.say(id, fact)?;
        fill::plain(&bits).ok_or_else(|| format!("{id} has a mark, and only words stand here"))
    }

    /// The text `id`, named by `depth` other texts, each inside the next.
    fn say_in(&self, id: &str, fact: Give, depth: usize) -> Result<Vec<Bit>, String> {
        if depth > self.by_id.len() {
            return Err(format!("{id} names itself"));
        }
        let text = self.by_id.get(id);
        let text = text.ok_or_else(|| format!("no text is named {id}"))?;
        let named = |id: &str| self.say_in(id, fact, depth + 1);
        fill::write(&text.parts, &self.lang, fact, &named)
    }
}

pub(super) mod check;
pub(super) mod left;

#[cfg(test)]
mod tests {
    use super::super::ftl::fill::Fact;
    use super::*;

    /// The texts of `body`, which must read.
    fn texts(body: &str) -> Texts {
        let (mut texts, mut faults) = (Texts::new("en", true), Faults::default());
        texts.add("en.ftl", body, &mut faults);
        faults.or(texts).unwrap()
    }

    #[test]
    fn a_text_takes_its_facts_and_the_texts_it_names() {
        let all = texts("-app = K\na =\n    .b = { -app } { $n }\nc = [{ a.b }]\n");
        let fact = |n: &str| Ok(Fact::Words(format!("[{n}]")));
        assert_eq!(all.words("c", &fact).unwrap(), "[K [n]]");
        assert!(all.say("a", &fact).is_err());
    }

    #[test]
    fn a_text_that_names_itself_ends_in_an_error() {
        let all = texts("a = { b }\nb = { a }\n");
        let none = |_: &str| Err(String::new());
        assert!(all.say("a", &none).unwrap_err().contains("names itself"));
    }

    #[test]
    fn a_mark_in_a_text_named_inside_a_mark_is_refused() {
        let all = texts("a = <b>B</b>\nb = <key>{ a }</key>\nc = <b>C</b> { a }\n");
        let none = |_: &str| Err(String::new());
        assert_eq!(all.say("b", &none).unwrap_err(), nested());
        assert_eq!(all.say("c", &none).unwrap().len(), 7);
        assert!(all.words("c", &none).unwrap_err().contains("has a mark"));
    }
}
