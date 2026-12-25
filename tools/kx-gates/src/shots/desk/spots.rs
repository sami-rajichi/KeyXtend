//! Where each thing a scene names lies on the desk, and every word on it.

use kx_module_api::ports::Rect;

use super::{Desk, Held, Kind, Line, Thing};
use crate::shots::area::{self, coord};
use crate::shots::table::Spot;

impl Thing {
    /// It with its name.
    pub fn whole(&self) -> Rect {
        self.label
            .map_or(self.sheet, |l| area::union(self.sheet, l))
    }
}

impl Desk {
    /// The thing named `name`.
    fn thing(&self, name: &str) -> Option<&Thing> {
        self.things.iter().find(|t| t.name == name)
    }

    /// What one sees of a sheet that lies in the folder `n`: its upper end, down to the folder's own edge.
    pub fn peeking(&self, n: usize) -> Option<Rect> {
        let (folder, u) = (self.things.get(n)?.sheet, &self.sizes.units);
        let (inset, out, flap) = (
            self.sizes.px(u.fold),
            self.sizes.px(u.peek),
            self.sizes.px(u.flap[1]),
        );
        let wide = folder.w - inset;
        Some(area::rect(
            folder.x + inset / 2,
            folder.y - out,
            wide,
            out + flap,
        ))
    }

    /// Row `n` of the open menu.
    fn row(&self, n: usize) -> Option<Rect> {
        let menu = self
            .menu
            .as_ref()
            .filter(|_| n < self.rows.words.len())?
            .area;
        let h = self.sizes.px(self.sizes.units.row);
        Some(area::rect(menu.x, menu.y + coord(n) * h, menu.w, h))
    }

    /// Every word of the open menu with its place, from the top.
    pub fn menu_words(&self) -> Vec<(Rect, &str)> {
        let each = self.rows.words.iter().zip(&self.rows.sizes).enumerate();
        let mut all = Vec::new();
        for (n, (word, &(w, h))) in each {
            let Some(row) = self.row(n) else { break };
            let x = if self.rtl {
                row.x + row.w - self.rows.lead - w
            } else {
                row.x + self.rows.lead
            };
            let at = area::rect(x, row.y + (row.h - h) / 2, w, h);
            all.push((at, word.as_str()));
        }
        all
    }

    /// The place of every word that shows.
    pub fn words(&self) -> Vec<Rect> {
        let shown = self.things.iter().filter(|t| t.within.is_none());
        let lines = |t: &Thing| t.lines.iter().map(|(at, _)| *at).collect::<Vec<_>>();
        let labels = shown.flat_map(|t| t.label.into_iter().chain(lines(t)));
        labels
            .chain(self.menu_words().into_iter().map(|(r, _)| r))
            .collect()
    }

    /// Where `spot` is, a thing without its name; none for what is not on the desk now.
    pub fn sheet_of(&self, spot: &Spot) -> Option<Rect> {
        match spot {
            Spot::Thing(name) => {
                let t = self.thing(name)?;
                t.within.map_or(Some(t.sheet), |n| self.peeking(n))
            }
            _ => self.whole_of(spot),
        }
    }

    /// Where `spot` is, a thing with its name; none for what is not on the desk now.
    pub fn whole_of(&self, spot: &Spot) -> Option<Rect> {
        let end = self.sizes.px(self.sizes.units.end);
        match spot {
            Spot::Thing(name) => {
                let t = self.thing(name)?;
                t.within.map_or(Some(t.whole()), |n| self.peeking(n))
            }
            Spot::Shade(name) => self.thing(name).and_then(|t| self.shade(t)),
            Spot::Old => self.old(),
            Spot::Menu => self.menu.as_ref().map(|m| m.area),
            Spot::Row(n) => self.row(*n),
            Spot::Line => self.on_line(|l| Some(l.all())),
            Spot::Span => self.on_line(Line::span),
            Spot::Chosen => self.on_line(Line::chosen),
            Spot::First => self.on_line(Line::chosen).map(|r| self.end(r, end, true)),
            Spot::Last => self.on_line(Line::chosen).map(|r| self.end(r, end, false)),
            Spot::Caret => self.caret(),
            Spot::Heading => self.heading(),
            Spot::Grown(grown) => {
                let of = self.whole_of(&grown.of);
                of.map(|r| grown.around(r, self.sizes.scale))
            }
            _ => None,
        }
    }

    /// What the strip of small keys comes up by: the marked words, else the caret.
    pub fn picked(&self) -> Option<Rect> {
        let marked = self.whole_of(&Spot::Chosen);
        marked.or_else(|| self.whole_of(&Spot::Caret))
    }

    /// The box `wide` pixels wide at the start or the end of the text `r`.
    fn end(&self, r: Rect, wide: i32, start: bool) -> Rect {
        let left = if start == self.rtl {
            r.x + r.w - wide
        } else {
            r.x
        };
        area::rect(left, r.y, wide, r.h)
    }

    /// The shade around `t` while it is chosen and lies still.
    pub fn shade(&self, t: &Thing) -> Option<Rect> {
        let still = self.carried().is_none_or(|(c, _)| c.name != t.name);
        let shown = t.chosen && still && t.kind != Kind::Line;
        shown.then(|| area::grown(t.whole(), self.sizes.px(self.sizes.units.pick_pad)))
    }

    /// The thing that is on its way with the pointer, and where it lay before.
    pub fn carried(&self) -> Option<(&Thing, Rect)> {
        let held = self.held.filter(|h| h.moved)?;
        let thing = &self.things[held.index];
        (thing.kind != Kind::Line).then_some((thing, held.sheet))
    }

    /// Where the held thing lay as it was taken.
    fn old(&self) -> Option<Rect> {
        self.held.map(|Held { sheet, .. }| sheet)
    }

    /// The part of the line's box that holds the characters `of` picks.
    pub fn on_line(&self, of: impl FnOnce(&Line) -> Option<(usize, usize)>) -> Option<Rect> {
        let line = self.line.as_ref()?;
        let text = self.things.iter().find(|t| t.kind.text())?;
        of(line).map(|part| line.part(text.label.unwrap_or(text.sheet), part))
    }
}
