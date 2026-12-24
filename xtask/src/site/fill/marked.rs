//! A text's marks as elements: `<b>` as strong, `<key>` as kbd, and `<a name="…">` as a link to the address that an
//! element around the text gives by that name, as `link-…="…"`. A name of the app's leads to the page that shows it. A
//! link to a page of the book has the class `way`, so the book remembers where the reader came from.

use super::super::escape;
use super::super::ftl::fill::Bit;
use super::super::ftl::marks::Kind;
use super::super::html::Attr;
use super::super::names::{self, HEADINGS, LEADS, MARKED, TITLE};
use super::Writer;

/// How a link to a page of the book begins, up to the page's id, and how any other link does.
const WAY: &str = "<a class=\"way\" href=\"#";
const LINK: &str = "<a href=\"";

/// An element around the piece at hand, with the addresses it gives.
#[derive(Debug)]
pub(super) struct Open {
    pub name: String,
    pub links: Vec<Given>,
    /// The page it is, and the one beside it that it belongs to.
    pub pages: Vec<String>,
}

/// An address by its name in a text, and where the template gives it.
#[derive(Debug)]
pub(super) struct Given {
    pub name: String,
    pub address: String,
    pub at: String,
    pub used: bool,
}

impl<'a> Writer<'a> {
    /// The address that `attr` gives the link called `mark` in a text of its element.
    pub(super) fn given(&mut self, at: &str, mark: &str, attr: &Attr) -> Given {
        let raw = attr.value.as_deref().unwrap_or_default();
        let address = self.value(at, raw, names::Kind::Link);
        self.note(at, &address, names::Kind::Link);
        let (name, at) = (mark.to_owned(), at.to_owned());
        let used = false;
        Given {
            name,
            address,
            at,
            used,
        }
    }

    /// Writes `bits`, the text `id`, which stands at `at`.
    pub(super) fn marked(&mut self, at: &str, id: &str, bits: Vec<Bit>) {
        if bits.is_empty() {
            // The text did not read, which is told; its addresses are not to blame.
            let all = self.open.iter_mut().flat_map(|o| &mut o.links);
            all.for_each(|l| l.used = true);
        }
        let titled = self.open.last().is_some_and(|o| o.name == TITLE);
        let mut inside = false;
        for bit in bits {
            match &bit {
                Bit::Open(_) => inside = true,
                Bit::Close(_) => inside = false,
                Bit::Words(_) | Bit::Name(..) => {}
            }
            match bit {
                Bit::Name(words, name) => self.named(at, &words, &name, inside || titled),
                Bit::Words(words) => self.out.push_str(&escape::text(&words)),
                Bit::Open(_) | Bit::Close(_) if titled => {
                    let why = format!("{id} has a mark, which a title does not take");
                    self.faults.add(at, why);
                }
                Bit::Open(mark) if mark.kind == Kind::Link => self.link(at, id, &mark.name),
                Bit::Open(mark) => self.out.extend(["<", mark.kind.element(), ">"]),
                Bit::Close(kind) => self.out.extend(["</", kind.element(), ">"]),
            }
        }
    }

    /// Writes `words`, what the app calls the thing the site quotes as `name`: a link to the page that shows it, bold on
    /// that page itself, and only words where they are `bare`, in a heading or inside another link.
    pub(super) fn named(&mut self, at: &str, words: &str, name: &str, bare: bool) {
        let words = escape::text(words);
        let Some((page, place)) = self.way(at, name) else {
            return;
        };
        let is = |names: &[&str]| self.open.iter().any(|o| names.contains(&o.name.as_str()));
        if bare || is(LEADS) || is(HEADINGS) {
            return self.out.push_str(&words);
        }
        if self.open.iter().any(|o| o.pages.iter().any(|p| p == page)) {
            return self.out.extend(["<b>", &words, "</b>"]);
        }
        self.out.extend([WAY, &place, "\">", &words, "</a>"]);
    }

    /// The page that shows the way to what the site quotes as `name` at `at`, and its id. It must be there, also where the
    /// name is only words, as in a heading or in what a picture shows.
    pub(super) fn way(&mut self, at: &str, name: &str) -> Option<(&'a str, String)> {
        self.names.insert(name.to_owned());
        let ways = self.from.ways;
        match ways.to(name) {
            Ok(page) => {
                let place = format!("{}-{page}", self.lang());
                self.refs.push((place.clone(), at.to_owned()));
                Some((page, place))
            }
            Err(why) => {
                self.faults.add(at, why);
                None
            }
        }
    }

    /// Starts the link called `name` in the text `id`.
    fn link(&mut self, at: &str, id: &str, name: &str) {
        if self.open.iter().any(|o| LEADS.contains(&o.name.as_str())) {
            let why = format!("{id} has a link, which stands inside another link or a button");
            self.faults.add(at, why);
        }
        let mut around = self.open.iter_mut().rev().flat_map(|o| &mut o.links);
        let Some(given) = around.find(|l| l.name == name) else {
            let why =
                format!("{id} has a link called {name}, whose address {MARKED}{name}=\"…\" gives");
            return self.faults.add(at, why);
        };
        given.used = true;
        let address = escape::attribute(&given.address);
        let (start, rest) = match address.strip_prefix('#') {
            Some(place) => (WAY, place),
            None => (LINK, address.as_str()),
        };
        self.out.extend([start, rest, "\">"]);
    }
}
