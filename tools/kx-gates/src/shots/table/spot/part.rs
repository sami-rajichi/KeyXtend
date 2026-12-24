//! What names a part of another thing, or the room around one.

use kx_module_api::ports::Rect;
use serde::Deserialize;

use super::{Side, Spot};
use crate::shots::area;

/// Something with room around it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grown {
    /// The thing.
    pub of: Box<Spot>,
    /// App units on each side.
    pub by: u32,
}

impl Grown {
    /// The box `r` of its thing with that room, at `scale` pixels to a unit.
    pub fn around(&self, r: Rect, scale: f64) -> Rect {
        area::grown(r, area::whole(f64::from(self.by) * scale))
    }
}

/// The left or the right half of something.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Half {
    /// The thing.
    pub of: Box<Spot>,
    /// Which half.
    pub side: Side,
}

impl Half {
    /// It on the box `r` of its thing.
    pub fn on(&self, r: Rect) -> Rect {
        let w = r.w / 2;
        let x = match self.side {
            Side::Left => r.x,
            Side::Right => r.x + r.w - w,
        };
        area::rect(x, r.y, w, r.h)
    }
}

/// A button by its place in a part, from the left.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nth {
    /// The part's UI Automation id.
    pub of: String,
    /// How many buttons stand before it.
    pub n: usize,
}

/// A part of a key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Share {
    /// Its id.
    pub of: String,
    /// From where to where across it, in thousandths of its width.
    pub x: [u32; 2],
    /// And down it, in thousandths of its height.
    pub y: [u32; 2],
}

/// The thousandths of a whole.
const WHOLE: u32 = 1000;

impl Share {
    /// It begins before it ends and lies on its key.
    pub fn fits(&self) -> bool {
        let ends = |[from, to]: [u32; 2]| from < to && to <= WHOLE;
        ends(self.x) && ends(self.y)
    }

    /// It on the box `r` of its key.
    pub fn on(&self, r: Rect) -> Rect {
        let at = |v: u32| f64::from(v) / f64::from(WHOLE);
        let from = area::point(r, [at(self.x[0]), at(self.y[0])]);
        let to = area::point(r, [at(self.x[1]), at(self.y[1])]);
        area::rect(from.x, from.y, to.x - from.x, to.y - from.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_is_as_high_as_its_thing_and_ends_with_it() {
        let half = |side| Half {
            of: Box::new(Spot::Item(4)),
            side,
        };
        let row = area::rect(100, 50, 301, 80);
        assert_eq!(half(Side::Left).on(row), area::rect(100, 50, 150, 80));
        assert_eq!(half(Side::Right).on(row), area::rect(251, 50, 150, 80));
        let quit = Spot::Half(half(Side::Left));
        assert!(quit.of_panel() && quit.worded() && quit.bare() == &Spot::Item(4));
    }

    #[test]
    fn a_part_of_a_key_lies_on_it_by_thousandths() {
        let share = |x, y| Share {
            of: "lang".into(),
            x,
            y,
        };
        let key = area::rect(100, 50, 300, 80);
        let left = share([0, 333], [0, 1000]);
        assert_eq!(left.on(key), area::rect(100, 50, 100, 80));
        assert_eq!(
            share([500, 1000], [250, 750]).on(key),
            area::rect(250, 70, 150, 40)
        );
        assert!(left.fits() && !share([333, 333], [0, 1]).fits());
        assert!(!share([0, 1001], [0, 1]).fits());
    }
}
