//! Where the pointer is, as the hook follows it: where the hand put it and where it shows, which differ while the engine
//! holds a move back; a tablet's axes scaled onto the screens and back. Pure, so every system tests it.

use kx_module_api::ports::{Point, Rect};

/// A tablet's two ranges and the screen box they span.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Scale {
    x: (i32, i32),
    y: (i32, i32),
    screen: Rect,
}

impl Scale {
    /// Axes from `x.0` to `x.1` and `y.0` to `y.1` over `screen`.
    pub(super) const fn new(x: (i32, i32), y: (i32, i32), screen: Rect) -> Self {
        Self { x, y, screen }
    }

    /// The screen place of `v` on axis range `r` over `len` pixels from `from`.
    fn onto(v: i32, r: (i32, i32), from: i32, len: i32) -> i32 {
        let (span, last) = (i64::from(r.1) - i64::from(r.0), i64::from(len) - 1);
        if span <= 0 || last <= 0 {
            return from;
        }
        let part = (i64::from(v) - i64::from(r.0)).clamp(0, span);
        let px = (part * last + span / 2) / span;
        from.saturating_add(i32::try_from(px).unwrap_or(i32::MAX))
    }

    /// The axis value of screen place `p` on range `r` over `len` pixels from `from`.
    fn back(p: i32, r: (i32, i32), from: i32, len: i32) -> i32 {
        let (span, last) = (i64::from(r.1) - i64::from(r.0), i64::from(len) - 1);
        if span <= 0 || last <= 0 {
            return r.0;
        }
        let part = (i64::from(p) - i64::from(from)).clamp(0, last);
        let v = i64::from(r.0) + (part * span + last / 2) / last;
        i32::try_from(v).unwrap_or(r.1)
    }
}

/// How an act moves the pointer: by steps on a mouse, to axis values on a tablet.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Step {
    By { dx: i32, dy: i32 },
    To { x: i32, y: i32 },
}

/// The pointer as the hook follows it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Place {
    /// Where the hand put it.
    hand: Point,
    /// Where it shows, from what passed and what the hook wrote.
    shows: Point,
}

impl Place {
    /// A pointer that stands at `p`.
    pub(super) const fn at(p: Point) -> Self {
        Self { hand: p, shows: p }
    }

    /// The hand moved it by `dx`, `dy`; gives where it stands now.
    pub(super) fn moved(&mut self, dx: i32, dy: i32) -> Point {
        self.hand.x = self.hand.x.saturating_add(dx);
        self.hand.y = self.hand.y.saturating_add(dy);
        self.hand
    }

    /// A tablet put it at axis values `x` and `y` under `scale`, an axis not named staying; gives where it stands.
    pub(super) fn placed(
        &mut self,
        scale: Option<&Scale>,
        x: Option<i32>,
        y: Option<i32>,
    ) -> Point {
        if let Some(s) = scale {
            let r = s.screen;
            if let Some(x) = x {
                self.hand.x = Scale::onto(x, s.x, r.x, r.w);
            }
            if let Some(y) = y {
                self.hand.y = Scale::onto(y, s.y, r.y, r.h);
            }
        }
        self.hand
    }

    /// The hand's last move passed, so the pointer shows where the hand put it.
    pub(super) fn shown(&mut self) {
        self.shows = self.hand;
    }

    /// The step that brings the pointer from where it shows to `at`, on a tablet under `scale`; it then shows there.
    pub(super) fn to(&mut self, scale: Option<&Scale>, at: Point) -> Step {
        let step = match scale {
            Some(s) => Step::To {
                x: Scale::back(at.x, s.x, s.screen.x, s.screen.w),
                y: Scale::back(at.y, s.y, s.screen.y, s.screen.h),
            },
            None => Step::By {
                dx: at.x.saturating_sub(self.shows.x),
                dy: at.y.saturating_sub(self.shows.y),
            },
        };
        self.shows = at;
        step
    }

    /// Where the hand put the pointer.
    pub(super) const fn hand(&self) -> Point {
        self.hand
    }

    /// The pointer stands at `p`, as the X server just said.
    pub(super) fn sync(&mut self, p: Point) {
        (self.hand, self.shows) = (p, p);
    }
}
