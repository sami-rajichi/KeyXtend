//! The languages held together: each has every text, with the same facts and marks in it, and every text is used.

use std::collections::BTreeSet;

use super::super::faults::{self, Faults};
use super::super::ftl::part::{Part, visit};
use super::{Text, Texts};

/// The names of the facts in `text`.
fn facts(text: &Text) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    visit(&text.parts, &mut |part| {
        if let Part::Fact(name) | Part::Choice { by: name, .. } = part {
            found.insert(name.as_str());
        }
    });
    found
}

/// The marks that start in the text `id` of `texts`, in a fixed order, as each language may place them its own way.
fn marks(texts: &Texts, id: &str) -> Vec<String> {
    let mut found = Vec::new();
    add_marks(texts, id, &mut Vec::new(), &mut found);
    found.sort_unstable();
    found
}

/// Adds the marks of the text `id` and of those it names to `found`; `around` are the texts that led here.
fn add_marks<'a>(
    texts: &'a Texts,
    id: &'a str,
    around: &mut Vec<&'a str>,
    found: &mut Vec<String>,
) {
    let Some(text) = texts.by_id.get(id).filter(|_| !around.contains(&id)) else {
        return;
    };
    around.push(id);
    visit(&text.parts, &mut |part| match part {
        Part::Open(mark) => found.push(mark.shown()),
        Part::Text(named) => add_marks(texts, named, around, found),
        _ => {}
    });
    around.pop();
}

/// Refuses a text one language lacks, one with a fact that it lacks in another, and one with other marks.
pub(in super::super) fn compare(all: &[Texts], faults: &mut Faults) {
    let ids: BTreeSet<&String> = all.iter().flat_map(|t| t.by_id.keys()).collect();
    // A text that did not read may have the marks another one seems to lack.
    let broken = all.iter().any(|t| t.broken);
    for id in ids {
        let found: Vec<(&Texts, Option<&Text>)> =
            all.iter().map(|t| (t, t.by_id.get(id))).collect();
        let every: BTreeSet<&str> = found
            .iter()
            .filter_map(|(_, t)| *t)
            .flat_map(facts)
            .collect();
        let marked = found.iter().find(|(_, t)| t.is_some());
        let marked = marked.map(|(texts, _)| marks(texts, id));
        for (texts, text) in found {
            let Some(text) = text else {
                if texts.broken {
                    continue;
                }
                faults.add(
                    &texts.file,
                    format!("{id} is missing, which another language has"),
                );
                continue;
            };
            let at = faults::line(&texts.file, text.line);
            for name in every.difference(&facts(text)) {
                let why = format!("{id} lacks {{ ${name} }}, which another language has");
                faults.add(&at, why);
            }
            if !broken && marked.as_ref().is_some_and(|m| *m != marks(texts, id)) {
                let why = format!("{id} has other marks than in another language");
                faults.add(at, why);
            }
        }
    }
}

/// Refuses each text that neither the page, by the ids `used`, nor a text it uses names.
pub(in super::super) fn unused(all: &[Texts], used: &BTreeSet<String>, faults: &mut Faults) {
    let mut todo: Vec<String> = used.iter().cloned().collect();
    let mut live = used.clone();
    while let Some(id) = todo.pop() {
        for text in all.iter().filter_map(|t| t.by_id.get(&id)) {
            visit(&text.parts, &mut |part| {
                if let Part::Text(named) = part
                    && live.insert(named.clone())
                {
                    todo.push(named.clone());
                }
            });
        }
    }
    let mut told = BTreeSet::new();
    for texts in all {
        for (id, text) in &texts.by_id {
            if !live.contains(id) && told.insert(id) {
                let at = faults::line(&texts.file, text.line);
                faults.add(at, format!("{id} is used nowhere"));
            }
        }
    }
}
