//! Opening tags: what may stand where, and the elements around the piece at hand.

use super::super::html::Attr;
use super::super::names::{
    self, ALT, DATA_TYPE, ICON, IMG, LINK, MARKED, Place, REL, SCRIPT, SRC, SVG, TYPE,
};
use super::marked::Open;
use super::{Template, Writer};

/// The attributes that name the page an element is, and the page of its lesson that it lies beside.
const PAGES: [&str; 2] = ["data-page", "data-with"];

/// A tag as written: its element with its attributes, where it stands, and whether it ends its element too.
#[derive(Clone, Copy)]
pub(super) struct Tag<'a> {
    pub name: &'a str,
    pub attrs: &'a [Attr],
    pub place: Place,
    pub whole: bool,
}

impl<'a> Tag<'a> {
    /// The value of its attribute `name`.
    pub(super) fn of(&self, name: &str) -> Option<&'a str> {
        let found = self.attrs.iter().find(|a| a.name == name);
        found.and_then(|a| a.value.as_deref())
    }

    /// Why no template may hold it here, if so.
    fn refused(&self) -> Option<String> {
        if !names::element(self.name, self.place) {
            return Some(format!("<{}> may not stand here", self.name));
        }
        if self.name == SCRIPT && self.of(TYPE) != Some(DATA_TYPE) {
            let why = "a <script> here may not run, only hold data as application/json";
            return Some(why.to_owned());
        }
        if self.name == LINK && self.of(REL) != Some(ICON) {
            let why = "a <link> here may not load, only give the page its icon";
            return Some(why.to_owned());
        }
        None
    }
}

impl Writer<'_> {
    /// Where the piece at hand of `template` stands.
    pub(super) fn place(&self, template: &Template) -> Place {
        if self.open.iter().any(|o| o.name == SVG) {
            Place::Drawing
        } else if template.shell {
            Place::Shell
        } else {
            Place::Page
        }
    }

    /// Writes the opening tag `tag`; false when no template may hold it so.
    pub(super) fn open(&mut self, at: &str, tag: Tag) -> bool {
        let refused = tag.refused();
        let kept = refused.is_none();
        let mut links = Vec::new();
        if let Some(why) = refused {
            self.faults.add(at, why);
        } else {
            self.out.extend(["<", tag.name]);
            for attr in tag.attrs {
                match attr.name.strip_prefix(MARKED) {
                    Some(mark) => links.push(self.given(at, mark, attr)),
                    None => self.attr(at, &tag, attr),
                }
            }
            self.out.push_str(if tag.whole { "/>" } else { ">" });
            if tag.name == IMG && tag.of(SRC).is_none() {
                self.no_picture(at);
            }
            if tag.name == IMG && tag.of(ALT).is_none() {
                self.no_words(at, ALT);
            }
        }
        let name = tag.name.to_owned();
        let pages = PAGES.iter().filter_map(|attr| tag.of(attr));
        let pages = pages.map(str::to_owned).collect();
        self.open.push(Open { name, links, pages });
        if tag.whole || names::VOID.contains(&tag.name) {
            self.close();
        }
        kept
    }

    /// Leaves the element at hand, whose every address a text must have used.
    pub(super) fn close(&mut self) {
        let Some(open) = self.open.pop() else {
            return;
        };
        for link in open.links.into_iter().filter(|l| !l.used) {
            let why = format!("no text here has the mark <a name=\"{}\">", link.name);
            self.faults.add(link.at, why);
        }
    }
}
