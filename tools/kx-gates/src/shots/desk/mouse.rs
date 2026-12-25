//! How the desk answers the mouse: a click chooses, a drag moves a file or marks up the line, a right-click opens the
//! menu.

use kx_module_api::ports::Point;

use super::{Desk, Held, Kind, Menu};
use crate::shots::area::{self, over};
use crate::shots::table::Spot;

/// The keys held during a press.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mods {
    /// Ctrl: a click adds to what is chosen.
    pub ctrl: bool,
    /// Shift: a click marks up to there.
    pub shift: bool,
}

impl Desk {
    /// The left button goes down at `p`: the menu closes, and what is there is chosen and held.
    pub fn press(&mut self, p: Point, mods: Mods) {
        self.menu = None;
        let hit = self.under(p);
        let line = hit.filter(|&n| self.things[n].kind == Kind::Line);
        if let (Some(n), Some(l)) = (line, self.line.as_mut()) {
            l.begin(self.things[n].sheet, p, mods.shift);
        } else {
            self.choose(hit, mods.ctrl);
        }
        self.held = hit.map(|index| Held {
            index,
            from: p,
            sheet: self.things[index].sheet,
            moved: false,
        });
    }

    /// Thing `hit` alone is chosen, or nothing; with `add` it only changes its own state.
    fn choose(&mut self, hit: Option<usize>, add: bool) {
        for (n, t) in self.things.iter_mut().enumerate() {
            let here = hit == Some(n);
            t.chosen = match (add, here) {
                (true, true) => !t.chosen,
                (true, false) => t.chosen,
                (false, _) => here,
            };
        }
        if let Some(line) = self.line.as_mut().filter(|_| !add) {
            line.clear();
        }
    }

    /// The pointer moves to `p`: a held file follows, a held line is marked up, a menu's row lights.
    pub fn moved(&mut self, p: Point) {
        let wake = self.sizes.px(self.sizes.units.wake);
        let far = |from: Point| (p.x - from.x).abs().max((p.y - from.y).abs()) >= wake;
        if let Some(mut held) = self.held {
            held.moved |= far(held.from);
            self.held = Some(held);
            if held.moved {
                self.carry(held, p);
            }
            return;
        }
        let on = |n: &usize| self.whole_of(&Spot::Row(*n)).is_some_and(|r| over(r, p));
        let row = (0..self.rows.words.len()).find(on);
        if let Some(menu) = self.menu.as_mut()
            && (menu.lit.is_some() || far(menu.from))
        {
            menu.lit = row;
        }
    }

    /// Takes what is `held` to the pointer at `p`.
    fn carry(&mut self, held: Held, p: Point) {
        let thing = &mut self.things[held.index];
        if thing.kind == Kind::Line {
            if let Some(line) = self.line.as_mut() {
                line.reach(thing.sheet, p);
            }
            return;
        }
        let to = area::moved(held.sheet, p.x - held.from.x, p.y - held.from.y);
        let (dx, dy) = (to.x - thing.sheet.x, to.y - thing.sheet.y);
        thing.sheet = to;
        thing.label = thing.label.map(|l| area::moved(l, dx, dy));
    }

    /// The left button comes up at `p`: a file dropped on a folder goes into it, and nothing is chosen any more.
    pub fn let_go(&mut self, p: Point) {
        let Some(held) = self.held.take().filter(|h| h.moved) else {
            return;
        };
        let into = |t: &super::Thing| t.kind == Kind::Folder && over(t.sheet, p);
        let folder = self.things.iter().position(into);
        let file = self.things[held.index].kind == Kind::File;
        if let Some(n) = folder.filter(|_| file) {
            self.things[held.index].within = Some(n);
            self.choose(None, false);
        }
    }

    /// A right-click at `p` opens the menu with its corner there, to the left in Arabic.
    pub fn menu_at(&mut self, p: Point) {
        let count = area::coord(self.rows.words.len());
        let (wide, high) = (self.rows.wide, self.sizes.px(self.sizes.units.row) * count);
        let left = if self.rtl { p.x - wide } else { p.x };
        self.held = None;
        self.menu = Some(Menu {
            area: area::rect(left, p.y, wide, high),
            lit: None,
            from: p,
        });
    }
}
