//! What Snip takes in a scene: its windows lie over a frozen picture of the scene's box, which holds our own ground alone.

use kx_module_api::ports::{BASE_DPI, Rect};
use serde::Deserialize;

use crate::shots::area::{self, whole};
use crate::shots::pose::Under;
use crate::shots::shown::Units;

/// `scene.snap`: the boxes in app units from the upper left corner of the scene's own, in every language alike.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snap {
    /// The part that is taken.
    pub part: Units,
    /// Where the editor opens.
    #[serde(default)]
    pub editor: Option<Units>,
    /// The words that are marked on the desk lie under a cover, which reaches so many units past them.
    #[serde(default)]
    pub cover: Option<f64>,
}

impl Snap {
    /// What lies under Snip's windows, with the scene's box at `area`, `app` pixels to a unit and what is `marked` there.
    pub fn under(&self, area: Rect, app: f64, marked: Option<Rect>) -> Under {
        let at = |units: Units| {
            let [x, y, w, h] = units.map(|v| whole(v * app));
            area::moved(area::rect(x, y, w, h), area.x, area.y)
        };
        let cover = self.cover.zip(marked);
        Under {
            screen: area,
            dpi: whole(f64::from(BASE_DPI) * app).unsigned_abs(),
            part: at(self.part),
            editor: self.editor.map(at),
            cover: cover.map(|(past, r)| area::grown(r, whole(past * app))),
        }
    }

    /// Its part lies in a box of `size` units, and each of its boxes holds something.
    pub fn fits(&self, size: [u32; 2]) -> bool {
        let [x, y, w, h] = self.part;
        let inside = x >= 0.0 && y >= 0.0 && x + w <= size[0].into() && y + h <= size[1].into();
        let holds = |[_, _, w, h]: Units| w > 0.0 && h > 0.0;
        inside && holds(self.part) && self.editor.is_none_or(holds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_boxes_count_from_the_scenes_own_and_the_cover_from_the_marked_words() {
        let snap = Snap {
            part: [10.0, 20.0, 100.0, 40.0],
            editor: Some([-4.0, 8.0, 200.0, 120.0]),
            cover: Some(2.0),
        };
        let marked = area::rect(700, 330, 60, 24);
        let under = snap.under(area::rect(600, 300, 400, 200), 1.5, Some(marked));
        let want = Under {
            screen: area::rect(600, 300, 400, 200),
            dpi: 144,
            part: area::rect(615, 330, 150, 60),
            editor: Some(area::rect(594, 312, 300, 180)),
            cover: Some(area::rect(697, 327, 66, 30)),
        };
        assert_eq!(under, want);
        assert_eq!(snap.under(under.screen, 1.5, None).cover, None);
        assert!(snap.fits([110, 60]) && !snap.fits([109, 60]) && !snap.fits([110, 59]));
        let none = Snap {
            editor: Some([0.0; 4]),
            ..snap
        };
        assert!(!none.fits([110, 60]));
    }
}
