//! The script's sentences: one shell function for each language, which gives each sentence its name.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::dist::fill::{Values, fill};

/// What a language's function and a sentence's variable start with.
const FUNCTION: &str = "in_";
pub(super) const SENTENCE: &str = "t_";
/// What means something to the shell between double quotes, so no sentence holds one.
const SHELL: &str = "\"$`\\";
/// The one sentence that the website's line says, not the script, and what ends the quotes that line stands in.
const LINE: &str = "line";
const QUOTE: char = '\'';

/// Each language's sentences by their names.
type Texts = BTreeMap<String, BTreeMap<String, String>>;

/// The functions of the texts `text` for `languages`, with each value filled in; every language has every sentence.
pub(super) fn functions(
    text: &str,
    languages: &[String],
    values: &Values,
) -> Result<String, String> {
    let texts: Texts = toml::from_str(text).map_err(|e| e.to_string())?;
    let first = languages.first().and_then(|l| texts.get(l));
    let first = first.ok_or("no texts in the first language")?;
    if texts.len() != languages.len() {
        return Err(format!("the texts must be in exactly {languages:?}"));
    }
    let mut out = String::new();
    for lang in languages {
        let own = texts.get(lang).ok_or(format!("no texts in {lang}"))?;
        if !own.keys().eq(first.keys()) || !plain(lang) {
            return Err(format!("{lang} has other sentences than the first"));
        }
        // Writing to a String cannot fail.
        let _ = writeln!(out, "{FUNCTION}{lang}() {{");
        for (name, sentence) in own.iter().filter(|(n, _)| *n != LINE) {
            let said = sentence_of(name, sentence, values)?;
            let _ = writeln!(out, "    {SENTENCE}{name}=\"{said}\"");
        }
        out.push_str("}\n");
    }
    Ok(out)
}

/// What the website's line says in the language `lang` of the texts `text` when the script did not come.
pub(super) fn failed(text: &str, lang: &str) -> Result<String, String> {
    let texts: Texts = toml::from_str(text).map_err(|e| e.to_string())?;
    let sentence = texts.get(lang).and_then(|own| own.get(LINE));
    let sentence = sentence.ok_or(format!("no sentence {LINE} in {lang}"))?;
    if sentence.contains(QUOTE) {
        return Err(format!("the sentence {LINE} in {lang} ends the quotes"));
    }
    sentence_of(LINE, sentence, &Values::new())
}

/// The sentence `text` with its values, refused where the shell would read more than a sentence.
fn sentence_of(name: &str, text: &str, values: &Values) -> Result<String, String> {
    let said = fill(text, values)?;
    let bad = |c: char| c.is_control() || SHELL.contains(c);
    if !plain(name) || said.trim().is_empty() || said.contains(bad) {
        return Err(format!("the sentence {name} cannot stand in a script"));
    }
    Ok(said)
}

/// True for a word the shell takes as a name.
fn plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_')
}
