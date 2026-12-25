//! Writes the page: each template's pieces in order, with every place filled in the language at hand and escaped by
//! where it stands.

mod attrs;
mod data;
mod from;
mod marked;
mod notices;
mod part;
mod shell;
mod shots;
mod tags;

use std::collections::{BTreeMap, BTreeSet};

pub(super) use self::from::{Inputs, Own, Template};
use self::marked::Open;
use self::tags::Tag;
use super::escape;
use super::facts::APP;
use super::faults::{self, Faults};
use super::ftl::fill::{Bit, Fact, one_line, plain, read_out};
use super::holes::{self, Hole, Part};
use super::html::{DOCTYPE, Piece, Token};
use super::names::{BODY, HEAD, SCRIPT};
use super::personal;
use super::pictures::Pictures;
use super::shots::Shot;

/// The page as it was written, with the ids of the texts it uses and the names of the app in them.
#[derive(Debug, Default)]
pub(super) struct Written {
    pub page: String,
    pub texts: BTreeSet<String>,
    pub names: BTreeSet<String>,
    /// It holds the notices of its parts by others.
    pub noticed: bool,
}

/// The page while it is written.
pub(super) struct Writer<'a> {
    from: Inputs<'a>,
    pictures: &'a mut Pictures,
    faults: &'a mut Faults,
    /// The language at hand, by its place in the texts.
    lang: usize,
    out: String,
    /// The elements around the piece at hand.
    open: Vec<Open>,
    /// The script element at hand was refused, so its content is not read.
    muted: bool,
    /// The ids of the texts used, and the names of the app in them.
    used: BTreeSet<String>,
    names: BTreeSet<String>,
    noticed: bool,
    /// The part at hand that waits for a switch.
    part: Option<part::Open>,
    /// The pictures of the app shown so far, by their files' names.
    shots: BTreeMap<String, Shot>,
    /// Each element's id with its place, and the ids others name, each with the place that names it.
    ids: BTreeMap<String, String>,
    refs: Vec<(String, String)>,
}

impl<'a> Writer<'a> {
    pub(super) fn new(
        from: Inputs<'a>,
        pictures: &'a mut Pictures,
        faults: &'a mut Faults,
    ) -> Self {
        Self {
            from,
            pictures,
            faults,
            lang: 0,
            muted: false,
            out: String::new(),
            open: Vec::new(),
            used: BTreeSet::new(),
            names: BTreeSet::new(),
            noticed: false,
            part: None,
            shots: BTreeMap::new(),
            ids: BTreeMap::new(),
            refs: Vec::new(),
        }
    }

    /// The page and what it uses; every id another element names must stand in it.
    pub(super) fn finish(self) -> Written {
        for (id, at) in &self.refs {
            if !self.ids.contains_key(id) {
                self.faults.add(at, format!("no element has the id {id}"));
            }
        }
        Written {
            page: self.out,
            texts: self.used,
            names: self.names,
            noticed: self.noticed,
        }
    }

    /// The language at hand.
    fn lang(&self) -> &'a str {
        self.from.texts.get(self.lang).map_or("", |t| &t.lang)
    }

    /// Writes one piece of `template`.
    fn token(&mut self, template: &Template, token: &Token) {
        let at = faults::line(&template.name, token.line);
        match &token.piece {
            Piece::Doctype if template.shell => self.out.push_str(DOCTYPE),
            Piece::Doctype => self.faults.add(at, "only the shell declares its kind"),
            Piece::Open { name, attrs, whole } => {
                let (place, whole) = (self.place(template), *whole);
                let tag = Tag {
                    name,
                    attrs,
                    place,
                    whole,
                };
                let kept = self.open(&at, tag);
                self.muted = name == SCRIPT && !kept;
                if name == HEAD {
                    self.out.push_str(&self.from.own.head);
                }
            }
            Piece::Close(name) => {
                match name.as_str() {
                    HEAD => self.out.push_str(&self.from.own.style),
                    BODY => {
                        self.shots();
                        self.out.push_str(&self.from.own.script);
                    }
                    _ => {}
                }
                self.out.extend(["</", name, ">"]);
                self.close();
                self.part_holds(&at);
            }
            Piece::Words(words) if !template.shell && self.part(&at, words) => {}
            Piece::Words(words) => self.words(&at, words),
            Piece::Data(data) if !self.muted => self.data(&at, data),
            Piece::Data(_) => {}
        }
    }

    /// Writes the words between two tags, a text's marks as elements.
    fn words(&mut self, at: &str, words: &str) {
        for part in self.split(at, words) {
            match part {
                Part::Typed(typed) => {
                    if !typed.trim().is_empty() {
                        self.typed(at, typed);
                    }
                    self.out.push_str(typed);
                }
                Part::Hole(Hole::Text(id)) => {
                    let bits = self.bits(at, &id);
                    self.marked(at, &id, bits);
                }
                Part::Hole(Hole::Shot(name, text)) => self.shot(at, &name, &text),
                Part::Hole(Hole::Notices) => self.notices(),
                Part::Hole(hole) => {
                    let value = self.hole(at, &hole);
                    match hole {
                        // One that did not read is told, and leads nowhere else.
                        Hole::Fact(name) if name.starts_with(APP) && !value.is_empty() => {
                            self.named(at, &value, &name[APP.len()..], false);
                        }
                        _ => self.out.push_str(&escape::text(&value)),
                    }
                }
            }
        }
    }

    /// Refuses the words `typed` in a template.
    fn typed(&mut self, at: &str, typed: &str) {
        let typed = typed.trim();
        let why = format!("“{typed}” is typed here; what people read stands in the texts");
        self.faults.add(at, why);
    }

    /// The parts of `text`, none when one of its places does not read.
    fn split<'t>(&mut self, at: &str, text: &'t str) -> Vec<Part<'t>> {
        holes::split(text).unwrap_or_else(|why| {
            self.faults.add(at, why);
            Vec::new()
        })
    }

    /// What fills `hole` at `at`; empty after a fault.
    fn hole(&mut self, at: &str, hole: &Hole) -> String {
        let found = match hole {
            Hole::Text(id) => return self.text(at, id),
            Hole::Fact(name) => self.from.facts.say(self.lang(), name),
            Hole::Picture(_) => Err("a picture stands in the src of an img".to_owned()),
            Hole::Shot(..) => Err("a picture of the app stands between two tags".to_owned()),
            Hole::Mark(..) => {
                Err("the place of a mark stands in an attribute for the script".to_owned())
            }
            Hole::Notices => Err("the notices stand between two tags".to_owned()),
            Hole::Each | Hole::Pages => {
                Err("@each and @pages stand alone between two tags of the shell".to_owned())
            }
            Hole::When(_) | Hole::End => {
                Err("@when and @end stand alone between two tags".to_owned())
            }
        };
        found.unwrap_or_else(|why| {
            self.faults.add(at, why);
            String::new()
        })
    }

    /// The words of the text `id` where no mark may stand.
    fn text(&mut self, at: &str, id: &str) -> String {
        let bits = self.bits(at, id);
        for bit in &bits {
            if let Bit::Name(_, name) = bit {
                self.way(at, name);
            }
        }
        plain(&bits).unwrap_or_else(|| {
            let why = format!("{id} has a mark, which only words between two tags take");
            self.faults.add(at, why);
            read_out(&bits)
        })
    }

    /// The text `id` in the language at hand, on one line; one that a language lacks is told once, by the texts' own
    /// check.
    fn bits(&mut self, at: &str, id: &str) -> Vec<Bit> {
        self.used.insert(id.to_owned());
        if !self.from.texts.iter().any(|t| t.by_id.contains_key(id)) {
            if !self.from.texts.iter().any(|t| t.broken) {
                self.faults.add(at, format!("no text is named {id}"));
            }
            return Vec::new();
        }
        let texts = &self.from.texts[self.lang];
        let Some(text) = texts.by_id.get(id) else {
            return Vec::new();
        };
        let facts = self.from.facts;
        let fact = |name: &str| {
            let words = facts.say(&texts.lang, name)?;
            Ok(match name.strip_prefix(APP) {
                Some(own) => Fact::Name(words, own.to_owned()),
                None => Fact::Words(words),
            })
        };
        let at = faults::line(&texts.file, text.line);
        match texts.say(id, &fact) {
            Ok(bits) => self.check(&at, id, bits),
            Err(why) => {
                // A text that names one that did not read is not to blame.
                if !texts.broken {
                    self.faults.add(at, format!("{id}: {why}"));
                }
                Vec::new()
            }
        }
    }

    /// `bits`, the text `id` at `at`, on one line; refused when they say nothing or hold personal data, read as people
    /// will read them, so nothing put together from parts slips through.
    fn check(&mut self, at: &str, id: &str, bits: Vec<Bit>) -> Vec<Bit> {
        let words = one_line(&read_out(&bits));
        if words.trim().is_empty() {
            self.faults.add(at, format!("{id} says nothing"));
        }
        for why in personal::found(&words, true, self.from.links) {
            self.faults.add(at, why);
        }
        let line = |bit| match bit {
            Bit::Words(words) => Bit::Words(one_line(&words)),
            Bit::Name(words, name) => Bit::Name(one_line(&words), name),
            mark => mark,
        };
        bits.into_iter().map(line).collect()
    }
}
