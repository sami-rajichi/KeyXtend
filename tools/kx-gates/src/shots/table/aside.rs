//! Where a mark lies that is no thing itself: on the ground beside a panel's button, under a small key, or in the room
//! that a row's words leave free.

use std::collections::BTreeMap;

use kx_module_api::ports::Rect;
use serde::Deserialize;

use super::Spot;
use crate::shots::area::{self, whole};

/// `[aside]`: the numbers of such marks, and of the room between the two parts of a picture.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aside {
    /// App units of the page's ground between the two parts of a picture that leaves out what lies between them.
    pub out: f64,
    /// App units between a row's words and the mark in the room they leave free.
    pub free: f64,
    /// App units at a row's left end that its tick and its small picture take.
    pub lead: f64,
    /// The places beside a thing, by the name a scene gives.
    pub lies: BTreeMap<String, Lie>,
}

/// A thin box beside a thing, in app units.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lie {
    /// Across it goes by the edges of the window that holds the thing.
    #[serde(default)]
    pub panel: bool,
    /// The point it goes by, as shares of the thing.
    pub at: [f64; 2],
    /// How far its upper left corner is from there.
    pub by: [f64; 2],
    /// Its width and height; as wide as the thing where the width is 0.
    pub size: [f64; 2],
}

/// A thing with the name of the place beside it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct By {
    /// The thing.
    pub of: Box<Spot>,
    /// The place, as `[aside.lies]` names it.
    pub lies: String,
}

/// The room in a row that its words leave free, on their wider side.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Free {
    /// The row's UI Automation id.
    pub of: String,
    /// Only beside this line of its words, from 0, and as high as that.
    #[serde(default)]
    pub line: Option<usize>,
    /// No wider than so many app units.
    #[serde(default)]
    pub wide: Option<u32>,
}

impl Lie {
    /// It beside `thing` in the window `panel`, at `scale` pixels to a unit.
    pub fn beside(&self, thing: Rect, panel: Rect, scale: f64) -> Rect {
        let px = |units: f64| whole(units * scale);
        let across = area::point(if self.panel { panel } else { thing }, self.at).x;
        let down = area::point(thing, self.at).y;
        let wide = if self.size[0] > 0.0 {
            px(self.size[0])
        } else {
            thing.w
        };
        area::rect(
            across + px(self.by[0]),
            down + px(self.by[1]),
            wide,
            px(self.size[1]),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUTTON: Rect = Rect {
        x: 700,
        y: 100,
        w: 80,
        h: 40,
    };
    const PANEL: Rect = Rect {
        x: 200,
        y: 50,
        w: 600,
        h: 400,
    };

    #[test]
    fn a_mark_lies_beside_the_window_at_the_middle_of_its_button_or_right_under_that() {
        let lie = Lie {
            panel: true,
            at: [1.0, 0.5],
            by: [10.0, 0.0],
            size: [20.0, 4.0],
        };
        assert_eq!(lie.beside(BUTTON, PANEL, 2.0), area::rect(820, 120, 40, 8));
        let under = Lie {
            panel: false,
            at: [0.0, 1.0],
            by: [0.0, 12.0],
            size: [0.0, 4.0],
        };
        assert_eq!(
            under.beside(BUTTON, PANEL, 1.5),
            area::rect(700, 158, 80, 6)
        );
    }
}
