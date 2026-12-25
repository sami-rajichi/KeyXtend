//! Finds a text left behind in the first language: an Arabic one without an Arabic letter, or a longer one that equals
//! the first language's. A text made only of facts and names, which start with a dash, may be the same everywhere.

use kx_module_api::is_rtl;

use super::super::facts::LANGUAGE;
use super::super::faults::{self, Faults};
use super::super::ftl::TERM;
use super::super::ftl::part::{Part, visit};
use super::{Text, Texts};

/// From how many words a text that equals the first language's is taken for one left behind.
const WORDS: usize = 3;

/// The words of `text` itself, not those of the facts and texts it names.
fn own(text: &Text) -> String {
    let mut found = String::new();
    visit(&text.parts, &mut |part| {
        found.push(' ');
        if let Part::Words(words) | Part::Quoted(words) = part {
            found.push_str(words);
        }
    });
    found
}

/// Whether `words` hold a letter of a script read right to left.
fn has_rtl(words: &str) -> bool {
    words.chars().any(|c| is_rtl(c.encode_utf8(&mut [0; 4])))
}

/// Refuses each text of `all` that still speaks the first language.
pub(in super::super) fn behind(all: &[Texts], faults: &mut Faults) {
    let Some((first, others)) = all.split_first() else {
        return;
    };
    for texts in others {
        let rtl = texts.by_id.get(LANGUAGE).is_some_and(|t| has_rtl(&own(t)));
        for (id, text) in texts.by_id.iter().filter(|(id, _)| !id.starts_with(TERM)) {
            let words = own(text);
            let letters = |word: &&str| word.contains(char::is_alphabetic);
            let count = words.split_whitespace().filter(letters).count();
            let same = first.by_id.get(id).is_some_and(|t| t.parts == text.parts);
            let why = if rtl && count > 0 && !has_rtl(&words) {
                "holds no letter of its language"
            } else if same && count >= WORDS {
                "is the same as in the first language"
            } else {
                continue;
            };
            let at = faults::line(&texts.file, text.line);
            faults.add(at, format!("{id} {why}; a name goes in a text like -app"));
        }
    }
}
