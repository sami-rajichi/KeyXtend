//! The work area under a new scale (P15): `KWin` writes the desktop's size and the work area still in the old scale,
//! and the area again only once a panel changes it (Plasma 6.6). That held the keyboard in a corner of the screen.
//! Pure, so tested everywhere.

use kx_module_api::ports::Rect;

/// `area` in the pixels of `monitors`. In an old scale it fits the desktop's stated size `desk`, which is not the
/// monitors' own then; in pixels it goes past a smaller stated size, or fits the monitors under a larger one.
#[must_use]
pub(crate) fn settle(area: Rect, desk: &[u32], monitors: &[(Rect, bool)]) -> Rect {
    let boxes = monitors.iter().map(|m| far(m.0));
    let whole = boxes.reduce(|a, b| [a[0].max(b[0]), a[1].max(b[1])]);
    let (Some(whole), &[wide, high]) = (whole, desk) else {
        return area;
    };
    let desk = [wide, high].map(i64::from);
    let fits = |one: [i64; 2], two: [i64; 2]| one[0] <= two[0] && one[1] <= two[1];
    let old = fits(desk, whole) || !fits(far(area), whole);
    if desk == whole || desk.contains(&0) || !fits(far(area), desk) || !old {
        return area;
    }
    scaled(area, desk, whole).unwrap_or(area)
}

/// The far right and bottom edges of `r`.
fn far(r: Rect) -> [i64; 2] {
    [(r.x, r.w), (r.y, r.h)].map(|(at, len)| i64::from(at) + i64::from(len))
}

/// `r` of a desktop of size `from` as it lies in one of size `to`, its edges rounded inwards; `None` past `i32`.
fn scaled(r: Rect, from: [i64; 2], to: [i64; 2]) -> Option<Rect> {
    let near = [(r.x, 0), (r.y, 1)].map(|(v, i)| -(-i64::from(v) * to[i]).div_euclid(from[i]));
    let far = far(r);
    let end = [0, 1].map(|i| (far[i] * to[i]).div_euclid(from[i]));
    let int = |v: i64| i32::try_from(v).ok();
    Some(Rect {
        x: int(near[0])?,
        y: int(near[1])?,
        w: int(end[0] - near[0])?,
        h: int(end[1] - near[1])?,
    })
}

#[cfg(test)]
mod tests;
