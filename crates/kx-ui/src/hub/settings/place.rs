//! Where the Settings window opens (ADR-0064): its saved place, moved so the whole window lies in the nearest work
//! area, else the middle of the keyboard's screen's work area. A window cannot be dragged back (ADR-0008), so none
//! opens partly off a screen or under the taskbar.

use crate::geom::{centre, clamp, fit_in, main_screen, screen_near};
use crate::hub::Hub;
use crate::hub::spots::size;
use kx_module_api::ports::{Point, Rect};

impl Hub {
    /// Where a `w` by `h` Settings window (Qt units) opens beside keyboard `over` (physical pixels, `None` while it
    /// hides): the saved place moved wholly inside the nearest work area, else the middle of the keyboard's screen's
    /// work area, the main screen's without a keyboard. `None` when there is no screen.
    #[must_use]
    pub fn settings_place(&self, over: Option<Rect>, w: f64, h: f64) -> Option<Point> {
        let screens = self.ports.screens.work_areas();
        let saved = self.lock().settings.settings_place();
        let screen = match (saved, over) {
            (Some(at), _) => screen_near(at, &screens),
            (None, Some(kb)) => screen_near(centre(kb), &screens),
            (None, None) => main_screen(&screens),
        }?;
        let (size, work) = (size(screen, w, h), screen.rect);
        let want = saved.unwrap_or(Point {
            x: mid(work.x, work.w, size.w),
            y: mid(work.y, work.h, size.h),
        });
        Some(Point {
            x: fit(want.x, work.x, work.w, size.w),
            y: fit(want.y, work.y, work.h, size.h),
        })
    }
}

/// The start that centres `len` in the span from `start`, `room` long.
fn mid(start: i32, room: i32, len: i32) -> i32 {
    clamp(i64::from(start) + (i64::from(room) - i64::from(len)) / 2)
}

/// `at` moved so `len` from it lies in the span from `start`, `room` long; the start wins when `len` is longer.
fn fit(at: i32, start: i32, room: i32, len: i32) -> i32 {
    let lo = i64::from(start);
    fit_in(i64::from(at), lo, lo + i64::from(room) - i64::from(len))
}
