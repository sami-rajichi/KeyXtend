//! What the steps of a scene do on the made-up stage, and what they find there.

use kx_module_api::ports::{Point, Rect};

use super::{CTRL, Dry, GRAB, all};
use crate::shots::area;
use crate::shots::desk::Mods;
use crate::shots::moment::us;
use crate::shots::play::{Stage, target};
use crate::shots::pointer::Shape;
use crate::shots::shown::View;
use crate::shots::table::{Land, Say, Spot, Turn, Until};

/// How long each act but a way of the pointer takes, in µs.
const ACT: i64 = 10_000;
/// How long the screen rests in a `still` step, in µs.
const REST: i64 = 500_000;

impl Stage for Dry<'_> {
    fn now_us(&self) -> i64 {
        self.now
    }

    fn check(&self) -> Result<(), String> {
        Ok(())
    }

    fn find(&self, spot: &Spot) -> Result<Option<Rect>, String> {
        let point = |p: Point| Some(area::rect(p.x, p.y, 0, 0));
        let (place, park) = (&self.rig.place, self.rig.set.table.desk.park);
        if let Spot::Grown(grown) = spot {
            let of = self.find(&grown.of)?;
            return Ok(of.map(|r| grown.around(r, place.app)));
        }
        if let Spot::Half(half) = spot {
            return Ok(self.find(&half.of)?.map(|r| half.on(r)));
        }
        if let Spot::By(by) = spot {
            let of = self.find(&by.of)?;
            return Ok(of.and_then(|thing| self.beside(by, thing)));
        }
        if let Spot::Free(free) = spot {
            return Ok(self.free(free));
        }
        Ok(match spot {
            _ if spot.of_panel() => self.panel(spot),
            Spot::Keyboard => (!self.away()).then_some(place.keyboard),
            Spot::Id(id) => self.key(id),
            Spot::All(ids) => all(ids.iter().map(|id| self.key(id))),
            Spot::Either(ids) => ids.iter().find_map(|id| self.key(id)),
            Spot::Share(share) => self.key(&share.of).map(|key| share.on(key)),
            Spot::Badge => self.badge(),
            Spot::Pointer => point(self.at),
            Spot::Park => point(area::point(place.room, park)),
            _ => self.desk().sheet_of(spot),
        })
    }

    fn guess(&self, _: &Spot) -> Option<Rect> {
        None
    }

    fn turn(&mut self, turn: &Turn) -> Result<(), String> {
        let key = self.key(&turn.id).ok_or("no such key")?;
        let land = Land {
            at: turn.at,
            by: [0.0; 2],
        };
        self.to(target(key, land, self.scale()));
        if turn.on {
            self.lit.insert(turn.id.clone());
        } else {
            self.lit.remove(&turn.id);
        }
        Ok(())
    }

    fn go(&mut self, to: Point) -> Result<(), String> {
        self.to(to);
        Ok(())
    }

    fn click(&mut self) -> Result<(), String> {
        self.now += ACT;
        let at = self.at;
        if self.answers(at)? {
            // The desk lies under it.
        } else if self.lit.contains(GRAB) {
            if self.carries {
                self.lit.remove(GRAB);
                self.change(|d| d.let_go(at));
            } else {
                self.change(|d| d.press(at, Mods::default()));
            }
            self.carries = !self.carries;
        } else {
            let mods = Mods {
                ctrl: self.lit.remove(CTRL),
                shift: false,
            };
            self.waits &= !self.desk().beam(at);
            self.change(|d| d.press(at, mods));
            self.now += ACT;
            self.change(|d| d.let_go(at));
        }
        Ok(())
    }

    fn again(&mut self) -> Result<(), String> {
        self.click()
    }

    fn press(&mut self) -> Result<i64, String> {
        let at = self.now;
        self.now += ACT;
        self.down = self.at;
        Ok(at)
    }

    fn release(&mut self) -> Result<(), String> {
        self.now += ACT;
        self.answers(self.down).map(drop)
    }

    fn until(&mut self, what: &Until) -> Result<(), String> {
        let came = match what {
            Until::Menu => {
                // The press went out one act ago.
                self.now += us(self.rig.speeds.hold, 1.0) - ACT;
                self.opened = Some(self.now);
                let at = self.at;
                self.change(|d| d.menu_at(at));
                true
            }
            Until::Held => self.desk().holding(),
            Until::Dropped => !self.desk().holding(),
            Until::Shows(spot) => self.find(spot)?.is_some(),
            Until::Framed => self.framed(),
            Until::View(name) => self.comes(name)?,
        };
        let why = || format!("{what:?} would not come");
        came.then_some(()).ok_or_else(why)
    }

    fn tell(&mut self, say: &Say) -> Result<(), String> {
        self.now += ACT;
        match say {
            Say::Menu(at) => self.clicked = Some(area::point(self.rig.place.room, *at)),
            Say::Away => self.view = None,
            _ => {}
        }
        Ok(())
    }

    fn still(&mut self) -> Result<(), String> {
        self.now += REST;
        Ok(())
    }

    fn opened_us(&self) -> Option<i64> {
        self.opened
    }

    fn windows(&self) -> Vec<Rect> {
        let window = self.open().map(|(w, _)| w.at);
        let keyboard = (!self.away()).then_some(self.rig.place.keyboard);
        let all = [keyboard, window, self.pop(), self.strip, self.frozen()];
        all.into_iter().flatten().collect()
    }

    fn words(&self) -> Vec<Rect> {
        let shown = self.open().zip(self.words.as_ref());
        let own = shown.map_or_else(Vec::new, |((window, on), words)| window.words(words, on));
        self.said(own)
    }

    fn view(&self) -> Option<&'static View> {
        self.view
    }

    fn shape(&self) -> Option<Shape> {
        Some(if self.desk().beam(self.at) {
            Shape::Beam
        } else {
            Shape::Arrow
        })
    }

    fn scale(&self) -> f64 {
        self.rig.place.app
    }
}
