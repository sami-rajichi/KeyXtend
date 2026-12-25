//! What the made-up stage shows of the measured views, and the scroll pad with the page it is given.

use kx_mod_keyboard::view::DPAD_NAME as PAD;
use kx_module_api::ports::{Point, Rect};

use super::Dry;
use crate::shots::area;
use crate::shots::place::STOP;
use crate::shots::shown::{self, BUBBLE, CLOSE, Host, NO, SHUT, Units, View};
use crate::shots::table::{By, Free, Paged, Spot};

/// The pad's arrows.
const ARROWS: [&str; 4] = ["dpad.up", "dpad.down", "dpad.left", "dpad.right"];

impl Dry<'_> {
    /// The box `at` of `view` on the screen; none while its window is not open.
    fn hosted(&self, view: &View, at: Units) -> Option<Rect> {
        match view.on {
            Host::Keyboard => Some(self.rig.place.over(at)),
            Host::Settings => self.open().map(|(window, _)| window.on(at)),
            _ => {
                let window = self.popped(view).ok()?;
                let scale = self.rig.place.scale_of(view.on);
                let [x, y, w, h] = at.map(|v| area::whole(v * scale));
                Some(area::moved(area::rect(x, y, w, h), window.x, window.y))
            }
        }
    }

    /// Where the window of `view`, which comes up by itself, stands.
    fn popped(&self, view: &View) -> Result<Rect, String> {
        if let Some(at) = view.over(self.area, self.rig.place.app) {
            return self.rig.place.stands(view.on, at);
        }
        let size = view.size.ok_or("nobody measured its window")?;
        let by = match view.on {
            Host::Menu => self.clicked.map(|p| area::rect(p.x, p.y, 0, 0)),
            Host::Tip => self.rig.place.under(self.at, self.gap),
            Host::Voice => self.rig.place.bar_of(view),
            _ => self.desk().picked(),
        };
        self.rig.place.popped(view.on, size, by)
    }

    /// The window that came up by itself, while one shows.
    pub(super) fn pop(&self) -> Option<Rect> {
        let view = self.view.filter(|v| v.on.pops())?;
        self.popped(view).ok()
    }

    /// The frozen picture of the scene's box, while one lies under the view that shows.
    pub(super) fn frozen(&self) -> Option<Rect> {
        self.view.filter(|v| v.still).map(|_| self.area)
    }

    /// The place beside a thing that `by` names.
    pub(super) fn beside(&self, by: &By, thing: Rect) -> Option<Rect> {
        let lie = self.rig.set.table.aside.lies.get(&by.lies)?;
        let panel = self.pop().unwrap_or(thing);
        Some(lie.beside(thing, panel, self.rig.place.app))
    }

    /// The room that the words of a row leave free.
    pub(super) fn free(&self, free: &Free) -> Option<Rect> {
        let row = self.viewed(&Spot::Part(free.of.clone()))?;
        let (view, aside) = (self.view?, &self.rig.set.table.aside);
        view.free(free, aside, row, self.rig.place.scale_of(view.on))
    }

    /// Where the measured view that shows has `spot`.
    pub(super) fn viewed(&self, spot: &Spot) -> Option<Rect> {
        let view = self.view?;
        let all = view.named(spot)?.into_iter();
        let all: Option<Vec<Rect>> = all.map(|at| self.hosted(view, at)).collect();
        all?.into_iter().reduce(area::union)
    }

    /// The view `name` shows from now on, as a run would see it; the strip by a caret only once a click fell there, and it
    /// stays where it is while another window comes up.
    pub(super) fn comes(&mut self, name: &str) -> Result<bool, String> {
        let (lang, [theme, mode]) = &self.worn;
        let view = shown::view(name, (theme, mode), lang)?;
        if view.on.pops() {
            self.popped(view)?;
        }
        if view.on == Host::Strip {
            self.strip = None;
            if self.waits {
                return Ok(false);
            }
        } else if self.view.is_some_and(|v| v.on == Host::Strip) {
            self.strip = self.pop();
        }
        self.view = Some(view);
        let misses = view.misses(|spot| self.says(spot));
        misses.map_or(Ok(true), |why| {
            Err(format!("no run would see the view {name:?}: {why}"))
        })
    }

    /// The words of the view that shows: over the keyboard, on a panel or on the banner besides `own`, on Settings in their
    /// place.
    pub(super) fn said(&self, mut own: Vec<Rect>) -> Vec<Rect> {
        let Some(view) = self.view else {
            return own;
        };
        let words = view.words.iter().filter_map(|at| self.hosted(view, *at));
        let words: Vec<Rect> = words.collect();
        if view.on == Host::Settings && !words.is_empty() {
            return words;
        }
        own.extend(words);
        own
    }

    /// The menu of the words is open, or its Forget on.
    pub(super) fn menu(&self) -> bool {
        let open = |view: &View| CLOSE.iter().any(|id| view.part(id).is_some());
        self.view.is_some_and(open)
    }

    /// The keyboard is minimised: its bubble stands for it.
    pub(super) fn away(&self) -> bool {
        self.view.is_some_and(|v| v.on == Host::Bubble)
    }

    /// A panel, a question, the menu of the tray's icon, the dictation bar or a window of Snip is open: what is there to be
    /// closed.
    pub(super) fn asks(&self) -> bool {
        let told = [Host::Menu, Host::VoiceBar, Host::Voice, Host::SnipPanel];
        let shuts = |view: &View| {
            let later = view.named(&Spot::Later).is_some();
            later
                || told.contains(&view.on)
                || view.on.snaps()
                || SHUT.iter().any(|id| view.part(id).is_some())
        };
        self.view.is_some_and(shuts)
    }

    /// Does what a click at `at` does to the row over the keys and to the scroll pad.
    pub(super) fn pressed(&mut self, at: Point) {
        let hit = |id: &str| self.key(id).is_some_and(|r| area::over(r, at));
        let on = |r: Option<Rect>| r.is_some_and(|r| area::over(r, at));
        let shuts = |id: &str| id != NO && on(self.viewed(&Spot::Part(id.into())));
        let shut = SHUT.into_iter().any(shuts) || on(self.viewed(&Spot::Later));
        if shut || hit(BUBBLE) || CLOSE.iter().any(|id| hit(id)) {
            self.view = None;
        } else if hit(STOP) {
            self.scrolls = false;
        } else if self.pages.is_some() && ARROWS.iter().any(|id| hit(id)) {
            self.scrolls = true;
        }
    }

    /// The scroll pad draws its frame: the pointer rests on it, and its page has a place.
    pub(super) fn framed(&self) -> bool {
        let on = self.key(PAD).is_some_and(|r| area::over(r, self.at));
        on && matches!(self.pages, Some(Paged::Thing(_)))
    }
}
