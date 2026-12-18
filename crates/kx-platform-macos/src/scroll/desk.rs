//! The scroll target on macOS: the windows and the pointer read through Core Graphics, and the wheel turned by posted
//! events.

use super::path::ENTRIES;
use super::{TABLE, Table};
use crate::screens::MacScreens;
use crate::windows::{self, Window};
use kx_module_api::ports::{
    Dir, Point, Rect, Screen, ScrollConfig, ScrollError, ScrollRun, ScrollTarget,
};
use kx_platform::screen::contains;
use kx_platform::ui::Screens;
use kx_platform_unix::scroll::{Desk, Entry, Found, Pointer, Run};
use objc2_core_foundation::{CFRetained, CGPoint};
use objc2_core_graphics::{
    CGEvent, CGEventSource, CGEventSourceStateID, CGEventTapLocation, CGEventType, CGMouseButton,
    CGPreflightPostEventAccess, CGScrollEventUnit,
};

/// The buttons that make a move a drag.
const BUTTONS: [CGMouseButton; 3] = [
    CGMouseButton::Left,
    CGMouseButton::Right,
    CGMouseButton::Center,
];
/// The wheel's axes: down the page and across it.
const AXES: u32 = 2;

/// Scrolls the window the user pointed at.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacScroll;

impl ScrollTarget for MacScroll {
    fn open(&self, config: ScrollConfig) -> Result<Box<dyn ScrollRun>, ScrollError> {
        let table = TABLE.as_ref().ok_or(ScrollError::Refused)?;
        Ok(Box::new(Run::new(MacDesk(table), config, table.wheel)))
    }
}

/// The desk of one run.
struct MacDesk(&'static Table);

impl MacDesk {
    /// The front window at `at`, of ours or of an app.
    fn at(&self, all: &[Window], at: Point) -> Option<Found> {
        let takes = |w: &&Window| w.ours() || (0..=self.0.turn.top_layer).contains(&w.layer);
        let front = all.iter().filter(takes).find(|w| contains(w.rect, at))?;
        Some(Found {
            id: front.id,
            ours: front.ours(),
        })
    }
}

/// The box of window `id` while it shows.
fn bounds(id: u32) -> Option<Rect> {
    windows::shown().iter().find(|w| w.id == id).map(|w| w.rect)
}

impl Desk for MacDesk {
    fn pointer(&self) -> Option<Pointer> {
        let at = MacScreens.cursor().ok()?;
        let state = CGEventSourceStateID::CombinedSessionState;
        Some(Pointer {
            at,
            pressed: BUTTONS
                .iter()
                .any(|&b| CGEventSource::button_state(state, b)),
            on: self.window(at),
        })
    }

    fn window(&self, at: Point) -> Option<Found> {
        self.at(&windows::shown(), at)
    }

    fn paging(&self) -> Option<u32> {
        let all = windows::shown();
        ENTRIES.paging(|id| all.iter().any(|w| w.id == id))
    }

    fn entry(&self) -> Option<Entry> {
        let last = ENTRIES.last()?;
        let keyboard = bounds(ENTRIES.watched()?)?;
        Some(Entry { keyboard, ..last })
    }

    fn screens(&self) -> Vec<Screen> {
        MacScreens.work_areas()
    }

    fn bounds(&self, id: u32) -> Option<Rect> {
        bounds(id)
    }

    fn shows(&self, id: u32) -> bool {
        bounds(id).is_some()
    }

    fn turn(&self, from: Point, to: Point, dir: Dir, notches: u32) -> bool {
        CGPreflightPostEventAccess() && self.trip(from, to, dir, notches).is_some()
    }
}

impl MacDesk {
    /// Turns the wheel `turns` towards `dir` at `to`, which takes the pointer there, then brings it back to `from`;
    /// nothing is posted when an event cannot be made. The wheel carries its place, as the window there is found by it.
    fn trip(&self, from: Point, to: Point, dir: Dir, turns: u32) -> Option<()> {
        let [down, across] = self.0.turn.axes(dir, turns);
        let pixels = CGScrollEventUnit::Pixel;
        let wheel = CGEvent::new_scroll_wheel_event2(None, pixels, AXES, down, across, 0)?;
        CGEvent::set_location(Some(&wheel), spot(to));
        let back = if from == to { None } else { Some(moved(from)?) };
        for event in std::iter::once(&wheel).chain(back.as_ref()) {
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(event));
        }
        Some(())
    }
}

/// Point `at` as Core Graphics takes it.
fn spot(at: Point) -> CGPoint {
    CGPoint {
        x: at.x.into(),
        y: at.y.into(),
    }
}

/// The pointer's move to `at`.
fn moved(at: Point) -> Option<CFRetained<CGEvent>> {
    CGEvent::new_mouse_event(None, CGEventType::MouseMoved, spot(at), CGMouseButton::Left)
}
