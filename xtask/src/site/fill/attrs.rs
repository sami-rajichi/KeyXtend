//! A tag's attributes, each value read by what its attribute is for.

use super::super::facts::APP;
use super::super::holes::{Hole, Part};
use super::super::html::Attr;
use super::super::names::{self, ALT, DECORATION, IMG, Kind, ROLE};
use super::super::{drawing, escape};
use super::Writer;
use super::tags::Tag;

/// Characters no typed value needs: a place left over, or one that would need a mark of its own.
const MARKS: [char; 5] = ['{', '}', '<', '>', '&'];

/// Whether `value` is a word only a machine reads: small letters, digits, dashes, dots and underscores.
pub(super) fn is_token(value: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "-._".contains(c);
    value.chars().all(plain)
}

/// Whether `typed` is a part of an address: a `&` parts its questions, and is no entity, which would be read twice.
fn is_address(typed: &str) -> bool {
    let entity = |after: &str| {
        let name = after.split_once(';').map(|(name, _)| name);
        name.is_some_and(|n| n.chars().all(|c| c.is_ascii_alphanumeric() || c == '#'))
    };
    !typed.split('&').skip(1).any(entity)
}

impl Writer<'_> {
    /// Writes the attribute `attr` of `tag`; only a picture marked as decoration needs no description.
    pub(super) fn attr(&mut self, at: &str, tag: &Tag, attr: &Attr) {
        let name = &attr.name;
        let Some(kind) = names::kind(tag.name, name, tag.place, tag.of("name")) else {
            let why = format!("{name} may not stand on <{}>", tag.name);
            return self.faults.add(at, why);
        };
        self.out.extend([" ", name]);
        let Some(raw) = &attr.value else {
            return match kind {
                Kind::Plain | Kind::Data => {}
                Kind::Words => self.no_words(at, name),
                Kind::Picture => self.no_picture(at),
                _ => self.faults.add(at, format!("{name} needs a value")),
            };
        };
        let value = if kind == Kind::Picture {
            self.picture(at, raw)
        } else {
            self.value(at, raw, kind)
        };
        let decoration = tag.name == IMG && tag.of(ROLE) == Some(DECORATION);
        let silent = decoration && name == ALT;
        if kind == Kind::Words && value.trim().is_empty() && !silent {
            self.no_words(at, name);
        }
        self.note(at, &value, kind);
        self.out.extend(["=\"", &escape::attribute(&value), "\""]);
    }

    /// Says that an image has no picture.
    pub(super) fn no_picture(&mut self, at: &str) {
        let why = "an img needs a picture, as src=\"{{ @picture name }}\"";
        self.faults.add(at, why);
    }

    /// Says that the attribute `name`, which people read, is empty.
    pub(super) fn no_words(&mut self, at: &str, name: &str) {
        let why = format!("{name} needs its description, a text");
        self.faults.add(at, why);
    }

    /// The value written as `raw`, filled.
    pub(super) fn value(&mut self, at: &str, raw: &str, kind: Kind) -> String {
        let mut out = String::new();
        for part in self.split(at, raw) {
            match part {
                Part::Typed(typed) => {
                    self.check_typed(at, typed, kind);
                    out.push_str(typed);
                }
                Part::Hole(Hole::Mark(shot, mark)) if kind == Kind::Data => {
                    match self.mark(&shot, &mark) {
                        Ok(place) => out.push_str(&place),
                        Err(why) => self.faults.add(at, why),
                    }
                }
                Part::Hole(hole) => {
                    if let (Kind::Words, Hole::Fact(name)) = (kind, &hole)
                        && let Some(own) = name.strip_prefix(APP)
                    {
                        self.way(at, own);
                    }
                    out.push_str(&self.hole(at, &hole));
                }
            }
        }
        out
    }

    /// Refuses what is `typed` in a value of `kind`, unless only a machine reads it.
    fn check_typed(&mut self, at: &str, typed: &str, kind: Kind) {
        let read = match kind {
            Kind::Words => !typed.trim().is_empty(),
            Kind::Data => !is_token(typed),
            _ => false,
        };
        let link = kind == Kind::Link && is_address(typed);
        let left = |c: &char| MARKS.contains(c) && !(link && *c == '&');
        if read {
            self.typed(at, typed);
        } else if let Some(mark) = typed.chars().find(left) {
            let why = format!("a {mark} is left over in “{typed}”");
            self.faults.add(at, why);
        }
    }

    /// The data address of the one picture `raw` names, in the language at hand.
    fn picture(&mut self, at: &str, raw: &str) -> String {
        let parts = self.split(at, raw);
        let [Part::Hole(Hole::Picture(name))] = parts.as_slice() else {
            self.no_picture(at);
            return String::new();
        };
        let lang = self.lang();
        let found = self.pictures.address(Some(lang), name, self.faults);
        found.unwrap_or_else(|why| {
            self.faults.add(at, why);
            String::new()
        })
    }

    /// Keeps the ids `value` gives and names, and refuses an address off the site's list.
    pub(super) fn note(&mut self, at: &str, value: &str, kind: Kind) {
        match kind {
            Kind::Id => {
                if let Err(why) = drawing::id(value) {
                    self.faults.add(at, why);
                } else if self.ids.insert(value.to_owned(), at.to_owned()).is_some() {
                    let why = format!("two elements have the id {value}");
                    self.faults.add(at, why);
                }
            }
            Kind::Refs => {
                let names = value.split_whitespace();
                let refs = names.map(|n| (n.to_owned(), at.to_owned()));
                self.refs.extend(refs);
            }
            Kind::Place => self.refer(at, drawing::here(value).map(Some)),
            Kind::Drawing => self.refer(at, drawing::value(value)),
            Kind::Link => match value.strip_prefix(drawing::HERE) {
                Some(place) => self.refs.push((place.to_owned(), at.to_owned())),
                None if self.from.links.allow(value) => {}
                None => {
                    let why = "this link leads to a web address off the site's list";
                    self.faults.add(at, why);
                }
            },
            Kind::Picture | Kind::Words | Kind::Plain | Kind::Data => {}
        }
    }

    /// Keeps the place that a drawing's value names, if any, or says why it may not stand.
    fn refer(&mut self, at: &str, place: Result<Option<&str>, String>) {
        match place {
            Ok(place) => {
                let place = place.map(|p| (p.to_owned(), at.to_owned()));
                self.refs.extend(place);
            }
            Err(why) => self.faults.add(at, why),
        }
    }
}
