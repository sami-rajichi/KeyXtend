//! What UI Automation would read of the measured view that the made-up stage shows, picked by the code of a run, so that a
//! view that no run would see is refused before one.

use super::Dry;
use crate::shots::shown::read::{self, Read};
use crate::shots::table::{Side, Spot};
use crate::shots::window;

impl Dry<'_> {
    /// What a run would find as `spot`, a part of the view that shows or its window, with its name.
    pub(super) fn says(&self, spot: &Spot) -> Option<Read> {
        let view = self.view?;
        let of = |spot: &Spot| Some((self.panel(spot)?, view.called(spot)));
        let each = |kind: fn(usize) -> Spot| {
            let all = (0..).map_while(|n| of(&kind(n)));
            read::sorted(all.collect()).into_iter()
        };
        match spot {
            Spot::Answers | Spot::Later => {
                let both = [Spot::Later, Spot::Answers];
                // The box around several answers has no name of its own.
                let several =
                    |(at, name): Read| vec![(at, name.clone()); 1 + usize::from(name.is_empty())];
                let all = both.iter().filter_map(of).flat_map(several);
                read::answer(all.collect(), spot)
            }
            Spot::Foot(side) => {
                // The view holds the pager itself, unless all is on one page.
                let pager = window::pager().map(|id| self.viewed(&Spot::Part(id)));
                let list = window::list().and_then(|id| self.panel(&Spot::Part(id)));
                let feet = [Side::Left, Side::Right].map(Spot::Foot);
                let all = feet.iter().filter_map(of).collect();
                read::foot(pager, list, all, *side)
            }
            Spot::Item(n) => each(Spot::Item).nth(*n),
            Spot::Tile(n) => each(Spot::Tile).nth(*n),
            _ => of(spot),
        }
    }
}
