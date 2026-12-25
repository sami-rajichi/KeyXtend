//! The ground under every picture: a plain window of our own over the whole screen, in the paper's colour, with the
//! made-up desk on it. `Surface` is what it shows and remembers; `window` is the window that shows it and takes the
//! clicks.

use kx_module_api::ports::Rect;
use kx_theme::Rgba;

use super::area;
use super::desk::{self, Desk};
use super::film::changed;
use super::letters::Letters;
use super::letters::ready::Ready;
use super::note::Note;
use super::paint::{Canvas, Colours, paint};

mod answer;
pub mod window;

/// What the ground shows now, and each desk it showed since the scene began.
pub struct Surface {
    canvas: Canvas,
    /// The line that says how to end the run, which every picture of the ground holds, and where the ground lies.
    note: (Note, Rect),
    set: Option<(Colours, Ready)>,
    log: Vec<(i64, Desk)>,
    opened_us: Option<i64>,
    /// Why the run must end, once Esc was pressed or it could not draw.
    pub ends: Option<String>,
}

impl Surface {
    /// An empty one over `area` in the colour `paper`, with `note` in `ink` on it.
    pub fn new(area: Rect, (paper, ink): (Rgba, Rgba), note: Note) -> Self {
        let mut canvas = Canvas::new(area.w, area.h, paper);
        note.lay(&mut canvas, area, ink);
        Self {
            canvas,
            note: (note, area),
            set: None,
            log: Vec::new(),
            opened_us: None,
            ends: None,
        }
    }

    /// Its picture.
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// Lays a new scene's `desk` out from `now_us` on, and forgets the last one.
    pub fn lay(
        &mut self,
        desk: Desk,
        colours: Colours,
        letters: Ready,
        now_us: i64,
    ) -> Result<(), String> {
        self.set = Some((colours, letters));
        self.log = vec![(now_us, desk)];
        self.opened_us = None;
        self.draw().map(drop)
    }

    /// Lets the desk answer the mouse at `now_us`: the part of the picture that changed, empty when nothing did.
    pub fn answer(&mut self, now_us: i64, act: impl FnOnce(&mut Desk)) -> Rect {
        let open = |s: &Self| s.desk().is_some_and(|d| d.menu.is_some());
        let was = open(self);
        if !desk::answer(&mut self.log, now_us, act) {
            return Rect::default();
        }
        if open(self) && !was {
            self.opened_us = Some(now_us);
        }
        self.draw().unwrap_or_else(|why| {
            self.ends.get_or_insert(why);
            Rect::default()
        })
    }

    /// Draws the desk as it is: what changed in the picture.
    fn draw(&mut self) -> Result<Rect, String> {
        let (Some((colours, letters)), Some((_, desk))) = (&self.set, self.log.last()) else {
            return Ok(Rect::default());
        };
        let size = (self.canvas.w, self.canvas.h);
        let mut new = paint(desk, colours, letters as &dyn Letters, size)?;
        let (note, area) = &self.note;
        note.lay(&mut new, *area, colours.ink);
        let part = changed(&self.canvas.bgra, &new.bgra, new.w);
        self.canvas = new;
        Ok(part)
    }

    /// Each desk it showed since the scene began, with the time it began.
    pub fn log(&self) -> &[(i64, Desk)] {
        &self.log
    }

    /// The desk as it is now.
    pub fn desk(&self) -> Option<&Desk> {
        self.log.last().map(|(_, d)| d)
    }

    /// When the menu last opened in this scene.
    pub fn opened_us(&self) -> Option<i64> {
        self.opened_us
    }
}

/// `p` in the window's own pixels as a point of the screen, as the ground's corner lies at `from`.
fn on_screen(from: Rect, (x, y): (i32, i32)) -> kx_module_api::ports::Point {
    let r = area::moved(area::rect(x, y, 0, 0), from.x, from.y);
    kx_module_api::ports::Point { x: r.x, y: r.y }
}

#[cfg(test)]
mod tests {
    use kx_module_api::ports::Point;

    use super::*;
    use crate::shots::desk::Mods;
    use crate::shots::desk::tests::desk;
    use crate::shots::letters::Blocks;
    use crate::shots::table::{Kind, Spot};

    const COLOURS: Colours = Colours {
        ground: Rgba::WHITE,
        ink: Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        sheet: Rgba::WHITE,
        folder: Rgba::WHITE,
    };

    /// The whole of the made-up ground.
    const ALL: Rect = Rect {
        x: 0,
        y: 0,
        w: 1000,
        h: 600,
    };

    /// One line in the ground's corner.
    fn note() -> Note {
        Note::new(ALL, [0.01, 0.01], &[("abc", &Blocks(8), false)]).expect("set")
    }

    /// A surface with one file in its middle, laid out at 100 µs, and that file's middle.
    fn laid() -> (Surface, Point) {
        let desk = desk("en", &[(Kind::File, "file", [0.5, 0.5])]);
        let file = desk.sheet_of(&Spot::Thing("file".into())).expect("a file");
        let words = desk.texts();
        let ready = Ready::of(words, &Blocks(8)).expect("set");
        let mut s = Surface::new(ALL, (Rgba::WHITE, Rgba::BLACK), note());
        s.lay(desk, COLOURS, ready, 100).expect("drawn");
        (s, area::point(file, [0.5, 0.5]))
    }

    #[test]
    fn a_right_click_opens_the_menu_and_leaves_its_time_and_the_part_it_changed() {
        let (mut s, at) = laid();
        assert_eq!(s.opened_us(), None);
        let part = s.answer(500, |d| d.menu_at(at));
        assert_eq!(s.opened_us(), Some(500));
        let menu = s.desk().and_then(|d| d.menu.clone()).expect("a menu").area;
        assert!(
            area::holds(part, menu) && part.w < menu.w + 60,
            "{part:?} {menu:?}"
        );
    }

    #[test]
    fn how_to_end_the_run_stands_on_it_before_the_first_scene_and_in_each() {
        let (s, _) = laid();
        let empty = Surface::new(ALL, (Rgba::WHITE, Rgba::BLACK), note());
        for one in [&s, &empty] {
            let written = crate::shots::paint::part(one.canvas(), note().area());
            assert!(written.chunks(4).all(|p| p[..3] == [0; 3]));
        }
    }

    #[test]
    fn a_click_lets_a_file_go_though_the_pointer_did_not_move() {
        let (mut s, at) = laid();
        s.answer(500, |d| d.press(at, Mods::default()));
        s.answer(600, |d| d.let_go(at));
        s.answer(700, |d| d.moved(area::moved_point(at, 100, 0)));
        let file = |s: &Surface| s.desk()?.sheet_of(&Spot::Thing("file".into()));
        assert_eq!(file(&s), file(&laid().0), "it lies where it lay");
    }

    #[test]
    fn the_desk_reads_back_as_it_was_at_any_time() {
        let (mut s, at) = laid();
        s.answer(500, |d| d.menu_at(at));
        s.answer(900, |d| d.press(at, Mods::default()));
        let open = |t| desk::at(s.log(), t).expect("a desk").menu.is_some();
        assert_eq!(
            [0, 100, 499, 500, 899, 900].map(open),
            [false, false, false, true, true, false]
        );
    }

    #[test]
    fn a_new_scene_forgets_the_last_one_and_what_changes_nothing_is_not_kept() {
        let (mut s, at) = laid();
        assert_eq!(s.answer(300, |d| d.moved(at)), Rect::default());
        s.answer(500, |d| d.menu_at(at));
        let (desk, ready) = {
            let (other, _) = laid();
            (
                other.desk().expect("a desk").clone(),
                other.set.expect("set").1,
            )
        };
        s.lay(desk, COLOURS, ready, 1000).expect("drawn");
        assert_eq!((s.opened_us(), s.log.len()), (None, 1));
        assert!(desk::at(s.log(), 500).expect("its first").menu.is_none());
    }

    #[test]
    fn a_word_that_was_not_set_ends_the_run() {
        let (mut s, at) = laid();
        s.set = Some((COLOURS, Ready::default()));
        s.answer(500, |d| d.menu_at(at));
        assert!(s.ends.expect("a reason").contains("was not set"));
    }
}
