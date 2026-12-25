//! The parts of the round pad as `DPad.qml` and `Stop.qml` draw them: each arrow's box for screen readers around its sign,
//! and Stop in the middle, which shows only while the pad scrolls.

use kx_mod_keyboard::geom::Area;
use kx_theme::Shape;

/// The parts' UI Automation ids: the arrows and Stop.
const UP: &str = "dpad.up";
const DOWN: &str = "dpad.down";
const LEFT: &str = "dpad.left";
const RIGHT: &str = "dpad.right";
pub const STOP: &str = "dpad.stop";
pub const IDS: [&str; 5] = [UP, DOWN, LEFT, RIGHT, STOP];

/// The pad, in units at size 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pad {
    /// Its cell.
    pub cell: Area,
    /// How far in from its edge the disc in its middle begins, and Stop in that, as shares of its width.
    hub: f64,
    stop: f64,
    /// Where an arrow's sign lies between the disc and the pad's edge.
    reach: f64,
}

impl Pad {
    /// The pad in `cell` with the numbers in `shape`.
    pub fn new(cell: Area, shape: &Shape) -> Self {
        let shape = &shape.dpad;
        Self {
            cell,
            hub: shape.hub.into(),
            stop: shape.stop.into(),
            reach: shape.reach.into(),
        }
    }

    /// The box of its part `id` with `gap` units between caps.
    pub fn part(&self, id: &str, gap: f64) -> Option<Area> {
        let own = self.cell.grow(-gap / 2.0);
        if id == STOP {
            return Some(own.grow(-own.w * self.stop));
        }
        let half = own.w / 2.0;
        let disc = half * (1.0 - 2.0 * self.hub);
        let out = disc + self.reach * (half - disc);
        // Half as deep as the nearer of the disc and the edge lets it, and as wide as the next arrow's box does.
        let deep = (out - disc).min(half - out);
        let wide = out - deep;
        let ([dx, dy], [w, h]) = match id {
            UP => ([0.0, -out], [wide, deep]),
            DOWN => ([0.0, out], [wide, deep]),
            LEFT => ([-out, 0.0], [deep, wide]),
            RIGHT => ([out, 0.0], [deep, wide]),
            _ => return None,
        };
        Some(Area {
            x: own.x + half + dx - w,
            y: own.y + half + dy - h,
            w: 2.0 * w,
            h: 2.0 * h,
        })
    }
}

#[cfg(test)]
mod tests {
    use kx_theme::Themes;

    use super::*;

    const DPAD: &str = include_str!("../../../../../../crates/kx-ui/qml/DPad.qml");

    #[test]
    fn the_parts_are_named_as_the_product_names_them() {
        assert!(DPAD.contains("res.uid(\"dpad\", arrow.modelData.id)"));
        for id in IDS {
            let (_, part) = id.split_once('.').expect("a group and a part");
            assert!(DPAD.contains(&format!("\"{part}\"")), "{id}");
        }
    }

    #[test]
    fn stop_lies_in_the_middle_of_four_boxes_that_do_not_meet() {
        let shape = Themes::shipped().expect("themes").shape;
        let cell = Area {
            x: 100.0,
            y: 50.0,
            w: 74.0,
            h: 74.0,
        };
        let pad = Pad::new(cell, &shape);
        let at = |id| pad.part(id, 4.0).expect(id);
        let ends = |r: Area| [r.x, r.y, r.x + r.w, r.y + r.h].map(|v| (v * 100.0).round() / 100.0);
        let stop = ends(at(STOP));
        assert_eq!(stop, [127.2, 77.2, 146.8, 96.8]);
        let [up, down, left, right] = [UP, DOWN, LEFT, RIGHT].map(|id| ends(at(id)));
        assert!(up[3] <= stop[1] && down[1] >= stop[3]);
        assert!(left[2] <= stop[0] && right[0] >= stop[2]);
        assert!((up[1] - 52.0).abs() < 0.01 && (right[2] - 172.0).abs() < 0.01);
        assert!(up[2] <= right[0] && left[2] <= up[0], "{up:?} {right:?}");
        assert_eq!(pad.part("dpad.none", 4.0), None);
    }
}
