//! Writes a text from its parts with the facts given, as the app's Fluent crate does; what it cannot match exactly is
//! an error.

use super::marks::{Kind, Mark};
use super::part::{Arm, Key, Part};
use super::plural::{self, form};

/// What a fact gives a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Fact {
    /// Words as they are.
    Words(String),
    /// The app's own name for one of its keys, pages or rows, as the app says it, and the name the site quotes it by.
    Name(String, String),
    /// The whole number a plural form is chosen by; `None` for a fraction.
    Number(Option<u128>),
}

/// A piece of a written text: words, still to be escaped, a name of the app's, or a mark that starts or ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Bit {
    Words(String),
    /// The app's own name for something, and the name the site quotes it by.
    Name(String, String),
    Open(Mark),
    Close(Kind),
}

/// Gives a fact by its name, or says why there is none.
pub(crate) type Give<'a> = &'a dyn Fn(&str) -> Result<Fact, String>;
/// Writes another text by its id.
type Named<'a> = &'a dyn Fn(&str) -> Result<Vec<Bit>, String>;

/// The bits `parts` make in `lang`, with each fact by `fact` and each other text by `text`.
pub(crate) fn write(
    parts: &[Part],
    lang: &str,
    fact: Give,
    text: Named,
) -> Result<Vec<Bit>, String> {
    let mut out = Vec::new();
    for part in parts {
        match part {
            Part::Words(words) | Part::Quoted(words) => out.push(Bit::Words(words.clone())),
            Part::Fact(name) => match fact(name)? {
                Fact::Words(words) => out.push(Bit::Words(words)),
                Fact::Name(words, name) => out.push(Bit::Name(words, name)),
                Fact::Number(Some(n)) => out.push(Bit::Words(n.to_string())),
                Fact::Number(None) => return Err(format!("${name} only chooses a form")),
            },
            Part::Text(id) => out.extend(text(id)?),
            Part::Choice { by, arms, other } => {
                let arm = chosen(lang, by, &fact(by)?, arms, *other)?;
                out.extend(write(arm, lang, fact, text)?);
            }
            Part::Open(mark) => out.push(Bit::Open(mark.clone())),
            Part::Close(kind) => out.push(Bit::Close(*kind)),
        }
    }
    Ok(out)
}

/// The parts of the line of `arms` that `value`, the fact called `by`, chooses in `lang`.
fn chosen<'a>(
    lang: &str,
    by: &str,
    value: &Fact,
    arms: &'a [Arm],
    other: usize,
) -> Result<&'a [Part], String> {
    let mut found = None;
    for arm in arms {
        let fits = match (&arm.key, value) {
            (Key::Word(word), Fact::Words(value) | Fact::Name(value, _)) => {
                if plural::is_form(word) {
                    let why = "is a plural word, which only a number takes, and this fact is words";
                    return Err(format!("[{word}] in the choice by ${by} {why}"));
                }
                word == value
            }
            (Key::Number(n), Fact::Words(_) | Fact::Name(..)) => {
                return Err(format!(
                    "[{n}] in the choice by ${by} chooses by a number, and this fact is words"
                ));
            }
            (Key::Word(word), Fact::Number(n)) => *word == form(lang, *n)?,
            (Key::Number(key), Fact::Number(n)) => {
                let whole = key.bytes().all(|b| b.is_ascii_digit());
                let key = key.parse::<u128>().ok().filter(|_| whole);
                let key = key.ok_or_else(|| format!("a line by ${by} has no whole number"))?;
                *n == Some(key)
            }
        };
        if fits && found.is_none() {
            found = Some(arm);
        }
    }
    let arm = found.or_else(|| arms.get(other));
    Ok(arm.map_or(&[], |arm| &arm.parts))
}

/// The words of `bits`, or `None` when they hold a mark.
pub(crate) fn plain(bits: &[Bit]) -> Option<String> {
    let words = bits.iter().map(|bit| match bit {
        Bit::Words(words) | Bit::Name(words, _) => Some(words.as_str()),
        Bit::Open(_) | Bit::Close(_) => None,
    });
    words.collect()
}

/// Every word of `bits`, as a person reads them without their marks.
pub(crate) fn read_out(bits: &[Bit]) -> String {
    let words = bits.iter().map(|bit| match bit {
        Bit::Words(words) | Bit::Name(words, _) => words.as_str(),
        Bit::Open(_) | Bit::Close(_) => "",
    });
    words.collect()
}

/// `text` with one space for each line end and the spaces around it, as a page shows it.
pub(crate) fn one_line(text: &str) -> String {
    let mut out = String::new();
    for (at, line) in text.split('\n').enumerate() {
        if at == 0 {
            out.push_str(line);
            continue;
        }
        out.truncate(out.trim_end_matches(' ').len());
        out.push(' ');
        out.push_str(line.trim_start_matches(' '));
    }
    out
}
