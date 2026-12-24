//! What one writes and reads on the desk: a box with a line of text and a caret that stands still, a page of text under
//! its heading, and a letter without a word.

use kx_module_api::ports::{Point, Rect};

use super::{Desk, Kind, Letters, Line, Placed, Thing};
use crate::shots::area::{self, coord};

/// The box of `size` pixels around `mid`.
fn around(mid: Point, [w, h]: [i32; 2]) -> Rect {
    area::rect(mid.x - w / 2, mid.y - h / 2, w, h)
}

impl Desk {
    /// The left edge of a text `wide` pixels wide in `r`, `side` pixels from the edge where it begins.
    fn starts(&self, r: Rect, side: i32, wide: i32) -> i32 {
        if self.rtl {
            r.x + r.w - side - wide
        } else {
            r.x + side
        }
    }

    /// The box `p` around `mid` with `word` typed in it; refused when the caret would not stand in it.
    pub(super) fn field(
        &mut self,
        p: &Placed,
        word: String,
        mid: Point,
        letters: &dyn Letters,
    ) -> Result<Thing, String> {
        let own = self.sizes.units.field;
        let [wide, high] = own.size;
        let size = [p.wide.map_or(wide, f64::from), high];
        let sheet = around(mid, size.map(|v| self.sizes.px(v)));
        let (wide, high) = letters.size(&word)?;
        let rim = self.sizes.px(own.side);
        let left = self.starts(sheet, rim, wide);
        let label = area::rect(left, mid.y - high / 2, wide, high);
        self.line = Some(Line::new(&word, letters.edges(&word)?, self.rtl));
        let caret: i32 = own.caret.map(|v| self.sizes.px(v)).iter().sum();
        if wide + caret + 2 * rim > sheet.w || high > sheet.h {
            return Err(format!("the text {word:?} does not fit in its box"));
        }
        Ok(Thing {
            kind: p.kind,
            name: p.name.clone(),
            word,
            sheet,
            label: Some(label),
            lines: Vec::new(),
            chosen: false,
            within: None,
        })
    }

    /// The page `p` around `mid` with `heading` over `lines`; refused when one is longer than the page, when there are
    /// more than it holds, or when two touch.
    pub(super) fn page(
        &self,
        p: &Placed,
        (heading, lines): (String, &[String]),
        mid: Point,
        letters: &dyn Letters,
    ) -> Result<Thing, String> {
        let own = self.sizes.units.page;
        let px = |units: f64| self.sizes.px(units);
        let sheet = around(mid, own.size.map(px));
        let side = px(own.side);
        let set = |text: &str, top: i32| {
            let (w, h) = letters.size(text)?;
            let at = area::rect(self.starts(sheet, side, w), top, w, h);
            let fits = area::holds(sheet, area::grown(at, side.min(px(own.head[0]))));
            let why = || format!("the line {text:?} does not fit on its page");
            fits.then_some(at).ok_or_else(why)
        };
        let label = set(&heading, sheet.y + px(own.head[0]))?;
        let first = label.y + label.h + px(own.head[1]);
        let each = lines.iter().enumerate().map(|(n, line)| {
            let at = set(line, first + coord(n) * px(own.step))?;
            let why = || format!("the line {line:?} touches the next one");
            let clear = at.h <= px(own.step);
            clear.then(|| (at, line.clone())).ok_or_else(why)
        });
        Ok(Thing {
            kind: p.kind,
            name: p.name.clone(),
            word: heading,
            sheet,
            label: Some(label),
            lines: each.collect::<Result<_, String>>()?,
            chosen: false,
            within: None,
        })
    }

    /// The letter `p` around `mid`.
    pub(super) fn letter(&self, p: &Placed, mid: Point) -> Thing {
        let [wide, high] = self.sizes.units.letter.size;
        let size = [p.wide.map_or(wide, f64::from), high];
        Thing {
            kind: p.kind,
            name: p.name.clone(),
            word: String::new(),
            sheet: around(mid, size.map(|v| self.sizes.px(v))),
            label: None,
            lines: Vec::new(),
            chosen: false,
            within: None,
        }
    }

    /// The grey lines of the letter `t`, from the top, as many as its sheet holds.
    pub fn bars(&self, t: &Thing) -> Vec<Rect> {
        let own = &self.sizes.units.letter;
        let [side, step, high] = [own.side, own.step[0], own.step[1]].map(|v| self.sizes.px(v));
        let room = area::grown(t.sheet, -side);
        let each = own.lines.iter().cycle().enumerate().map(|(n, share)| {
            let wide = area::whole(f64::from(room.w) * share);
            let top = room.y + coord(n) * step;
            area::rect(self.starts(room, 0, wide), top, wide, high)
        });
        let all = each.take_while(|r| r.y + r.h <= room.y + room.h);
        all.filter(|r| r.w > 0).collect()
    }

    /// The caret after the text of the box; none while some of that is marked, as every program hides it then.
    pub(super) fn caret(&self) -> Option<Rect> {
        if self.on_line(Line::chosen).is_some() {
            return None;
        }
        let mut things = self.things.iter();
        let text = things.find(|t| t.kind == Kind::Field)?.label?;
        let [gap, wide] = self.sizes.units.field.caret.map(|v| self.sizes.px(v));
        let left = if self.rtl {
            text.x - gap - wide
        } else {
            text.x + text.w + gap
        };
        Some(area::rect(left, text.y, wide, text.h))
    }

    /// The heading's line on the page, as wide as the page's text may be.
    pub(super) fn heading(&self) -> Option<Rect> {
        let mut things = self.things.iter();
        let page = things.find(|t| t.kind == Kind::Page)?;
        let (side, line) = (self.sizes.px(self.sizes.units.page.side), page.label?);
        let (left, wide) = (page.sheet.x + side, page.sheet.w - 2 * side);
        Some(area::rect(left, line.y, wide, line.h))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::desk::tests::desk;
    use crate::shots::table::Spot;

    /// The box in language `lang`.
    fn field(lang: &str) -> Desk {
        desk(lang, &[(Kind::Field, "hello", [0.5, 0.5])])
    }

    #[test]
    fn a_caret_stands_after_the_text_of_a_box_which_arabic_begins_at_the_right() {
        for lang in ["en", "ar"] {
            let d = field(lang);
            let sheet = d.sheet_of(&Spot::Thing("hello".into())).expect("the box");
            let text = d.whole_of(&Spot::Line).expect("its text");
            let caret = d.whole_of(&Spot::Caret).expect("its caret");
            assert!(area::holds(sheet, text) && area::holds(sheet, caret));
            assert!(area::meet(text, caret).is_none(), "{lang}");
            let (before, after) = (text.x - sheet.x, sheet.x + sheet.w - text.x - text.w);
            assert_eq!(before < after, lang == "en", "{lang}");
            assert_eq!(caret.x > text.x, lang == "en", "{lang}");
            assert!(d.beam(area::point(text, [0.5; 2])) && !d.holding());
        }
    }

    #[test]
    fn no_caret_stands_in_a_box_while_some_of_its_text_is_marked() {
        let mut d = field("en");
        d.line.as_mut().expect("a line").mark((1, 3));
        assert_eq!(d.whole_of(&Spot::Caret), None);
        assert_eq!(d.picked(), d.whole_of(&Spot::Chosen));
        let sheet = d.sheet_of(&Spot::Thing("hello".into())).expect("the box");
        d.press(
            area::point(sheet, [0.5; 2]),
            crate::shots::desk::Mods::default(),
        );
        assert_eq!(
            d.whole_of(&Spot::Chosen),
            None,
            "a click takes the mark away"
        );
        assert!(d.picked().is_some() && d.picked() == d.whole_of(&Spot::Caret));
    }

    #[test]
    fn a_page_holds_its_lines_under_the_heading_whose_line_is_as_wide_as_the_text_may_be() {
        for lang in ["en", "fr", "ar"] {
            let d = desk(lang, &[(Kind::Page, "heading", [0.5, 0.5])]);
            let page = d.sheet_of(&Spot::Thing("heading".into())).expect("it");
            let head = d.whole_of(&Spot::Heading).expect("its heading");
            let words = d.words();
            assert_eq!(words.len(), 4, "{lang}");
            assert!(words.iter().all(|w| area::holds(page, *w)), "{lang}");
            assert!(area::holds(head, words[0]) && head.w > 2 * words[0].w);
            let below = words[1..].iter().all(|w| w.y >= head.y + head.h);
            assert!(below && d.texts().any(|t| *t == d.things[0].lines[0].1));
            assert!(!d.beam(area::point(head, [0.9, 0.5])));
        }
    }

    #[test]
    fn a_letter_holds_grey_lines_from_the_side_where_one_begins_to_read_and_no_word() {
        for (lang, rtl) in [("en", false), ("ar", true)] {
            let d = desk(lang, &[(Kind::Letter, "letter", [0.5, 0.5])]);
            let (bars, sheet) = (d.bars(&d.things[0]), d.things[0].sheet);
            assert!(bars.len() > 3 && bars.iter().all(|r| area::holds(sheet, *r)));
            let start = |r: &Rect| if rtl { r.x + r.w } else { r.x };
            assert!(bars.iter().all(|r| start(r) == start(&bars[0])), "{lang}");
            assert!(d.words().is_empty() && d.texts().all(|t| *t != "letter"));
            assert!(!d.beam(area::point(sheet, [0.5; 2])));
        }
    }

    #[test]
    fn a_text_longer_than_its_paper_is_refused() {
        let mut d = field("en");
        let p = |kind| Placed {
            kind,
            name: "hello".into(),
            at: [0.5; 2],
            by: [0.0; 2],
            bare: false,
            marked: None,
            wide: None,
        };
        let (long, mid) = ("word ".repeat(80), Point { x: 500, y: 300 });
        let set = crate::shots::letters::Blocks(8);
        assert!(d.field(&p(Kind::Field), long.clone(), mid, &set).is_err());
        let wide = Placed {
            wide: Some(9000),
            ..p(Kind::Field)
        };
        assert!(d.field(&wide, long.clone(), mid, &set).is_ok());
        let many = vec!["line".to_string(); 40];
        for (head, lines) in [(long, &[][..]), ("a".into(), &many)] {
            assert!(d.page(&p(Kind::Page), (head, lines), mid, &set).is_err());
        }
        let (tall, two) = (crate::shots::letters::Blocks(60), vec!["ab".to_string(); 2]);
        let why = d.page(&p(Kind::Page), ("a".into(), &two), mid, &tall);
        assert!(why.expect_err("two lines").contains("touches"));
    }
}
