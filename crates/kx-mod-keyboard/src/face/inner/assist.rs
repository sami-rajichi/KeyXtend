//! Mouse assist in the face's state (spec §5.1): the mouse module's state as the bus tells it, the modes that lost
//! their keys with the side block, the latches a mouse click used, and the latched set the bus hears.

use super::Inner;
use kx_module_api::Bus;
use kx_module_api::ports::{AssistChanged, GrabState, Scan, Toggle};

impl Inner {
    /// Takes the mouse module's new state; the next relabel redraws when it changed. A module not live forgets the
    /// modes asked off, as its next run may turn one on again.
    pub(in crate::face) fn heard(&mut self, now: AssistChanged) {
        if !now.live {
            self.asked_off.clear();
        }
        if self.assist != now {
            self.assist = now;
            self.unshown = true;
        }
    }

    /// The modes on with no key while the side block is off, each once until the mouse module shows it off, which the
    /// face asks off: nobody is left in a mode they cannot leave. Grab goes first and alone, as ending it
    /// may bring Right-click back, which is then heard and asked off.
    pub(in crate::face) fn stranded(&mut self) -> Vec<Toggle> {
        let a = self.assist;
        let grab = a.grab != GrabState::Off;
        let on = [
            (Toggle::Grab, grab),
            (Toggle::RightClick, a.rclick && !grab),
        ];
        let still = |t: &Toggle| on.iter().any(|(w, is)| w == t && *is);
        self.asked_off.retain(still);
        if self.side() || !a.live {
            return Vec::new();
        }
        let asked = &self.asked_off;
        let new: Vec<Toggle> = on
            .iter()
            .filter(|(w, is)| *is && !asked.contains(w))
            .map(|(w, _)| *w)
            .collect();
        self.asked_off.extend(&new);
        new
    }

    /// True while the mouse module runs, so its side keys work.
    pub(in crate::face) fn live(&self) -> bool {
        self.assist.live
    }

    /// A mouse click used the latches: they let go as their mode says, and the next relabel redraws them.
    pub(in crate::face) fn clicked(&mut self) {
        if self.typing.clicked() {
            self.unshown = true;
        }
    }

    /// The latched set as the bus carries it: each latch's scan code, in a fixed order.
    pub(in crate::face) fn held(&self) -> Vec<Scan> {
        self.typing.latches().held(&[])
    }

    /// The bus, as the kernel last handed it.
    pub(in crate::face) fn bus(&self) -> Bus {
        self.ports.bus.clone()
    }

    /// True when the bus changed what the state shows since the last state view.
    pub(in crate::face) fn unshown(&self) -> bool {
        self.unshown
    }
}
