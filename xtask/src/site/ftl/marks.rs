//! The marks a text of the site may hold inside a sentence: `<b>…</b>`, `<key>…</key>` and `<a name="…">…</a>`. The
//! page writes each as an element; everything else that looks like markup is refused.

use super::is_name;
use super::part::Part;

/// The kinds of mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Strong,
    Key,
    Link,
}

/// Each kind with its name in a text and its element on the page.
const KINDS: [(Kind, &str, &str); 3] = [
    (Kind::Strong, "b", "strong"),
    (Kind::Key, "key", "kbd"),
    (Kind::Link, "a", "a"),
];
/// What stands before a link's own name.
const NAMED: &str = "a name=";
/// The most characters of an entity's name, as in `&nbsp;`.
const LONGEST: usize = 32;

/// A mark that starts: its kind, and a link's own name, by which the template gives its address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Mark {
    pub kind: Kind,
    pub name: String,
}

impl Kind {
    /// The element the page writes it as.
    pub(crate) fn element(self) -> &'static str {
        let found = KINDS.iter().find(|(kind, ..)| *kind == self);
        found.map_or("", |(_, _, element)| element)
    }

    /// Its name in a text.
    fn typed(self) -> &'static str {
        let found = KINDS.iter().find(|(kind, ..)| *kind == self);
        found.map_or("", |(_, typed, _)| typed)
    }

    /// The kind a text calls `typed`; a link stands with its own name instead.
    fn of(typed: &str) -> Option<Self> {
        let found = KINDS.iter().find(|(_, name, _)| *name == typed);
        found.map(|(kind, ..)| *kind)
    }
}

impl Mark {
    /// How the text writes it, for a comparison between languages.
    pub(crate) fn shown(&self) -> String {
        if self.name.is_empty() {
            return format!("<{}>", self.kind.typed());
        }
        format!("<{NAMED}\"{}\">", self.name)
    }
}

/// The typed `words` split at their marks.
pub(super) fn split(words: &str) -> Result<Vec<Part>, String> {
    let mut parts = Vec::new();
    let (mut from, mut at) = (0, 0);
    while let Some(step) = words[at..].find(['<', '&']) {
        at += step;
        let after = &words[at + 1..];
        if words[at..].starts_with('&') {
            entity(after)?;
            at += 1;
        } else if after.starts_with(|c: char| c.is_ascii_alphabetic() || "/!?".contains(c)) {
            let (inner, _) = after.split_once('>').ok_or("a mark never ends")?;
            if from < at {
                parts.push(Part::Words(words[from..at].to_owned()));
            }
            parts.push(mark(inner)?);
            at += inner.len() + "<>".len();
            from = at;
        } else {
            at += 1;
        }
    }
    if from < words.len() {
        parts.push(Part::Words(words[from..].to_owned()));
    }
    Ok(parts)
}

/// The mark written `<inner>`.
fn mark(inner: &str) -> Result<Part, String> {
    if let Some(kind) = inner.strip_prefix('/').and_then(Kind::of) {
        return Ok(Part::Close(kind));
    }
    let quoted = inner.strip_prefix(NAMED).and_then(|q| q.strip_prefix('"'));
    let (kind, name) = match quoted.and_then(|q| q.strip_suffix('"')) {
        Some(name) if is_name(name) => (Some(Kind::Link), name),
        _ => (Kind::of(inner).filter(|k| *k != Kind::Link), ""),
    };
    let kind = kind.ok_or_else(|| {
        format!("<{inner}> may not stand in a text; it takes <b>, <key> and <a name=\"…\">")
    })?;
    let name = name.to_owned();
    Ok(Part::Open(Mark { kind, name }))
}

/// Refuses the entity that `after`, which follows a `&`, may start: people would read it as typed.
fn entity(after: &str) -> Result<(), String> {
    let name = after.split(';').next().unwrap_or_default();
    let letters = name.strip_prefix('#').unwrap_or(name);
    let ends = after.len() > name.len() && letters.len() <= LONGEST;
    if ends && !letters.is_empty() && letters.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!(
            "&{name}; would be read as it is typed; write its character"
        ));
    }
    Ok(())
}

/// Refuses a mark inside another, one left open, and one that ends without its start.
pub(super) fn check(parts: &[Part]) -> Result<(), String> {
    check_in(parts, false)
}

/// Checks the marks of `parts`, which stand `inside` another mark or not.
fn check_in(parts: &[Part], inside: bool) -> Result<(), String> {
    let mut open: Option<Kind> = None;
    for part in parts {
        match part {
            Part::Open(_) if inside || open.is_some() => return Err(nested()),
            Part::Open(mark) => open = Some(mark.kind),
            Part::Close(kind) if open == Some(*kind) => open = None,
            Part::Close(kind) => return Err(format!("</{}> ends no mark", kind.typed())),
            Part::Choice { arms, .. } => {
                for arm in arms {
                    check_in(&arm.parts, inside || open.is_some())?;
                }
            }
            Part::Words(_) | Part::Quoted(_) | Part::Fact(_) | Part::Text(_) => {}
        }
    }
    match open {
        Some(kind) => Err(format!("<{}> is never closed", kind.typed())),
        None => Ok(()),
    }
}

/// Why a mark inside another stops the build.
pub(crate) fn nested() -> String {
    "a mark stands inside another".to_owned()
}
