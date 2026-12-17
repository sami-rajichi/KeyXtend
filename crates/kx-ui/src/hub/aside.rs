//! The keyboard beside a capture (P12): it steps aside as its bubble or hidden while every window of ours stays out of
//! every capture (`shields`), tells the module once that is done so the screens may freeze, and comes back as it was
//! once the capture ends or the editor opens (edges 16 and 17).

mod shields;

use super::snip::records;
use super::{Hub, Mode, Wake};
use kx_module_api::ports::{SnipAside, SnipClick, SnipPage};
use serde::Serialize;

/// How the keyboard steps aside, as QML's mode names it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Way {
    /// It turns into its bubble.
    Bubble,
    /// It and its bubble hide.
    Hidden,
}

/// The keyboard aside: how, the mode it left, the round of the view it stepped aside at, and whether a shield of ours
/// was refused.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Aside {
    way: Way,
    before: Mode,
    since: Option<u32>,
    bare: bool,
}

impl Aside {
    /// How QML shows it beside `page`: a refused shield hides it but over the frozen screens, so it is never in a
    /// picture or video, and the user can still type a name in the system's dialog.
    fn shown(self, page: Option<&SnipPage>) -> Way {
        let taken = page
            .is_some_and(|p| Some(p.round) != self.since && !p.frozen.is_empty() && !records(p));
        if self.bare && !taken {
            Way::Hidden
        } else {
            self.way
        }
    }

    /// Whether a shield of ours was refused.
    const fn bare(self) -> bool {
        self.bare
    }

    /// The mode the aside itself makes: QML minimises a shown keyboard into its bubble.
    fn made(self) -> Mode {
        match (self.way, self.before) {
            (Way::Bubble, Mode::Shown) => Mode::Minimised,
            _ => self.before,
        }
    }
}

impl Hub {
    /// Steps the keyboard aside as the module says, or brings it back: the mode the aside made goes back to the one
    /// before, and one the user chose meanwhile stays. A stay leaves it as it is. QML hears `Wake::Aside`.
    pub(super) fn step_aside(&self, aside: SnipAside) {
        let since = self.snip_page().map(|p| p.round);
        let moved = {
            let mut live = self.lock();
            live.stay = aside == SnipAside::Stay;
            let mode = live.mode;
            let way = match aside {
                SnipAside::Bubble => Some(Way::Bubble),
                SnipAside::Hidden => Some(Way::Hidden),
                SnipAside::Stay | SnipAside::Back => None,
            };
            let last = live.aside.take();
            live.aside = way.map(|way| Aside {
                way,
                before: last.map_or(mode, |a| a.before),
                since,
                bare: false,
            });
            if let Some(last) = last.filter(|a| way.is_none() && a.made() == mode) {
                live.mode = last.before;
            }
            live.mode != mode
        };
        if moved {
            self.tell_board();
        }
        self.wake(Wake::Aside);
    }

    /// The Qt thread's answer once QML stepped the keyboard aside at `Wake::Aside`, or after a stay's wake: the module
    /// may freeze the screens. It tells nothing else unless that wake's `shield_aside` `shielded` for an aside still on.
    pub fn aside_shown(&self, shielded: bool) {
        let stay = std::mem::take(&mut self.lock().stay);
        if stay || (shielded && self.aside().is_some()) {
            self.snip_now(SnipClick::Aside);
        }
    }

    /// How the keyboard is aside, as QML shows it, or `None` while it is not.
    pub(super) fn aside(&self) -> Option<Way> {
        self.mode_aside().1
    }

    /// The user's mode and how the keyboard is aside, read together.
    pub(super) fn mode_aside(&self) -> (Mode, Option<Way>) {
        let page = self.snip_page();
        let live = self.lock();
        (live.mode, live.aside.map(|a| a.shown(page.as_deref())))
    }

    /// Wakes the new windows with `Wake::Aside` while the keyboard is aside, so they step aside too.
    pub(super) fn rewake_aside(&self) {
        if self.aside().is_some() {
            self.wake(Wake::Aside);
        }
    }
}
