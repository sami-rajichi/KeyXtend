//! Holds a picture against its film: what came to its place after the film began must have changed the screen there by
//! the picture's time, so no mark names what nobody sees yet, and the ring is measured by what it drew.

use kx_module_api::ports::Rect;

use super::area;
use super::compose::Played;
use super::desk::{self, Desk};
use super::film::Film;
use super::moment::{Clocks, Miss, Pick, us};
use super::play::Look;
use super::table::Spot;

/// At least `share` of the width and height of `place` was drawn.
fn covers(drawn: Rect, place: Rect, share: f64) -> bool {
    let most = |drawn: i32, side: i32| f64::from(drawn) >= f64::from(side) * share;
    most(drawn.w, place.w) && most(drawn.h, place.h)
}

/// When the menu that the hold's right-click opened was on the screen: the first picture of `film` in which the `shown`
/// share of what the film sees of it was drawn. None when the hold never fired.
pub fn fired(
    film: &Film,
    desks: &[(i64, Desk)],
    clocks: &Clocks,
    shown: f64,
) -> Result<Option<i64>, Miss> {
    let Some(clicked) = clocks.clicked_us else {
        return Ok(None);
    };
    let menu = desk::at(desks, clicked).and_then(|d| d.whole_of(&Spot::Menu));
    let menu = menu.ok_or_else(|| Miss::end("the right-click opened no menu on the desk"))?;
    let menu = area::meet(menu, film.area)
        .ok_or_else(|| Miss::end("the menu opened outside the filmed box"))?;
    let before = film.showing(clicked - 1).unwrap_or(0);
    let mut drawn = film.drawn(menu, before);
    let there = drawn.find(|(_, r)| covers(*r, menu, shown));
    let at = there.and_then(|(n, _)| film.at_us(n));
    at.map(Some)
        .ok_or_else(|| Miss::hole("the menu opened but never came onto the filmed screen"))
}

impl Played<'_> {
    /// The time right before `spot`, which lies at `place` in the picture `p`, came there or, when it grew into its
    /// place as a marking does, before its first piece did; none when it lay there before the film began.
    fn before(&self, spot: &Spot, place: Rect, p: &Pick) -> Option<i64> {
        let there = |r: &Option<Rect>| r.is_some_and(|r| area::close(r, place, self.off_by));
        let whole = area::grown(place, self.off_by);
        let within = |r: &Option<Rect>| r.is_some_and(|r| area::holds(whole, r));
        let clocks = &self.take.clocks;
        match spot {
            Spot::Ring => clocks
                .pressed_us
                .map(|t| t + us(self.speeds.ring_after, 1.0) - 1),
            Spot::Burst => clocks.clicked_us.map(|t| t - 1),
            _ if spot.of_app() => {
                let at = |l: &Look| l.parts.get(spot).map(|s| s.at);
                self.take.without(p.wanted_us, |l| there(&at(l)))
            }
            _ => {
                let by_then = self.desks.iter().take_while(|(t, _)| *t <= p.wanted_us);
                let all: Vec<_> = by_then.map(|(t, d)| (*t, d.whole_of(spot))).collect();
                let other = all.iter().rposition(|(_, r)| !within(r))?;
                all.get(other + 1).map(|(t, _)| t - 1)
            }
        }
    }

    /// The box around all that changed in `within` after `before_us`, up to the picture `p`; none when nothing did.
    fn drawn(&self, within: Rect, before_us: i64, p: &Pick) -> Option<Rect> {
        let from = self.film.showing(before_us)?;
        let mut all = self.film.drawn(within, from);
        let by_then = all.by_ref().take_while(|(n, _)| *n <= p.index);
        by_then.last().map(|(_, r)| r).filter(|r| r.w > 0)
    }

    /// What the film sees of the window of the app that holds `part` in the picture `p`, and when that was not there last.
    fn window(&self, part: Rect, p: &Pick) -> Option<(Rect, Option<i64>)> {
        let look = self.take.look(p.wanted_us)?;
        let window = *look.windows.iter().find(|w| area::holds(**w, part))?;
        let there = |l: &Look| {
            let mut all = l.windows.iter();
            all.any(|w| area::close(*w, window, self.off_by))
        };
        let seen = area::meet(window, self.film.area)?;
        Some((seen, self.take.without(p.wanted_us, there)))
    }

    /// `spot`, which lies at `place` in the picture `p`, is really on the screen there. A part of a panel counts by its
    /// whole window: a page of it may show the same button at the same place as the page before. A key that took another's
    /// place on the keyboard counts by any change there, as its cap may stay and only the sign on it be new.
    pub fn shows(&self, spot: &Spot, place: Rect, p: &Pick) -> bool {
        let (place, before) = if spot.of_panel() {
            let Some(window) = self.window(place, p) else {
                return false;
            };
            window
        } else {
            (place, self.before(spot, place, p))
        };
        let Some(before_us) = before else {
            return true;
        };
        let drawn = self.drawn(place, before_us, p);
        drawn.is_some_and(|r| spot.of_keys() || covers(r, place, self.shown))
    }

    /// The box around all that the ring drew from its start up to the picture `p`; it starts at its full size. None
    /// when it drew nothing.
    pub fn ring_drawn(&self, p: &Pick) -> Option<Rect> {
        let place = self.place(&Spot::Ring, p, true)?;
        // Only around the ring, as a key or a clock elsewhere may change meanwhile, and wide enough to show one too large.
        let near = area::grown(place, place.w / 2);
        self.drawn(near, self.before(&Spot::Ring, place, p)?, p)
    }
}
