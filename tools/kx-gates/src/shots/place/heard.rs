//! What the test build hears of the screen (`apps/keyxtend/src/posed/drawn.rs`): the scale it is drawn at, by which the
//! product places what comes up, and room for a keyboard that hangs past the work area, which the product would move back.

use kx_mod_keyboard::place::{Extent, room, start};
use kx_module_api::ports::{Point, Rect, Screen as Work};

use super::{Place, Screen};
use crate::shots::area::whole;

/// The percent of its usual size that draws nothing larger.
const USUAL: u32 = 100;

/// `screen` at the scale of a test build drawn at `percent` of its usual size, in whole dots per inch as that counts it.
pub(super) fn told(screen: Screen, percent: u32) -> Screen {
    Screen {
        dpi: (screen.dpi * percent + USUAL / 2) / USUAL,
        ..screen
    }
}

impl Place {
    /// The screen as the test build hears of it.
    pub fn heard(&self) -> Screen {
        self.heard
    }

    /// How far the keyboard hangs past the right and the lower edge of the work area, and a unit more, as the product rounds
    /// for itself; none for one that lies on it.
    pub fn past(&self) -> Option<[i32; 2]> {
        let (kb, work, more) = (self.keyboard, self.heard.work, whole(self.app));
        let over = [kb.x + kb.w - work.x - work.w, kb.y + kb.h - work.y - work.h];
        let past = over.map(|v| if v > 0 { v + more } else { 0 });
        (past != [0; 2]).then_some(past)
    }

    /// Refuses a place to which the product would not bring the keyboard, whose corner hangs `overhang` units past its plate
    /// at size 1, or where it would open Settings smaller.
    pub(super) fn keeps(&self, overhang: f64) -> Result<(), String> {
        let unit = Extent {
            plate: (self.board.plate.w, self.board.plate.h),
            overhang,
        };
        let ([right, down], work) = (self.past().unwrap_or_default(), self.heard.work);
        let heard = Work {
            rect: Rect {
                w: work.w + right,
                h: work.h + down,
                ..work
            },
            dpi: self.heard.dpi,
            primary: true,
        };
        let at = Point {
            x: self.keyboard.x,
            y: self.keyboard.y,
        };
        let goes = start(Some(at), unit.scale(self.size), &[heard]);
        let whole = room(unit.whole(), &heard).is_some_and(|most| most >= self.size);
        if !whole || goes != Some(at) {
            return Err(format!(
                "the product would move or shrink the keyboard at {at:?} to {goes:?}"
            ));
        }
        match &self.settings {
            Some(window) if window.cut(work) => Err(format!(
                "the product would open Settings smaller than {:?}",
                window.size
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod stands;
#[cfg(test)]
mod tests;
