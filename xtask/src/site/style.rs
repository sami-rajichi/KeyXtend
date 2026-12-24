//! The site's styles, joined into one: comments go where that is safe, each `url(…)` takes its picture or font as a data
//! address, and each colour of a theme that a style names is written before them all.

use std::collections::BTreeMap;

use super::colours;
use super::facts::COLOUR;
use super::faults::{self, Faults};
use super::pictures::Pictures;
use super::sources::{File, end_line};

/// A comment's marks, and what is left of one that alone parts two names.
const COMMENT: [&str; 2] = ["/*", "*/"];
const PARTING: &str = "/**/";
/// What takes a picture, what takes several, and what loads another style.
const URL: &str = "url(";
const SET: &str = "image-set(";
const IMPORT: &str = "@import";
/// What starts a CSS name of the page's own, and what reads one.
const OWN: &str = "--";
const READ: &str = "var(";
/// What would end the page's style, and what starts a place no style has.
const END: &str = "</style";
const PLACE: &str = "{{";

/// What the styles take from the project.
struct Taken<'a> {
    pictures: &'a mut Pictures,
    /// Each colour of a theme by its name in a style.
    colours: BTreeMap<String, String>,
}

/// The styles of `files`, in their order, after the colours of the themes they name.
pub(super) fn join(files: &[File], pictures: &mut Pictures, faults: &mut Faults) -> String {
    let colours = BTreeMap::new();
    let mut taken = Taken { pictures, colours };
    let mut out = String::new();
    for file in files {
        for (at, line) in file.body.lines().enumerate() {
            let small = line.to_lowercase();
            let bad = [
                (END, "this would end the page's style"),
                (IMPORT, "a style may not load another"),
                (PLACE, "a {{ is left over, as a style has no places"),
            ];
            for (_, why) in bad.iter().filter(|(bad, _)| small.contains(bad)) {
                faults.add(faults::line(&file.name, at + 1), *why);
            }
        }
        read(file, &mut out, &mut taken, faults);
        end_line(&mut out);
    }
    if taken.colours.is_empty() {
        return out;
    }
    let colours = taken.colours.iter().map(|(n, c)| format!("{n}:{c};"));
    format!(":root{{{}}}\n{out}", colours.collect::<String>())
}

/// Adds the style `file` to `out`, with its pictures in it and without its comments.
fn read(file: &File, out: &mut String, taken: &mut Taken, faults: &mut Faults) {
    let mut rest = file.body.as_str();
    while let Some(c) = rest.chars().next() {
        let read = file.body.len() - rest.len();
        let at = || {
            let line = 1 + file.body[..read].matches('\n').count();
            faults::line(&file.name, line)
        };
        let length = if rest.starts_with(COMMENT[0]) {
            comment(rest, out)
        } else if c == '"' || c == '\'' {
            string(rest, c).inspect(|&n| out.push_str(&rest[..n]))
        } else if is_url(rest, out) {
            url(rest).map(|(name, n)| {
                let found = taken.pictures.address(None, name, faults);
                let address = found.map_err(|why| faults.add(at(), why));
                out.extend(["url(\"", &address.unwrap_or_default(), "\")"]);
                n
            })
        } else {
            let found = plain(rest, c, out, taken);
            found.map_or_else(|why| faults.add(at(), why), |()| {});
            Some(c.len_utf8())
        };
        let Some(length) = length else {
            return faults.add(
                at(),
                "what starts here never ends, or a quote not on its line",
            );
        };
        rest = &rest[length..];
    }
}

/// Adds `c`, which `text` starts with outside any string, and takes the colour of a theme whose name starts there.
fn plain(text: &str, c: char, out: &mut String, taken: &mut Taken) -> Result<(), String> {
    let own = text.strip_prefix(OWN).filter(|_| !out.ends_with(is_name));
    let named = own.filter(|n| n.starts_with(COLOUR));
    let read = named.is_some() && out.trim_end().to_lowercase().ends_with(READ);
    out.push(c);
    if c == '\\' {
        return Err("a \\ may stand only inside quotes".to_owned());
    }
    if starts(text, SET) && !only_urls(text) {
        return Err("image-set takes only url(…)".to_owned());
    }
    if named.is_none() && own.is_some_and(|n| starts(n, COLOUR.trim_end_matches('-'))) {
        return Err(format!(
            "a colour of a theme is named {OWN}{COLOUR}…, in small letters"
        ));
    }
    if let Some(name) = named {
        if !read {
            return Err(format!(
                "the builder writes the {OWN}{COLOUR} colours; a style only reads one, in var(…)"
            ));
        }
        let name = name.split(|c| !is_name(c)).next().unwrap_or_default();
        let colour = colours::find(name)?;
        taken.colours.insert(format!("{OWN}{name}"), colour);
    }
    Ok(())
}

/// True for a character of a CSS name.
fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// Whether `text` starts with `what`, in any case.
fn starts(text: &str, what: &str) -> bool {
    let start = text.get(..what.len());
    start.is_some_and(|s| s.eq_ignore_ascii_case(what))
}

/// Whether the rule's value that `text` starts with quotes nothing outside a `url(…)`.
fn only_urls(text: &str) -> bool {
    let mut rest = text;
    while let Some(at) = rest.find(['"', '\'', ';', '}', 'u', 'U']) {
        rest = &rest[at..];
        if rest.starts_with(['"', '\'']) {
            return false;
        }
        if rest.starts_with([';', '}']) {
            return true;
        }
        let length = url(rest)
            .filter(|_| starts(rest, URL))
            .map_or(1, |(_, n)| n);
        rest = &rest[length..];
    }
    true
}

/// Drops the comment `text` starts with, or leaves an empty one where only it parts two names; gives its length.
fn comment(text: &str, out: &mut String) -> Option<usize> {
    let end = text[COMMENT[0].len()..].find(COMMENT[1])?;
    let length = COMMENT[0].len() + end + COMMENT[1].len();
    let spaced = |c: Option<char>| c.is_none_or(char::is_whitespace);
    if !spaced(out.chars().next_back()) && !spaced(text[length..].chars().next()) {
        out.push_str(PARTING);
    }
    Some(length)
}

/// The length of the string `text` starts with, which ends at the next `quote` without a `\` before it; `None` when its
/// line ends first, as a browser ends it there too.
fn string(text: &str, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '\n' | '\u{c}' => return None,
            _ if c == quote => return Some(at + c.len_utf8()),
            _ => {}
        }
    }
    None
}

/// Whether `text` starts with `url(` and not inside a longer name, as `out` ends before it.
fn is_url(text: &str, out: &str) -> bool {
    starts(text, URL) && !out.ends_with(|c: char| c.is_alphanumeric() || c == '-')
}

/// The name in the `url(…)` that `text` starts with, without quotes, and the whole length.
fn url(text: &str) -> Option<(&str, usize)> {
    let end = text.find(')')?;
    let name = text.get(URL.len()..end)?.trim().trim_matches(['"', '\'']);
    Some((name, end + 1))
}
