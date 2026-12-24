//! Where what comes up by itself will stand, as the product places it: a panel and the banner over the keyboard, the strip
//! of small keys by a text, the tray icon's menu by a click, a key's label over its key and the bubble in its corner.

use kx_module_api::ports::{Point, Rect, Strip, anchor, physical};
use kx_theme::Shape;

use super::Place;
use crate::shots::area;
use crate::shots::desk::Desk;
use crate::shots::shown::{Host, View};
use crate::shots::table::Scene;

/// The gaps such a window keeps, in units: a panel's to the keyboard and to the screen's edge, the strip's to its text and
/// a label's to its key; and the bubble's side with its gap to the screen's corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gaps {
    panel: [f64; 2],
    strip: f64,
    tip: f64,
    bubble: [f64; 2],
}

impl Gaps {
    /// Those of the product's `shape`.
    pub fn new(shape: &Shape) -> Self {
        Self {
            panel: shape.panel.gap_px.map(f64::from),
            strip: shape.chips.gap_px.into(),
            tip: shape.tip.gap_px.into(),
            bubble: [shape.extra.bubble_px[0], shape.extra.bubble_px[2]].map(f64::from),
        }
    }
}

impl Place {
    /// How much larger than usual the window of `host` is by the keyboard's own size.
    fn grows(&self, host: Host) -> f64 {
        if host.grows() { self.size } else { 1.0 }
    }

    /// Pixels to a unit of the window of `host`.
    pub fn scale_of(&self, host: Host) -> f64 {
        self.app * self.grows(host)
    }

    /// `units` in whole pixels as the product counts them, at the scale the test build hears of.
    fn px(&self, units: f64) -> i32 {
        physical(units, self.heard.dpi)
    }

    /// Where the bubble stands while the keyboard is minimised.
    pub fn bubble(&self) -> Rect {
        let ([side, gap], work) = (self.gaps.bubble.map(|v| self.px(v)), self.heard.work);
        let (right, end) = (work.x + work.w, work.y + work.h);
        area::rect(right - gap - side, end - gap - side, side, side)
    }

    /// The key on the board under `at`, with `gap` units between two caps.
    pub fn under(&self, at: Point, gap: f64) -> Option<Rect> {
        let keys = self.board.keys.iter().map(|k| k.id.as_str());
        let mut boxes = keys.filter_map(|id| self.key(id, gap));
        boxes.find(|r| area::over(*r, at))
    }

    /// What the window of `view` goes by in `scene`, with its `desk`: the click for the menu, the bar's room for the Voice
    /// panel, else the text that is picked. A key's label goes by the pointer, which the one who plays the scene knows.
    pub fn by(&self, view: &View, scene: &Scene, desk: &Desk) -> Option<Rect> {
        match view.on {
            Host::Menu => {
                let at = area::point(self.room, scene.menu()?);
                Some(area::rect(at.x, at.y, 0, 0))
            }
            Host::Voice => self.bar_of(view),
            _ => desk.picked(),
        }
    }

    /// The box that the dictation bar would take as large as `view` says it may grow.
    pub fn bar_of(&self, view: &View) -> Option<Rect> {
        self.popped(Host::VoiceBar, view.room?, None).ok()
    }

    /// Where the window of `host`, `size` units wide and high, comes up, by what it belongs to: a text for the strip, a
    /// click for the menu, a key for a label, the bar for the Voice panel. By the numbers the product counts with; refused
    /// where it would shrink or move it.
    pub fn popped(&self, host: Host, size: [f64; 2], by: Option<Rect>) -> Result<Rect, String> {
        let (grows, over, work) = (self.grows(host), self.keyboard, self.heard.work);
        let [w, h] = size.map(|units| self.px(units * grows));
        let of = || by.ok_or_else(|| format!("nothing is there for {host:?}"));
        let [gap, edge] = self.gaps.panel.map(|v| self.px(v));
        let at = match host {
            Host::Strip => {
                let (by, gap) = (of()?, self.px(self.gaps.strip * grows));
                let at = anchor(by, by, Strip { w, h, gap }, work, &[over]);
                return Ok(area::rect(at.x, at.y, w, h));
            }
            Host::Bubble => return Ok(self.bubble()),
            Host::Menu => {
                let by = of()?;
                area::rect(by.x, by.y - h, w, h)
            }
            Host::Tip => {
                let by = of()?;
                let up = self.px(self.gaps.tip) + h;
                area::rect(by.x + (by.w - w) / 2, by.y - up, w, h)
            }
            Host::Voice => {
                let by = of()?;
                area::rect(by.x + (by.w - w) / 2, by.y - gap - h, w, h)
            }
            _ if host.snaps() => return Err(format!("{host:?} goes by the part that is taken")),
            _ => {
                // The product goes by the plate, without the corner that hangs over its edge.
                let wide = self.px(self.board.plate.w * self.size);
                area::rect(over.x + (wide - w).div_euclid(2), over.y - gap - h, w, h)
            }
        };
        kept(host, at, area::grown(work, -edge))
    }

    /// The window of `host` at `at`, by what Snip took; refused past the work area, where the product would move it.
    pub fn stands(&self, host: Host, at: Rect) -> Result<Rect, String> {
        kept(host, at, self.heard.work)
    }
}

/// The window of `host` at `at`; refused when it does not lie on `work` whole.
fn kept(host: Host, at: Rect, work: Rect) -> Result<Rect, String> {
    if area::holds(work, at) {
        return Ok(at);
    }
    Err(format!(
        "{host:?} would stand at {at:?}, past the work area {work:?}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::rig::tests::rig;

    #[test]
    fn a_panel_stands_over_the_middle_of_the_keyboard_and_the_strip_under_its_text() {
        let place = &rig("board").place;
        let banner = place
            .popped(Host::Notice, [100.0, 40.0], None)
            .expect("it fits");
        assert_eq!((banner.w, banner.h), (200, 80));
        let mid = |r: Rect| r.x + r.w / 2;
        let bare = place.board.plate;
        let bare = place.over([0.0, 0.0, bare.w, bare.h]);
        assert!((mid(banner) - mid(bare)).abs() <= 1);
        assert!(mid(bare) < mid(place.keyboard), "the corner hangs over");
        assert_eq!(place.keyboard.y - banner.y - banner.h, 20);
        let text = area::rect(600, 100, 90, 30);
        let strip = place.popped(Host::Strip, [60.0, 20.0], Some(text));
        assert_eq!(strip, Ok(area::rect(585, 146, 120, 40)));
        assert!(place.popped(Host::Strip, [60.0, 20.0], None).is_err());
        let tall = place.popped(Host::Clip, [100.0, 900.0], None);
        assert!(tall.is_err_and(|why| why.contains("past the work area")));
        let bar = place.popped(Host::VoiceBar, [100.0, 40.0], None);
        assert_eq!(bar, Ok(banner));
        let panel = place.popped(Host::Voice, [160.0, 60.0], Some(banner));
        let panel = panel.expect("it fits");
        assert_eq!(
            (mid(panel), banner.y - panel.y - panel.h),
            (mid(banner), 20)
        );
    }

    #[test]
    fn the_menu_stands_over_its_click_a_label_over_its_key_and_the_bubble_in_the_corner() {
        let place = &rig("board").place;
        let click = area::rect(300, 400, 0, 0);
        let menu = place.popped(Host::Menu, [100.0, 80.0], Some(click));
        assert_eq!(menu, Ok(area::rect(300, 240, 200, 160)));
        assert!(
            place
                .popped(Host::Menu, [100.0, 300.0], Some(click))
                .is_err()
        );
        let key = place.key("rclick", 4.0).expect("a key");
        let middle = area::point(key, [0.5, 0.5]);
        assert_eq!(place.under(middle, 4.0), Some(key));
        let label = place.popped(Host::Tip, [120.0, 30.0], Some(key));
        let label = label.expect("it fits");
        assert_eq!(key.y - label.y - label.h, 12);
        assert!((label.x + label.w / 2 - middle.x).abs() <= 1);
        let bubble = place.bubble();
        let work = place.heard.work;
        let gap = (
            work.x + work.w - bubble.x - bubble.w,
            work.y + work.h - bubble.y - bubble.h,
        );
        assert_eq!((bubble.w, bubble.h, gap), (92, 92, (24, 24)));
    }
}
