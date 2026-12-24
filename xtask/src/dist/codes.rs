//! The helper's codes for the installer: every code of its table (`sign.toml`) and its own 1 and 101, each with a define
//! and the message the dist table's `reasons` gives it, which every language's texts must hold.

use std::collections::BTreeMap;
use std::path::Path;

use super::facts::sign;
use super::script::{ISL, LIST_SEP, PAIR_SEP};

/// The helper's table, read here for its codes' names.
const TABLE: &str = include_str!("../../../crates/kx-platform-windows/src/sign.toml");
/// The table's section of codes.
const CODES: &str = "codes";
/// What the helper ends with on its own, by name: it did not start, or Rust stopped it.
const OWN: [(&str, u8); 2] = [
    ("not_started", sign::NOT_STARTED),
    ("rust_stop", sign::RUST_STOP),
];
/// What starts each code's define, and what joins the words of a code's name.
const DEFINE: &str = "Code";
const WORDS: char = '_';
/// What follows a message's name on its line in a language's texts.
const SET: char = '=';

/// Every code by its name, the lowest first.
pub(super) fn all() -> Result<Vec<(String, u8)>, String> {
    let table: toml::Table = toml::from_str(TABLE).map_err(|e| e.to_string())?;
    let codes = table.get(CODES).and_then(toml::Value::as_table);
    let codes = codes.ok_or_else(|| "the helper's codes".to_owned())?;
    let one = |(name, value): (&String, &toml::Value)| {
        let code = value.as_integer().and_then(|c| u8::try_from(c).ok());
        code.map(|c| (name.clone(), c))
            .ok_or_else(|| format!("the helper's code {name}"))
    };
    let mut all = codes.iter().map(one).collect::<Result<Vec<_>, _>>()?;
    all.extend(OWN.map(|(name, code)| (name.to_owned(), code)));
    all.sort_by_key(|(_, code)| *code);
    Ok(all)
}

/// The define of the code `name`: `in_use` is `CodeInUse`.
pub(super) fn define(name: &str) -> String {
    let word = |w: &str| {
        let mut letters = w.chars();
        letters
            .next()
            .map_or_default(|first| first.to_uppercase().chain(letters).collect::<String>())
    };
    std::iter::once(DEFINE.to_owned())
        .chain(name.split(WORDS).map(word))
        .collect()
}

/// Each code but `done` with its message from `messages`, joined as `code:message`; refused when a code has no message
/// or a message names no code.
pub(super) fn reasons(
    codes: &[(String, u8)],
    done: u8,
    messages: &BTreeMap<String, String>,
) -> Result<String, String> {
    if let Some(stray) = messages
        .keys()
        .find(|k| !codes.iter().any(|(n, _)| n == *k))
    {
        return Err(format!("reasons names {stray}, which is no helper code"));
    }
    let pair = |(name, code): &(String, u8)| {
        let message = messages.get(name);
        message
            .map(|m| format!("{code}{PAIR_SEP}{m}"))
            .ok_or_else(|| format!("reasons lacks the helper code {name}"))
    };
    let codes = codes.iter().filter(|(_, code)| *code != done);
    let pairs = codes.map(pair).collect::<Result<Vec<_>, _>>()?;
    Ok(pairs.join(&LIST_SEP.to_string()))
}

/// Refuses a language whose texts in `dir` (`<language>.isl`) lack one of `messages`.
pub(super) fn check_texts<'a, I>(
    dir: &Path,
    languages: &[String],
    messages: &I,
) -> Result<(), String>
where
    I: Iterator<Item = &'a str> + Clone,
{
    for lang in languages {
        let file = dir.join(lang).with_extension(ISL);
        let body =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let has = |m: &str| {
            let line = |l: &str| l.strip_prefix(m).is_some_and(|rest| rest.starts_with(SET));
            body.lines().any(line)
        };
        if let Some(missing) = messages.clone().find(|m| !has(m)) {
            return Err(format!("the {lang} texts lack {missing}"));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
