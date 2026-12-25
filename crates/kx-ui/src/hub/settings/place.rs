//! Where the Settings window opens and how big, and the rows its page holds (ADR-0064, P15): its saved place moved
//! wholly inside the nearest work area, else that work area's middle, at its size cut to it. A window cannot be dragged
//! back (ADR-0008), so none opens partly off a screen or under the taskbar, and a page holds only the rows that fit.

use super::pages::Room;
use crate::geom::{centre, clamp, fit_in, main_screen, screen_near, whole};
use crate::hub::Hub;
use crate::hub::spots::size;
use kx_module_api::ports::{BASE_DPI, Point, Rect, Screen};
use serde::Serialize;

/// What the page last said fits: the slots of their least height in its room, the slots a note's band takes, and
/// Translate into's languages of that height under its band.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Fit {
    /// The slots that fit.
    pub rows: usize,
    /// The slots a row's note takes.
    pub note: usize,
    /// The languages that fit.
    pub langs: usize,
}

/// Where the Settings window opens, in physical pixels, and its size there, in Qt units.
#[derive(Copy, Clone, Debug, PartialEq, Serialize)]
pub struct SettingsAt {
    /// The left edge.
    pub x: i32,
    /// The top edge.
    pub y: i32,
    /// The width.
    pub w: f64,
    /// The height.
    pub h: f64,
}

impl Hub {
    /// Has the window open `units` wide from now on, though never under `[settings] least_px`, so that no row of it is
    /// mostly empty in the book's pictures; only the gate-only build calls it.
    pub fn settings_width(&self, units: f64) {
        self.window().width = Some(units);
    }

    /// Where a `w` by `h` Settings window (Qt units) opens beside keyboard `over` (physical pixels, `None` while it
    /// hides), and its size there: the saved place moved wholly inside the nearest work area, else the middle of the
    /// keyboard's screen's work area, the main screen's without a keyboard. `None` when there is no screen.
    #[must_use]
    pub fn settings_place(&self, over: Option<Rect>, w: f64, h: f64) -> Option<SettingsAt> {
        let screens = self.ports.screens.work_areas();
        let saved = self.lock().settings.settings_place();
        let screen = match (saved, over) {
            (Some(at), _) => screen_near(at, &screens),
            (None, Some(kb)) => screen_near(centre(kb), &screens),
            (None, None) => main_screen(&screens),
        }?;
        let [w, h] = self.settings_cut(screen, [w, h]);
        let (size, work) = (size(screen, w, h), screen.rect);
        let want = saved.unwrap_or(Point {
            x: mid(work.x, work.w, size.w),
            y: mid(work.y, work.h, size.h),
        });
        Some(SettingsAt {
            x: fit(want.x, work.x, work.w, size.w),
            y: fit(want.y, work.y, work.h, size.h),
            w,
            h,
        })
    }

    /// The page has `room` Qt units for its rows and a note's band is `band` high: it holds the slots of
    /// `[settings.page] slot_least_px` that fit, at least 1, a note takes the slots of this room that hold its band,
    /// and Translate into holds the languages of that height under its band. Gives the slots a page holds now, whose
    /// new count the window reads its view for itself; any other change wakes the view.
    pub fn settings_fit(&self, room: f64, band: f64) -> usize {
        let shape = &self.themes.shape.settings;
        let page_rows = self.lock().settings.page_rows;
        let gap = f64::from(shape.page.slot_px[1]);
        let least = f64::from(shape.page.slot_least_px);
        let count = |v: f64| usize::try_from(whole(v.floor())).unwrap_or(0).max(1);
        let under = room - f64::from(shape.langs.band_px[0]);
        let rows = count((room + gap) / (least + gap));
        // A slot with its gap, as high as the room gives it.
        let per = u32::try_from(page_rows.min(rows).max(1)).unwrap_or(1);
        let slot = (room + gap) / f64::from(per);
        let fit = Fit {
            rows,
            note: usize::try_from(whole((band / slot.max(least + gap)).ceil())).unwrap_or(0),
            langs: count(under / (least + f64::from(shape.lists.row_px[1]))),
        };
        let was = self.room();
        self.window().fit = Some(fit);
        let now = self.room();
        if now.per == was.per && now != was {
            self.settings_woken();
        }
        now.per
    }

    /// How rows fill a page: `[ui] page_rows` slots, or fewer when fewer fit, a choice's cards taking the span the
    /// window draws them with too and a note its band's slots; Arrange's tiles fill the theme's grid, and Translate into
    /// holds the languages that fit. The rows that need more slots are the window's state, which the caller holds.
    pub(super) fn room(&self) -> Room<'static> {
        let shape = &self.themes.shape.settings;
        let span = usize::from(shape.cards.span);
        let rows = self.lock().settings.page_rows;
        let fit = self.window().fit.unwrap_or(Fit {
            rows,
            note: 0,
            langs: rows,
        });
        let tiles = shape.tiles.per_page();
        Room {
            per: rows.min(fit.rows).max(1),
            span,
            tiles,
            note: fit.note,
            langs: rows.min(fit.langs).max(1),
            grown: &[],
        }
    }

    /// `want` Qt units cut to `screen`'s work area less `[settings] edge_px` at each side, in whole units, and never
    /// under `[settings] least_px`; the width the book's pictures ask for comes before `want`'s.
    fn settings_cut(&self, screen: &Screen, want: [f64; 2]) -> [f64; 2] {
        let shape = &self.themes.shape.settings;
        let (edge, least) = (f64::from(shape.edge_px), shape.least_px.map(f64::from));
        let scale = f64::from(screen.dpi) / f64::from(BASE_DPI);
        let room =
            [screen.rect.w, screen.rect.h].map(|v| (f64::from(v) / scale - 2.0 * edge).floor());
        let want = [self.window().width.unwrap_or(want[0]), want[1]];
        [0, 1].map(|i| want[i].min(room[i]).max(least[i]))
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
