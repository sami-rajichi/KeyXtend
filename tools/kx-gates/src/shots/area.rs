//! Boxes and points on the screen, in whole physical pixels.

use kx_module_api::ports::{Point, Rect};
use windows::Win32::Foundation::RECT;

use super::table::At;

/// `v` as a whole number, stopping at the ends of the range.
#[allow(
    clippy::cast_possible_truncation,
    reason = "`as` stops at the ends of the range and gives 0 for NaN."
)]
pub fn whole(v: f64) -> i32 {
    v.round() as i32
}

/// `v` as a length for a buffer, 0 when negative.
pub fn len(v: i32) -> usize {
    usize::try_from(v).unwrap_or(0)
}

/// `v` as a coordinate, stopping at the end of the range.
pub fn coord(v: usize) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

/// The box from `(x, y)` that is `w` wide and `h` high.
pub fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

/// `r` as Windows' own box.
pub fn from_win(r: &RECT) -> Rect {
    rect(r.left, r.top, r.right - r.left, r.bottom - r.top)
}

/// The point at the shares `at` of `r`'s width and height.
pub fn point(r: Rect, at: At) -> Point {
    Point {
        x: r.x + whole(f64::from(r.w) * at[0]),
        y: r.y + whole(f64::from(r.h) * at[1]),
    }
}

/// `r` grown by `by` on every side.
pub fn grown(r: Rect, by: i32) -> Rect {
    rect(r.x - by, r.y - by, r.w + 2 * by, r.h + 2 * by)
}

/// `r` moved by `(dx, dy)`.
pub fn moved(r: Rect, dx: i32, dy: i32) -> Rect {
    rect(r.x + dx, r.y + dy, r.w, r.h)
}

/// `p` moved by `(dx, dy)`.
pub fn moved_point(p: Point, dx: i32, dy: i32) -> Point {
    Point {
        x: p.x + dx,
        y: p.y + dy,
    }
}

/// `r` seen from the corner of `from`.
pub fn within(r: Rect, from: Rect) -> Rect {
    moved(r, -from.x, -from.y)
}

/// The box around `a` and `b`.
pub fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let (right, bottom) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    rect(x, y, right - x, bottom - y)
}

/// The room between `a` and `b`, two boxes of one row from the left.
pub fn between(a: Rect, b: Rect) -> Rect {
    rect(a.x + a.w, a.y, b.x - a.x - a.w, a.h)
}

/// The part of `a` inside `b`; none when they do not meet.
pub fn meet(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (right, bottom) = ((a.x + a.w).min(b.x + b.w), (a.y + a.h).min(b.y + b.h));
    (right > x && bottom > y).then(|| rect(x, y, right - x, bottom - y))
}

/// `inner` lies whole in `outer`.
pub fn holds(outer: Rect, inner: Rect) -> bool {
    meet(outer, inner) == Some(inner)
}

/// Each side of `a` lies within `by` pixels of the same side of `b`.
pub fn close(a: Rect, b: Rect, by: i32) -> bool {
    let sides = |r: Rect| [r.x, r.y, r.x + r.w, r.y + r.h];
    let pairs = sides(a).into_iter().zip(sides(b));
    pairs.into_iter().all(|(a, b)| (a - b).abs() <= by)
}

/// `p` lies in `r`; its right and lower edges do not count.
pub fn over(r: Rect, p: Point) -> bool {
    (r.x..r.x + r.w).contains(&p.x) && (r.y..r.y + r.h).contains(&p.y)
}

/// The box `side` wide and high around `p`.
pub fn around(p: Point, side: i32) -> Rect {
    rect(p.x - side / 2, p.y - side / 2, side, side)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_meet_join_and_hold_each_other() {
        let (a, b) = (rect(0, 0, 10, 10), rect(5, 6, 10, 10));
        assert_eq!(meet(a, b), Some(rect(5, 6, 5, 4)));
        assert_eq!(union(a, b), rect(0, 0, 15, 16));
        assert_eq!(between(a, rect(40, 0, 10, 10)), rect(10, 0, 30, 10));
        assert_eq!(
            meet(a, rect(10, 0, 5, 5)),
            None,
            "edges that touch do not meet"
        );
        assert!(holds(a, rect(2, 2, 8, 8)) && !holds(a, b));
        assert!(over(a, Point { x: 9, y: 9 }) && !over(a, Point { x: 10, y: 9 }));
    }

    #[test]
    fn a_share_gives_the_point_of_a_box_and_a_box_goes_around_a_point() {
        let r = rect(100, 200, 68, 84);
        assert_eq!(point(r, [0.5, 0.7]), Point { x: 134, y: 259 });
        assert_eq!(
            around(Point { x: 134, y: 259 }, 152),
            rect(58, 183, 152, 152)
        );
        assert_eq!(within(r, rect(90, 190, 5, 5)), rect(10, 10, 68, 84));
    }

    #[test]
    fn numbers_past_the_range_stop_at_its_ends() {
        assert_eq!((whole(1e12), whole(f64::NAN), len(-3)), (i32::MAX, 0, 0));
    }
}
