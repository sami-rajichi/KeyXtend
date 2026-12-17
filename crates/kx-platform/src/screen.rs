//! Boxes and points on the screens, and the point just outside our keyboard, where a scroll aims when the pointer came
//! onto the keyboard from an unknown place (ADR-0029). Pure, so every adapter shares it.

use kx_module_api::ports::{Point, Rect, Screen};

/// The edges of `r` (left, top, right, bottom); a far edge stops at the end of the range.
#[must_use]
pub fn edges(r: Rect) -> [i32; 4] {
    [r.x, r.y, r.x.saturating_add(r.w), r.y.saturating_add(r.h)]
}

/// True when `p` lies inside `r`; the far edges are outside.
#[must_use]
pub fn contains(r: Rect, p: Point) -> bool {
    let [left, top, right, bottom] = edges(r);
    (left..right).contains(&p.x) && (top..bottom).contains(&p.y)
}

/// True when `p` lies on the work area of one of `screens`.
#[must_use]
pub fn on_screen(screens: &[Screen], p: Point) -> bool {
    screens.iter().any(|s| contains(s.rect, p))
}

/// `entry` pushed `edge_px` (one pixel at least) past an edge of `keyboard`, trying the nearest edge first; the first
/// push that lands on a work area of `screens` wins, and none when no push does.
#[must_use]
pub fn pushed_out(entry: Point, keyboard: Rect, screens: &[Screen], edge_px: u32) -> Option<Point> {
    let push = Push {
        entry: [entry.x, entry.y].map(i64::from),
        kb: edges(keyboard).map(i64::from),
        by: i64::from(edge_px.max(1)),
    };
    let mut sides = Side::ALL;
    sides.sort_by_key(|&side| push.gap(side));
    sides
        .into_iter()
        .filter_map(|side| push.past(side))
        .find(|&p| on_screen(screens, p) && !contains(keyboard, p))
}

/// A side of the keyboard.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Top,
    Right,
    Bottom,
}

impl Side {
    /// Every side, in the order ties go.
    const ALL: [Self; 4] = [Self::Left, Self::Top, Self::Right, Self::Bottom];

    /// The axis this side crosses: 0 for x, 1 for y, as an index into a point and into a box's near edges.
    const fn axis(self) -> usize {
        match self {
            Self::Left | Self::Right => 0,
            Self::Top | Self::Bottom => 1,
        }
    }

    /// True for the left and top sides, which face the axis' start.
    const fn near(self) -> bool {
        matches!(self, Self::Left | Self::Top)
    }
}

/// One push: the entry point, the keyboard's edges (left, top, right, bottom) and the distance, all wide enough that
/// no sum overflows.
struct Push {
    entry: [i64; 2],
    kb: [i64; 4],
    by: i64,
}

impl Push {
    /// The first pixel outside the keyboard past `side`, and the outward step there.
    const fn out(&self, side: Side) -> (i64, i64) {
        let axis = side.axis();
        if side.near() {
            (self.kb[axis] - 1, -1)
        } else {
            (self.kb[axis + 2], 1)
        }
    }

    /// How far the entry point lies inside `side`; below 0 when it is already past it.
    const fn gap(&self, side: Side) -> i64 {
        let (out, step) = self.out(side);
        (self.entry[side.axis()] - out) * -step - 1
    }

    /// The point `by` past `side`, with the entry's other coordinate; none past the ends of the pixel range.
    fn past(&self, side: Side) -> Option<Point> {
        let (out, step) = self.out(side);
        let mut p = self.entry;
        p[side.axis()] = out + step * (self.by - 1);
        let [x, y] = p.map(|v| i32::try_from(v).ok());
        Some(Point { x: x?, y: y? })
    }
}

#[cfg(test)]
mod tests;
