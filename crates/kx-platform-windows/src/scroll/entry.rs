//! The point before the keyboard (ADR-0029 decision 4): the newest point of Windows' pointer history outside the
//! keyboard, else the entry point pushed out past the keyboard's nearest edge. Pure; the guard reads the history.

use std::fmt;

use kx_module_api::Redacted;
use kx_module_api::ports::{Point, Rect, Screen};
use kx_platform::screen::{contains, on_screen, pushed_out};

use super::low_word;

/// A history point as `GetMouseMovePointsEx` gives display points: 16-bit words, so above `i16::MAX` is negative.
#[must_use]
pub fn from_history(x: i32, y: i32) -> Point {
    let word = |v| i32::from(low_word(v).cast_signed());
    Point {
        x: word(x),
        y: word(y),
    }
}

/// Point `p` as `GetMouseMovePointsEx` looks it up: each coordinate cut to its low 16 bits.
#[must_use]
pub fn to_history(p: Point) -> (i32, i32) {
    let word = |v| i32::from(low_word(v));
    (word(p.x), word(p.y))
}

/// The newest point of `history` (newest first, as Windows gives it) outside `keyboard` and on a work area of
/// `screens`, so the taskbar and the dead zones between screens are passed over.
pub fn last_outside(
    history: impl IntoIterator<Item = (i32, i32)>,
    keyboard: Rect,
    screens: &[Screen],
) -> Option<Point> {
    outside(history, keyboard, screens).next()
}

/// The points of `history`, newest first, outside `keyboard` and on a work area of `screens`.
fn outside(
    history: impl IntoIterator<Item = (i32, i32)>,
    keyboard: Rect,
    screens: &[Screen],
) -> impl Iterator<Item = Point> {
    history
        .into_iter()
        .map(|(x, y)| from_history(x, y))
        .filter(move |&p| on_screen(screens, p) && !contains(keyboard, p))
}

/// Where the user pointed before the keyboard: the newest `history` point outside it, else `entry` pushed out.
#[must_use]
pub fn target(
    history: &[(i32, i32)],
    entry: Point,
    keyboard: Rect,
    screens: &[Screen],
    edge_px: u32,
) -> Option<Point> {
    last_outside(history.iter().copied(), keyboard, screens)
        .or_else(|| pushed_out(entry, keyboard, screens, edge_px))
}

/// What the guard keeps as the pointer enters the keyboard: the newest history point outside it, and what a push needs
/// when there is none. Its `Debug` hides every point.
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Kept {
    /// The newest history point outside the keyboard and on a work area.
    pub outside: Option<Point>,
    /// Where the pointer entered.
    pub entry: Point,
    /// The keyboard's box then.
    pub keyboard: Rect,
    /// Every history point outside the keyboard lay on our windows, so `after` keeps the last entry.
    ours_only: bool,
}

impl Kept {
    /// Keeps `history`'s newest point outside `keyboard` and on a work area of `screens`, with the entry for a miss.
    #[must_use]
    pub fn new(history: &[(i32, i32)], entry: Point, keyboard: Rect, screens: &[Screen]) -> Self {
        Self::past(history, entry, keyboard, screens, |_| false)
    }

    /// As `new`, passing over the points on our windows (`ours`), such as the banner.
    #[must_use]
    pub fn past(
        history: &[(i32, i32)],
        entry: Point,
        keyboard: Rect,
        screens: &[Screen],
        ours: impl Fn(Point) -> bool,
    ) -> Self {
        let mut seen = false;
        let theirs = outside(history.iter().copied(), keyboard, screens).find(|&p| {
            seen = true;
            !ours(p)
        });
        Self {
            outside: theirs,
            entry,
            keyboard,
            ours_only: seen && theirs.is_none(),
        }
    }

    /// This entry, or `last` when every history point outside the keyboard lay on our windows; a history with no point
    /// outside keeps this entry, which pushes out.
    #[must_use]
    pub fn after(self, last: Option<Self>) -> Self {
        match last {
            Some(last) if self.ours_only => last,
            _ => self,
        }
    }

    /// The point to scroll: the kept one while it is still on a work area of `screens`, else the entry pushed
    /// `edge_px` out onto one.
    #[must_use]
    pub fn target(&self, screens: &[Screen], edge_px: u32) -> Option<Point> {
        let kept = self.outside.filter(|&p| on_screen(screens, p));
        kept.or_else(|| pushed_out(self.entry, self.keyboard, screens, edge_px))
    }
}

/// Shows only whether a history point was kept.
impl fmt::Debug for Kept {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Kept")
            .field("outside", &self.outside.map(Redacted::new))
            .field("entry", &Redacted::new(self.entry))
            .field("keyboard", &Redacted::new(self.keyboard))
            .field("ours_only", &self.ours_only)
            .finish()
    }
}

#[cfg(test)]
mod props;
#[cfg(test)]
mod tests;
