//! What software centres (Ubuntu's App Center, KDE's Discover) say of the app: the `AppStream` file, its texts in every
//! language. The format: freedesktop.org/software/appstream/docs/chap-Metadata.html.

use super::{Parts, Text, Texts};
use crate::devtools::paths::SEP;
use crate::dist::fill::{Values, fill, template};
use crate::dist::job::DRAFT;
use crate::dist::script;

/// What each file of this kind ends with.
const ENDS: &str = ".metainfo.xml";
/// Each text's place in the file, for its reader's eye.
const SUMMARY_INDENT: &str = "  ";
const TEXT_INDENT: &str = "    ";

/// The name of the file of the app `id`.
pub(super) fn file(id: &str) -> String {
    format!("{id}{ENDS}")
}

/// The template's values that only this file takes.
pub(super) fn values(p: &Parts, texts: &Texts) -> Result<Values, String> {
    let (l, f, languages) = (p.linux(), p.facts, &p.config.languages);
    let first = languages.first().ok_or("no language")?;
    let agreement = script::agreement_page(f, p.config);
    let entry = p.os().desktop.as_ref().and_then(|d| d.files.first());
    let entry = entry.and_then(|e| e.rsplit(SEP).next());
    let summary = |t: &Text| vec![t.summary.clone()];
    Ok(Values::from([
        ("id", l.id(&f.product)),
        ("developer", l.developer.clone()),
        (
            "copyright",
            p.licence.copyright.trim_end_matches('.').to_owned(),
        ),
        ("agreement", format!("{agreement}{first}.{DRAFT}")),
        ("entry", entry.ok_or("no desktop file")?.to_owned()),
        ("problems", f.problems.clone()),
        ("release", f.version.text.clone()),
        ("date", p.date.to_owned()),
        (
            "summaries",
            tagged(texts, languages, "summary", SUMMARY_INDENT, summary)?,
        ),
        (
            "paragraphs",
            tagged(texts, languages, "p", TEXT_INDENT, |t| {
                t.description.clone()
            })?,
        ),
    ]))
}

/// The whole file, from `values`.
pub(super) fn text(p: &Parts, values: &Values) -> Result<String, String> {
    let texts = ["summaries", "paragraphs"];
    let plain = |(name, value): (&&'static str, &String)| {
        let value = if texts.contains(name) {
            value.clone()
        } else {
            escaped(value)
        };
        (*name, value)
    };
    let values: Values = values.iter().map(plain).collect();
    fill(&template(p.root, &p.linux().metainfo)?, &values)
}

/// The texts `pick` takes in each of `languages`, one `<tag>` line each; the first language is the file's own.
fn tagged(
    texts: &Texts,
    languages: &[String],
    tag: &str,
    indent: &str,
    pick: impl Fn(&Text) -> Vec<String>,
) -> Result<String, String> {
    let mut lines = Vec::new();
    for lang in languages {
        let text = texts.get(lang).ok_or(format!("no texts in {lang}"))?;
        let mark = if languages.first() == Some(lang) {
            String::new()
        } else {
            format!(" xml:lang=\"{lang}\"")
        };
        let line = |t: String| format!("{indent}<{tag}{mark}>{}</{tag}>", escaped(&t));
        lines.extend(pick(text).into_iter().map(line));
    }
    Ok(lines.join("\n"))
}

/// `text` with the characters XML keeps for itself written out.
pub(super) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
