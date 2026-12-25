//! A made-up stage with its own clock: the keys where the board has them, Settings by its own numbers, and the desk
//! answering clicks as it does on the screen, with Right click, Grab and Ctrl doing what they do.

use std::collections::BTreeSet;

use kx_mod_keyboard::spec::NEXT_ID;
use kx_module_api::page::Section;
use kx_module_api::ports::{Point, Rect};
use kx_theme::Look;

use crate::ftl;
use crate::shots::area;
use crate::shots::desk::{self, Desk};
use crate::shots::letters::Letters;
use crate::shots::place::STOP;
use crate::shots::rig::Rig;
use crate::shots::shown::View;
use crate::shots::stage::hand::along;
use crate::shots::table::{Lang, Paged, Scene, Spot, Strip};
use crate::shots::window::{Stand, Window, Words};

mod acts;
mod reads;
mod shows;

/// Microseconds in a millisecond.
const MS: i64 = 1_000;
/// When a scene starts, in µs.
pub const START: i64 = 1_000_000;
/// The badge's word while Grab holds something, by its text's key.
const HOLDING: &str = "badge.holding";
/// The board's ids of the keys that change what a click does, and of the one that opens Settings.
const RCLICK: &str = "rclick";
const GRAB: &str = "grab";
const CTRL: &str = "ctrl";
const SETTINGS: &str = "settings";
/// And of the one that shows the shortcuts layer.
const LAYER: &str = "shortcuts";

/// The stage of one scene.
pub struct Dry<'a> {
    rig: &'a Rig<'a>,
    /// Now, in µs.
    pub now: i64,
    /// Where the pointer is.
    pub at: Point,
    /// Each desk since the scene began, with its time.
    pub desks: Vec<(i64, Desk)>,
    /// Where the pointer went, and when.
    pub ways: Vec<(i64, Point)>,
    /// Units between two caps in the look that shows.
    gap: f64,
    /// The width of the badge's word.
    word: i32,
    opened: Option<i64>,
    lit: BTreeSet<String>,
    /// The page of the shortcuts layer, which it keeps while it is hidden.
    page: usize,
    /// Grab holds what the last click took.
    carries: bool,
    /// Where the button went down.
    down: Point,
    /// Where Settings stands, once it is open, and its words.
    settings: Option<Stand>,
    words: Option<Words>,
    /// Its language, and its look as a theme and its mode.
    worn: (String, [String; 2]),
    /// The measured view that shows, and whether the scroll pad has a page and scrolls it.
    view: Option<&'static View>,
    pages: Option<Paged>,
    scrolls: bool,
    /// The strip of small keys still waits for a click by its caret.
    waits: bool,
    /// Where the strip still stands under another window.
    strip: Option<Rect>,
    /// Where the menu of the tray's icon was asked for.
    clicked: Option<Point>,
    /// The scene's box, by which Snip's windows stand.
    pub area: Rect,
}

/// The box around all of `boxes`; none when one is missing.
fn all(boxes: impl Iterator<Item = Option<Rect>>) -> Option<Rect> {
    let all: Option<Vec<Rect>> = boxes.collect();
    all?.into_iter().reduce(area::union)
}

impl<'a> Dry<'a> {
    /// The stage of `scene` in `lang` and `look`, worn as the theme and mode `dress`, on `rig`, and whether its desk is
    /// mirrored.
    pub fn new(
        rig: &'a Rig<'a>,
        scene: &Scene,
        lang: &Lang,
        (look, dress): (&Look, (&str, &str)),
    ) -> Result<(Self, bool), String> {
        let (desk, rtl) = rig.desk(scene, lang, &rig.book(lang)?)?;
        let word = ftl::of(&lang.name, HOLDING)?;
        let at = area::point(rig.place.room, rig.set.table.desk.park);
        let dry = Self {
            rig,
            now: START,
            at,
            desks: vec![(0, desk)],
            ways: vec![(0, at)],
            gap: f64::from(look.gap_px),
            word: rig.badge_book(lang)?.size(&word)?.0,
            opened: None,
            lit: BTreeSet::new(),
            page: 0,
            carries: false,
            down: at,
            settings: None,
            words: rig.words(look, lang)?,
            worn: (lang.name.clone(), [dress.0, dress.1].map(str::to_string)),
            view: None,
            pages: scene.pose.page.clone(),
            scrolls: false,
            waits: scene.pose.strip == Some(Strip::Caret),
            strip: None,
            clicked: None,
            area: Rect::default(),
        };
        Ok((dry, rtl))
    }

    /// The desk now.
    pub fn desk(&self) -> &Desk {
        let (_, last) = &self.desks[self.desks.len() - 1];
        last
    }

    /// The cap of key `id`, or a button of the keyboard, while the keyboard draws it.
    fn key(&self, id: &str) -> Option<Rect> {
        let page = self.lit.contains(LAYER).then_some(self.page);
        let place = &self.rig.place;
        let drawn = place.extra().draws(id, page) && (id != STOP || self.scrolls);
        let own = drawn.then(|| place.key(id, self.gap)).flatten();
        own.or_else(|| self.viewed(&Spot::Id(id.into())))
    }

    /// Refuses what the scene must not leave behind for the next one on the same test build: another page of shortcuts, a
    /// page that scrolls, or the words' menu.
    pub fn left(&self) -> Result<(), String> {
        let left = [
            (
                self.page > 0,
                "the shortcuts on another page than their first",
            ),
            (self.scrolls, "the scroll pad at work"),
            (self.menu(), "the menu of the words open, or its Forget on"),
            (self.asks(), "a panel, a question or a menu open"),
            (self.away(), "the keyboard minimised"),
        ];
        let what = left.into_iter().find(|(is, _)| *is);
        what.map_or(Ok(()), |(_, what)| Err(format!("it leaves {what}")))
    }

    /// Where the app says the badge is: beside the pointer while a mode is on, also where it hides it.
    pub fn badge(&self) -> Option<Rect> {
        let on = [RCLICK, GRAB].iter().any(|id| self.lit.contains(*id));
        let (ring, app) = (&self.rig.ring, self.rig.place.app);
        on.then(|| {
            if self.carries {
                ring.worded(self.at, app, self.word)
            } else {
                ring.badge(self.at, app)
            }
        })
    }

    /// Has the desk answer now, as the real one does.
    fn change(&mut self, f: impl FnOnce(&mut Desk)) {
        desk::answer(&mut self.desks, self.now, f);
    }

    /// The pointer goes to `to` in as many steps as a hand's, and what is held along with it.
    fn to(&mut self, to: Point) {
        let times = &self.rig.set.table.time;
        let step = i64::try_from(times.step_ms).unwrap_or(0) * MS;
        for at in along(times, self.at, to) {
            self.at = at;
            self.now += step;
            self.ways.push((self.now, at));
            self.change(|d| d.moved(at));
        }
    }

    /// Settings and where it stands, while it is open.
    fn open(&self) -> Option<(&Window, &Stand)> {
        self.rig.place.settings.as_ref().zip(self.settings.as_ref())
    }

    /// Where `spot`, a part of Settings, lies while Settings is open.
    fn panel(&self, spot: &Spot) -> Option<Rect> {
        if let Some(at) = self.viewed(spot) {
            return Some(at);
        }
        if let (Spot::Window(title), Some(view)) = (spot, self.view)
            && view.on.title() == Some(title)
        {
            return self.pop();
        }
        let (window, on) = self.open()?;
        match spot {
            Spot::Window(_) => Some(window.at),
            Spot::Part(id) => window.part(id, on),
            Spot::Parts(ids) => all(ids.iter().map(|id| window.part(id, on))),
            Spot::Act(id) => window.part(id, on).map(|row| window.act(row)),
            Spot::Choice(n) => {
                let all = window.choices(on, self.words.as_ref());
                all.get(*n).copied()
            }
            Spot::Button(nth) => window.button(&nth.of, nth.n, on),
            Spot::Buttons(id) => window.buttons(id, on),
            Spot::Between(id) => window.between(id, on),
            _ => None,
        }
    }

    /// Has the app answer a click at `at`, if one of its windows lies there; whether one does.
    fn answers(&mut self, at: Point) -> Result<bool, String> {
        let on = |r: Rect| area::over(r, at);
        if self.pop().is_some_and(on) {
            self.pressed(at);
            return Ok(true);
        }
        let window = self.rig.place.settings.as_ref();
        if let (Some(window), Some(stand)) = (window, self.settings.as_mut())
            && on(window.at)
        {
            window.click(stand, at)?;
            return Ok(true);
        }
        if on(self.rig.place.keyboard) && self.key(SETTINGS).is_some_and(on) {
            self.settings.get_or_insert(Stand::at(Section::ALL[0]));
        }
        if self.key(NEXT_ID).is_some_and(on) {
            self.page = (self.page + 1) % self.rig.place.extra().pages();
        }
        self.pressed(at);
        Ok(on(self.rig.place.keyboard))
    }
}
