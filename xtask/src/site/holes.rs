//! The places a template leaves open: `{{ text.id }}`, `{{ $fact }}`, `{{ @picture name }}`, and the shell's own
//! `{{ @each }}`, `{{ @end }}` and `{{ @pages }}`; `{{ @shot name text.id }}` is a picture of the app with its
//! description, `{{ @mark shot name }}` the place of a thing in it, `{{ @notices }}` what the makers of the page's parts
//! ask to be said, and `{{ @when part }}` starts what a page holds only while a switch is on, up to an `{{ @end }}`.

use super::ftl::is_id;

/// The marks around a place.
const OPEN: &str = "{{";
const CLOSE: &str = "}}";
/// What starts a fact's name and one of the builder's own words.
const FACT: char = '$';
const OWN: char = '@';
/// The builder's own words.
const PICTURE: &str = "picture";
const SHOT: &str = "shot";
const MARK: &str = "mark";
const EACH: &str = "each";
const WHEN: &str = "when";
const END: &str = "end";
const PAGES: &str = "pages";
const NOTICES: &str = "notices";

/// What fills one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Hole {
    /// A text, by its id.
    Text(String),
    /// A fact, by its name.
    Fact(String),
    /// A picture, by its name.
    Picture(String),
    /// A picture of the app, by its name and the text that describes it.
    Shot(String, String),
    /// Where a thing in such a picture lies, by the picture's name and its own.
    Mark(String, String),
    /// What follows up to `End` shows only while the switch of this name is on.
    When(String),
    /// The shell's part up to `End` is written once per language.
    Each,
    End,
    /// Every page, in the language around it.
    Pages,
    /// The notices of the page's parts by others.
    Notices,
}

impl Hole {
    fn shot((name, text): (&str, &str)) -> Self {
        Self::Shot(name.to_owned(), text.to_owned())
    }

    fn mark((name, mark): (&str, &str)) -> Self {
        Self::Mark(name.to_owned(), mark.to_owned())
    }
}

/// A part of a template's words, attribute or data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Part<'a> {
    Typed(&'a str),
    Hole(Hole),
}

/// The parts of `text`, or what is wrong with one of its places.
pub(super) fn split(text: &str) -> Result<Vec<Part<'_>>, String> {
    let mut parts = Vec::new();
    let mut rest = text;
    while let Some((typed, after)) = rest.split_once(OPEN) {
        let (inner, next) = after
            .split_once(CLOSE)
            .ok_or_else(|| format!("a {OPEN} has no {CLOSE}"))?;
        if !typed.is_empty() {
            parts.push(Part::Typed(typed));
        }
        parts.push(Part::Hole(hole(inner.trim())?));
        rest = next;
    }
    if !rest.is_empty() {
        parts.push(Part::Typed(rest));
    }
    Ok(parts)
}

/// The place whose marks hold `inner`.
fn hole(inner: &str) -> Result<Hole, String> {
    let unknown = || format!("{OPEN} {inner} {CLOSE} names no text, fact or picture");
    if let Some(name) = inner.strip_prefix(FACT) {
        return Ok(Hole::Fact(name.to_owned()));
    }
    let Some(own) = inner.strip_prefix(OWN) else {
        let id = is_id(inner).then(|| Hole::Text(inner.to_owned()));
        return id.ok_or_else(unknown);
    };
    match own.split_once(char::is_whitespace) {
        Some((WHEN, name)) => Ok(Hole::When(name.trim().to_owned())),
        Some((PICTURE, name)) => Ok(Hole::Picture(name.trim().to_owned())),
        Some((SHOT, both)) => both.split_once(' ').map(Hole::shot).ok_or_else(unknown),
        Some((MARK, both)) => both.split_once(' ').map(Hole::mark).ok_or_else(unknown),
        None if own == EACH => Ok(Hole::Each),
        None if own == END => Ok(Hole::End),
        None if own == PAGES => Ok(Hole::Pages),
        None if own == NOTICES => Ok(Hole::Notices),
        _ => Err(unknown()),
    }
}

/// The one place `words` hold, when nothing but space is around it.
pub(super) fn alone(words: &str) -> Option<Hole> {
    let inner = words.trim().strip_prefix(OPEN)?.strip_suffix(CLOSE)?;
    let one = !inner.contains(OPEN);
    one.then(|| hole(inner.trim()).ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_splits_into_what_is_typed_and_its_places() {
        let got = split("a{{ x.y }}-{{ $hold }}{{ @picture a/b.svg }}").unwrap();
        let want = vec![
            Part::Typed("a"),
            Part::Hole(Hole::Text("x.y".into())),
            Part::Typed("-"),
            Part::Hole(Hole::Fact("hold".into())),
            Part::Hole(Hole::Picture("a/b.svg".into())),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn a_place_that_names_nothing_or_never_ends_is_refused() {
        for bad in [
            "{{ x",
            "{{ }}",
            "{{ two words }}",
            "{{ @loop }}",
            "{{ x.y.z }}",
        ] {
            assert!(split(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_block_stands_alone_among_spaces() {
        assert_eq!(alone("\n  {{ @each }}\n"), Some(Hole::Each));
        assert_eq!(alone("{{ @end }} {{ @each }}"), None);
        assert_eq!(alone("{{ @when a }}{{ @end }}"), None);
        assert_eq!(alone("{{ @when a }}"), Some(Hole::When("a".into())));
        assert_eq!(alone("  "), None);
    }
}
