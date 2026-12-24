//! The made-up desk a scene lies on: files, a folder, a menu and a line of text, in screen pixels. It answers clicks and
//! drags as any program does, and says where each thing is; it knows no window.

use kx_module_api::ports::{Point, Rect};

use super::area::{self, over, whole};
use super::letters::Letters;
use super::table::{self, Kind, Lang, Placed};

mod line;
mod mouse;
mod paper;
mod spots;

pub use line::Line;
pub use mouse::Mods;

/// The desk's sizes in pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Sizes {
    /// The table's numbers, in units.
    pub units: table::Desk,
    /// Pixels to a unit.
    pub scale: f64,
}

impl Sizes {
    /// `units` in pixels.
    pub fn px(&self, units: f64) -> i32 {
        whole(units * self.scale)
    }
}

/// One thing on the desk.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    /// What it is.
    pub kind: Kind,
    /// Its name in the scene.
    pub name: String,
    /// The word shown with it.
    pub word: String,
    /// Its sheet, or a line's whole text.
    pub sheet: Rect,
    /// Its word under the sheet, when it shows one; a line's is the text itself, a page's its heading.
    pub label: Option<Rect>,
    /// The lines of a page under its heading, each with its place.
    pub lines: Vec<(Rect, String)>,
    /// It is chosen.
    pub chosen: bool,
    /// The folder it was dropped into, out of which only its upper end looks.
    pub within: Option<usize>,
}

/// The menu's rows as its words need them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rows {
    /// Each one's word.
    pub words: Vec<String>,
    /// Each word's width and height in pixels.
    sizes: Vec<(i32, i32)>,
    /// The empty column before them, in pixels.
    pub lead: i32,
    /// The menu's width.
    wide: i32,
}

/// The open menu.
#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    /// Its box.
    pub area: Rect,
    /// The row that is lit.
    pub lit: Option<usize>,
    /// Where the pointer opened it.
    from: Point,
}

/// What the pointer holds: the thing, where it was taken and where its sheet lay then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Held {
    index: usize,
    from: Point,
    sheet: Rect,
    moved: bool,
}

/// The desk that showed at `at_us` by `log`, each with the time it began; the first when that is earlier.
pub fn at(log: &[(i64, Desk)], at_us: i64) -> Option<&Desk> {
    let after = log.partition_point(|(t, _)| *t <= at_us);
    log.get(after.saturating_sub(1)).map(|(_, desk)| desk)
}

/// Has the last desk of `log` answer as `act` says at `at_us`, and keeps it when that changed anything of it, also what
/// the pointer holds; whether it did.
pub fn answer(log: &mut Vec<(i64, Desk)>, at_us: i64, act: impl FnOnce(&mut Desk)) -> bool {
    let Some((_, last)) = log.last() else {
        return false;
    };
    let mut desk = last.clone();
    act(&mut desk);
    let changed = desk != *last;
    if changed {
        log.push((at_us, desk));
    }
    changed
}

/// The desk as it is now.
#[derive(Debug, Clone, PartialEq)]
pub struct Desk {
    /// Its sizes.
    pub sizes: Sizes,
    /// It is mirrored, for Arabic.
    pub rtl: bool,
    /// The menu's rows.
    pub rows: Rows,
    /// The things, the last on top.
    pub things: Vec<Thing>,
    /// The line of text, when the scene has one.
    pub line: Option<Line>,
    /// The open menu.
    pub menu: Option<Menu>,
    held: Option<Held>,
}

impl Rows {
    /// The menu of `lang`, whose words `letters` set, as wide as the widest needs it.
    fn new(sizes: &Sizes, lang: &Lang, letters: &dyn Letters) -> Result<Self, String> {
        let set = lang.menu.iter().map(|row| letters.size(row));
        let words: Vec<_> = set.collect::<Result<_, _>>()?;
        let widest = words.iter().map(|(w, _)| *w).max().unwrap_or(0);
        let lead = sizes.px(lang.lead);
        Ok(Self {
            words: lang.menu.clone(),
            sizes: words,
            lead,
            wide: lead + widest + sizes.px(sizes.units.menu_pad),
        })
    }
}

impl Desk {
    /// The desk of a scene: `placed` in `room`, the pixels above the keyboard, with `lang`'s words as `letters` set them;
    /// mirrored when `rtl`.
    pub fn new(
        sizes: Sizes,
        room: Rect,
        placed: &[Placed],
        (lang, rtl): (&Lang, bool),
        letters: &dyn Letters,
    ) -> Result<Self, String> {
        let mut desk = Self {
            rows: Rows::new(&sizes, lang, letters)?,
            sizes,
            rtl,
            things: Vec::new(),
            line: None,
            menu: None,
            held: None,
        };
        for p in placed {
            let word = lang.words.get(&p.name).filter(|_| !p.bare);
            let word = word.cloned().unwrap_or_default();
            let mid = desk.middle(p, room);
            let thing = match p.kind {
                Kind::Field => desk.field(p, word, mid, letters),
                Kind::Page => desk.page(p, (word, &lang.page), mid, letters),
                Kind::Letter => Ok(desk.letter(p, mid)),
                _ => desk.put(p, word, mid, letters),
            };
            desk.things.push(thing?);
            desk.mark(p, lang)?;
        }
        Ok(desk)
    }

    /// Marks the words that `p` names in the line that was just laid.
    fn mark(&mut self, p: &Placed, lang: &Lang) -> Result<(), String> {
        let Some(name) = &p.marked else {
            return Ok(());
        };
        let of = |name| lang.words.get(name).map(String::as_str);
        let part = of(&p.name).zip(of(name));
        let part = part.and_then(|(text, part)| line::within(text, part));
        let none = || format!("{} has no {name:?} in {:?}", lang.name, p.name);
        let line = self.line.as_mut().ok_or("no line to mark")?;
        line.mark(part.ok_or_else(none)?);
        Ok(())
    }

    /// Where in `room` the middle of `p` lies, mirrored for Arabic.
    fn middle(&self, p: &Placed, room: Rect) -> Point {
        let [dx, dy] = p.by.map(|v| self.sizes.px(v));
        if self.rtl {
            area::moved_point(area::point(room, [1.0 - p.at[0], p.at[1]]), -dx, dy)
        } else {
            area::moved_point(area::point(room, p.at), dx, dy)
        }
    }

    /// The thing `p` with `word`, its middle at `mid`.
    fn put(
        &mut self,
        p: &Placed,
        word: String,
        mid: Point,
        letters: &dyn Letters,
    ) -> Result<Thing, String> {
        let ((wide, high), line) = (letters.size(&word)?, p.kind == Kind::Line);
        let (w, h) = if line {
            self.line = Some(Line::new(&word, letters.edges(&word)?, self.rtl));
            (wide, high)
        } else {
            let [w, h] = self.sizes.units.sheet;
            (self.sizes.px(w), self.sizes.px(h))
        };
        let sheet = area::rect(mid.x - w / 2, mid.y - h / 2, w, h);
        let under = sheet.y + h + self.sizes.px(self.sizes.units.name_gap);
        let label = if line {
            sheet
        } else {
            area::rect(mid.x - wide / 2, under, wide, high)
        };
        Ok(Thing {
            kind: p.kind,
            name: p.name.clone(),
            label: (!word.is_empty()).then_some(label),
            word,
            sheet,
            lines: Vec::new(),
            chosen: false,
            within: None,
        })
    }

    /// Every text on it, for its letters.
    pub fn texts(&self) -> impl Iterator<Item = &String> {
        let lines = self.things.iter().flat_map(|t| &t.lines);
        let words = self.things.iter().map(|t| &t.word);
        let all = self.rows.words.iter().chain(words);
        all.chain(lines.map(|(_, line)| line))
    }

    /// Something is held by the pointer.
    pub fn holding(&self) -> bool {
        self.held.is_some_and(|h| h.moved)
    }

    /// The thin pointer shows at `p`: over the line and right beside it, or while it is being marked.
    pub fn beam(&self, p: Point) -> bool {
        let line = |t: &Thing| t.kind.text();
        let marks = self.held.is_some_and(|h| line(&self.things[h.index]));
        let room = self.sizes.px(self.sizes.units.pick_pad);
        let near = |t: &Thing| over(area::grown(t.sheet, room), p);
        marks || self.things.iter().any(|t| line(t) && near(t))
    }

    /// The top thing under `p`, its name included.
    fn under(&self, p: Point) -> Option<usize> {
        let hit = |t: &Thing| {
            let on = |r: Rect| over(r, p);
            t.within.is_none() && (on(t.sheet) || t.label.is_some_and(on))
        };
        self.things.iter().rposition(hit)
    }
}

#[cfg(test)]
pub(super) mod tests;
