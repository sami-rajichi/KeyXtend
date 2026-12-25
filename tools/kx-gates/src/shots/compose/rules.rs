//! What a picture may not hold: another window of the app, a word or a badge where the page fades its edges, a word under
//! the badge, the pointer or the burst, another pointer than the list asks for, and, when it serves every language, any
//! word at all.

use kx_module_api::ports::Rect;

use super::Played;
use crate::shots::area;
use crate::shots::cut::Cut;
use crate::shots::moment::{Miss, Pick};
use crate::shots::shown::Host;
use crate::shots::table::{Pointed, Shot, Spot};

/// `a` and `b` share a pixel.
fn meet(a: Rect, b: Rect) -> bool {
    area::meet(a, b).is_some()
}

/// The middle half of `r`, where a key's picture or word stands.
fn middle(r: Rect) -> Rect {
    area::rect(r.x + r.w / 4, r.y + r.h / 4, r.w / 2, r.h / 2)
}

impl Played<'_> {
    /// Where in `cut` all of a thing must lie to be read, which the page's fading does not reach.
    fn clear(&self, shot: &Shot, cut: &Cut) -> Rect {
        area::grown(cut.clear(self.fades(shot)), -self.doubt)
    }

    /// Refuses the picture `p` of `shot` cut as `cut` when it holds what it may not.
    pub(super) fn holds_well(&self, shot: &Shot, p: &Pick, cut: &Cut) -> Result<(), Miss> {
        self.pointed(shot, p, cut)?;
        self.alone(shot, p, cut)?;
        if shot.once {
            self.wordless(p, cut)?;
        }
        let words = self.words(shot, p, cut);
        self.readable(shot, p, cut, &words)?;
        self.uncovered(shot, p, &words)
    }

    /// Refuses a pointer in a picture that asks for none, none in one that asks for it, one of another shape, and one that
    /// the picture's edge cuts or the page fades there.
    fn pointed(&self, shot: &Shot, p: &Pick, cut: &Cut) -> Result<(), Miss> {
        let beam = self.beam(p.index);
        let at = self.film.pointer(p.index);
        let cover = at.map(|at| self.pointers.of(beam).cover(at));
        let inside = cover.is_some_and(|r| meet(r, cut.from));
        let ok = match shot.pointer {
            Pointed::None => !inside,
            Pointed::Arrow => inside && !beam,
            Pointed::Beam => inside && beam,
        };
        let asked = shot.pointer;
        if !ok {
            return Err(Miss::end(format!(
                "it asks for the pointer {asked:?}; one lies in it: {inside}, the thin one: {beam}"
            )));
        }
        let clear = self.clear(shot, cut);
        let faded = cover.filter(|r| inside && !area::holds(clear, *r));
        faded.map_or(Ok(()), |r| {
            Err(Miss::end(format!(
                "the pointer at {r:?} does not stand whole in {clear:?}, where the page does not fade the edges"
            )))
        })
    }

    /// Refuses a window of the app that reaches into the picture, such as a panel with words of its own, but the one that
    /// the thing it goes by is a part of: the largest that holds its middle, as what lies over it is smaller, and Windows
    /// may round a thing on a window's edge past that edge. A key's label that a step waited for may lie whole in it, and
    /// Snip's windows, which lie one over the other, whole in the scene's box.
    fn alone(&self, shot: &Shot, p: &Pick, cut: &Cut) -> Result<(), Miss> {
        let around = shot.crop.spot();
        let thing = self.place(around, p, false).filter(|_| around.of_app());
        let look = self.take.look(p.wanted_us);
        let windows = look.map_or_default(|l| &*l.windows);
        let labels = look.and_then(|l| l.view).is_some_and(|v| v.on == Host::Tip);
        let label = |w: &Rect| labels && area::holds(cut.from, *w);
        let snaps = look.and_then(|l| l.view).is_some_and(|v| v.on.snaps());
        let all = area::grown(self.film.area, self.off_by);
        let snapped = |w: &Rect| snaps && area::holds(all, *w);
        let holds = |w: &&Rect| thing.is_some_and(|t| area::holds(**w, middle(t)));
        let own = windows.iter().filter(holds).max_by_key(|w| w.w * w.h);
        let mut windows = windows.iter();
        let other =
            windows.find(|w| meet(**w, cut.from) && Some(*w) != own && !label(w) && !snapped(w));
        other.map_or(Ok(()), |w| {
            Err(Miss::end(format!(
                "another window of the app reaches into the picture, at {w:?}"
            )))
        })
    }

    /// The words that lie in the picture or reach into it: the desk's, but for those under Snip's window to draw in, and
    /// those of the app that the stage knows. One of which only the outermost units would show does not count, as the fading
    /// leaves next to nothing of them.
    fn words(&self, shot: &Shot, p: &Pick, cut: &Cut) -> Vec<Rect> {
        let mut words = self.desk(p).map_or_else(Vec::new, super::Desk::words);
        let look = self.take.look(p.wanted_us);
        if let Some(l) = look.filter(|l| l.view.is_some_and(|v| v.on == Host::SnipEditor)) {
            words.retain(|r| !l.windows.iter().any(|w| area::holds(*w, *r)));
        }
        words.extend(self.take.look(p.wanted_us).iter().flat_map(|l| &l.words));
        let seen = cut.clear(self.unseen * shot.scale);
        words.retain(|r| cut.shows(*r) && meet(*r, seen));
        words
    }

    /// The badge as it shows in the picture `p`.
    fn shown_badge(&self, p: &Pick) -> Option<Rect> {
        self.take.app(&Spot::Badge, p.wanted_us)
    }

    /// Refuses a word, a badge or a marked part of the app that one must read where the page fades the edges, but a word of
    /// what runs on past them.
    fn readable(&self, shot: &Shot, p: &Pick, cut: &Cut, words: &[Rect]) -> Result<(), Miss> {
        let clear = self.clear(shot, cut);
        let badge = self.shown_badge(p).filter(|r| meet(*r, cut.from));
        let marks = shot.marks(self.reads.rtl);
        let marks = marks.filter(|(name, _)| !shot.cuts.contains(*name));
        let marks = marks.filter_map(|(name, spot)| {
            let place = self.place(spot, p, true)?;
            match spot {
                Spot::Id(_) | Spot::Either(_) => Some((name.as_str(), middle(place))),
                // Nothing is read on the bare ground beside a thing.
                Spot::By(_) | Spot::Free(_) => None,
                _ if spot.of_panel() || matches!(spot, Spot::Share(_)) => {
                    Some((name.as_str(), place))
                }
                _ => None,
            }
        });
        let fade = self.fade * shot.scale;
        if let Some(r) = words.iter().find(|r| cut.tears(**r, fade, self.doubt)) {
            return Err(Miss::end(format!(
                "a word at {r:?} lies where the picture's two parts end, at {:?} of {:?}",
                cut.gap, cut.from
            )));
        }
        let words = words.iter().filter(|_| !shot.runs_on);
        let words = words.map(|r| ("a word", *r));
        let mut all = words.chain(badge.map(|r| ("the badge", r))).chain(marks);
        let faded = all.find(|(_, r)| !area::holds(clear, *r));
        faded.map_or(Ok(()), |(what, r)| {
            Err(Miss::end(format!(
                "{what} at {r:?} lies where the page fades the edges, outside {clear:?}"
            )))
        })
    }

    /// Refuses a word that the badge, the arrow or the burst covers, marked text under the thin pointer, or a name under
    /// the menu.
    fn uncovered(&self, shot: &Shot, p: &Pick, words: &[Rect]) -> Result<(), Miss> {
        let at = self.film.pointer(p.index);
        let arrow = at.filter(|_| shot.pointer == Pointed::Arrow);
        let over = [
            ("the badge", self.shown_badge(p)),
            ("the pointer", arrow.map(|at| self.pointers.arrow.cover(at))),
            ("the burst", self.place(&Spot::Burst, p, true)),
        ];
        let near = |r: Rect, word: Rect| meet(area::grown(r, self.doubt), word);
        for (what, r) in over {
            if r.is_some_and(|r| words.iter().any(|word| near(r, *word))) {
                return Err(Miss::end(format!("{what} at {r:?} covers a word")));
            }
        }
        let beam = at.filter(|_| shot.pointer == Pointed::Beam);
        let beam = beam.map(|at| self.pointers.beam.cover(at));
        let marked = self.place(&Spot::Chosen, p, true);
        if let Some(r) = beam.filter(|r| marked.is_some_and(|m| near(*r, m))) {
            return Err(Miss::end(format!(
                "the thin pointer at {r:?} covers the marked text"
            )));
        }
        let labels = self.desk(p).into_iter().flat_map(|d| &d.things);
        let mut labels = labels.filter_map(|t| t.label);
        let menu = self.place(&Spot::Menu, p, true);
        let under = labels.find(|l| menu.is_some_and(|m| meet(m, *l)));
        under.map_or(Ok(()), |l| {
            Err(Miss::end(format!("the menu covers the name at {l:?}")))
        })
    }

    /// Refuses any word in a picture that serves every language: the menu's, a name, the line's or the badge's.
    fn wordless(&self, p: &Pick, cut: &Cut) -> Result<(), Miss> {
        let inside = |r: Option<Rect>| r.is_some_and(|r| meet(r, cut.from));
        let named = |d: &super::Desk| {
            let mut things = d.things.iter();
            things.any(|t| inside(t.label) || t.kind.worded() && inside(Some(t.sheet)))
        };
        let icon = self.badge(p).map_or(0, |r| r.w + self.off_by);
        let what = if inside(self.place(&Spot::Menu, p, true)) {
            "the menu's words"
        } else if self.desk(p).is_some_and(named) {
            "a name"
        } else if self.shown_badge(p).is_some_and(|r| r.w > icon) {
            "the badge's word"
        } else {
            return Ok(());
        };
        Err(Miss::end(format!(
            "it is taken once for every language, and {what} lies in it"
        )))
    }
}
