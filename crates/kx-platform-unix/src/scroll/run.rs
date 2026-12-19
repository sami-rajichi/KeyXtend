//! One scroll run over a desk of windows: it finds the target as Windows' run does (ADR-0029), and turns the wheel there
//! in whole notches. Nothing here can tell how far a window scrolls, so its reach is unknown and the limit ends a run.

use super::Wheel;
use super::entry::Entry;
use super::owed::Owed;
use kx_module_api::ports::{
    Aim, Dir, Point, Reach, Rect, Screen, ScrollConfig, ScrollError, ScrollRun, TargetId,
};
use kx_platform::screen::{contains, pushed_out};

/// The id of a window the system cannot name, as X11 a native Wayland one.
const UNKNOWN: u32 = 0;

/// A top-level window, and whether it is ours.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Its number, as the system gives it.
    pub id: u32,
    /// Whether it is one of ours.
    pub ours: bool,
}

/// The pointer as the system last saw it.
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Pointer {
    /// Where it is.
    pub at: Point,
    /// Whether a button is down.
    pub pressed: bool,
    /// The window it is on, where the system names it.
    pub on: Option<Found>,
}

impl Pointer {
    /// True while the pointer is on one of our windows.
    fn on_ours(&self) -> bool {
        self.on.is_some_and(|w| w.ours)
    }
}

/// The system a run scrolls on: an adapter's windows and wheel, a fake in tests.
pub trait Desk: Send {
    /// The pointer now; none when the server does not say.
    fn pointer(&self) -> Option<Pointer>;
    /// The topmost window at `at` that takes clicks there; none when there is none.
    fn window(&self, at: Point) -> Option<Found>;
    /// Our shown window that pages, such as an open list.
    fn paging(&self) -> Option<u32>;
    /// Where the pointer last came onto the keyboard.
    fn entry(&self) -> Option<Entry>;
    /// Every screen's work area.
    fn screens(&self) -> Vec<Screen>;
    /// The box of window `id`; none when it went.
    fn bounds(&self, id: u32) -> Option<Rect>;
    /// True while window `id` shows.
    fn shows(&self, id: u32) -> bool;
    /// Turns the wheel `notches` towards `dir` at `to`, the pointer going there from `from` and back in one write;
    /// false when the system refused.
    fn turn(&self, from: Point, to: Point, dir: Dir, notches: u32) -> bool;
}

/// A running scroll on `D`.
pub struct Run<D> {
    desk: D,
    config: ScrollConfig,
    wheel: Wheel,
    owed: Owed,
}

impl<D: Desk> Run<D> {
    /// A run on `desk` as `config` and `wheel` say.
    pub fn new(desk: D, config: ScrollConfig, wheel: Wheel) -> Self {
        Self {
            desk,
            config,
            wheel,
            owed: Owed::default(),
        }
    }

    /// The target under the pointer, or under `at` once the pointer left for our keyboard.
    fn target(&self, at: Point, on_pointer: bool, on: Option<Found>) -> Aim {
        let id = on.map_or(UNKNOWN, |w| w.id);
        Aim {
            at,
            on_pointer,
            area: self.area(id),
            ours: false,
            id: TargetId::new(id.into()),
        }
    }

    /// Where `entry` points outside the keyboard: its own place, or just past the edge it came in over.
    fn outside(&self, entry: Entry) -> Option<Point> {
        if !contains(entry.keyboard, entry.at) {
            return Some(entry.at);
        }
        let screens = self.desk.screens();
        pushed_out(entry.at, entry.keyboard, &screens, self.config.edge_px)
    }

    /// The box to outline for window `id`.
    fn area(&self, id: u32) -> Option<Rect> {
        (id != UNKNOWN).then(|| self.desk.bounds(id)).flatten()
    }
}

/// The window a target names.
fn window(aim: &Aim) -> u32 {
    u32::try_from(aim.id.get()).unwrap_or(UNKNOWN)
}

impl<D: Desk> ScrollRun for Run<D> {
    fn aim(&mut self) -> Result<Aim, ScrollError> {
        let pointer = self.desk.pointer().ok_or(ScrollError::Refused)?;
        if !pointer.on_ours() {
            return Ok(self.target(pointer.at, true, pointer.on));
        }
        // Our open list wins whatever entry was kept, as the pointer may cross the app between the list and the pad.
        if let Some(list) = self.desk.paging() {
            let aim = self.target(
                pointer.at,
                false,
                Some(Found {
                    id: list,
                    ours: true,
                }),
            );
            return Ok(Aim { ours: true, ..aim });
        }
        let entry = self.desk.entry().ok_or(ScrollError::NoTarget)?;
        let at = self.outside(entry).ok_or(ScrollError::NoTarget)?;
        match self.desk.window(at) {
            Some(w) if w.ours => Err(ScrollError::NoTarget),
            on => Ok(self.target(at, false, on)),
        }
    }

    fn turn(&mut self, aim: &Aim, dir: Dir, lines: f64) -> Result<(), ScrollError> {
        let notches = self.owed.take(dir, lines, self.wheel);
        if notches == 0 {
            return Ok(());
        }
        let pointer = self.desk.pointer().ok_or(ScrollError::Refused)?;
        // With a button down the press would go along, and a target under the pointer is gone once ours is there.
        if pointer.pressed || (aim.on_pointer && pointer.on_ours()) {
            return Err(ScrollError::Refused);
        }
        let to = if aim.on_pointer { pointer.at } else { aim.at };
        if self.desk.turn(pointer.at, to, dir, notches) {
            Ok(())
        } else {
            Err(ScrollError::Refused)
        }
    }

    fn reach(&mut self, _: &Aim, _: Dir) -> Reach {
        Reach::Unknown
    }

    fn alive(&mut self, aim: &Aim) -> bool {
        let id = window(aim);
        id == UNKNOWN || self.desk.shows(id)
    }
}

#[cfg(test)]
mod tests;
