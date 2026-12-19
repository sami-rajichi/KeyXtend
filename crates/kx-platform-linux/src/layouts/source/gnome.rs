//! The source on GNOME (P15): the layout in front is the first of the shell's order, and a pick is one press of
//! GNOME's own switch binding, which reaches the second or the last source; any other pick is refused and logged once.

use super::super::gnome::{self, Predicted, Source, Step, Way};
use super::super::names::gnome_name;
use super::{LinuxLayouts, Name, TABLE, Table, lock};
use kx_module_api::ports::{LayoutId, SwitchError};
use std::sync::atomic::Ordering;
use std::time::Duration;

/// The shell's order as read, and the order planned from.
struct Ordered {
    read: Vec<Source>,
    order: Vec<Source>,
}

impl LinuxLayouts {
    /// The XKB layout first in the shell's order; `None` when GNOME's sources cannot be read or an input method leads.
    pub(super) fn gnome_front(&self) -> Option<LayoutId> {
        let t = TABLE.as_ref()?;
        let first = self.gnome_order(t)?.order.into_iter().next()?;
        gnome_name(&first, t).map(|n| n.id())
    }

    /// The shell's order over its sources, our last switch's prediction standing in until the shell writes its own;
    /// on X11 the server's group names the one in front first, as the shell writes later.
    fn gnome_order(&self, t: &'static Table) -> Option<Ordered> {
        let desk = &self.parts.desk;
        let sources = desk.gnome_sources(t)?;
        let read = desk.gnome_mru(t).unwrap_or_default();
        let (now, keep) = (
            self.parts.clock.now(),
            Duration::from_millis(t.limits.mru_ms),
        );
        let order = gnome::current(&read, &sources, lock(&self.predicted).as_ref(), now, keep);
        let front = self.x11_front(t);
        let at = front.and_then(|f| {
            order
                .iter()
                .position(|s| gnome_name(s, t).as_ref() == Some(&f))
        });
        let order = match at {
            Some(at) => gnome::to_front(order, at),
            None => order,
        };
        Some(Ordered { read, order })
    }

    /// Brings `name` to the front with one press of GNOME's switch binding; refused, and logged once, when that cannot.
    pub(super) fn gnome_pick(&self, t: &'static Table, name: &Name) -> Result<(), SwitchError> {
        let picked = self.gnome_try(t, name);
        if let Err(why) = picked {
            if !self.told.swap(true, Ordering::Relaxed) {
                tracing::warn!(why, "the language key could not switch GNOME's layout");
            }
            return Err(SwitchError::Refused);
        }
        Ok(())
    }

    /// The press that brings `name` to the front, and the order it predicts; why not, as plain words.
    fn gnome_try(&self, t: &'static Table, name: &Name) -> Result<(), &'static str> {
        let Ordered { read, order } = self.gnome_order(t).ok_or("GNOME's sources were not read")?;
        let at = order
            .iter()
            .position(|s| gnome_name(s, t).as_ref() == Some(name));
        let at = at.ok_or("the layout is not one of GNOME's sources")?;
        let way = match gnome::step(order.len(), at) {
            Step::Here => return Ok(()),
            Step::Press(way) => way,
            Step::Far => return Err("one press reaches only the second or the last source"),
        };
        self.press(t, way)?;
        let at_now = self.parts.clock.now();
        let order = gnome::to_front(order, at);
        *lock(&self.predicted) = Some(Predicted {
            at: at_now,
            read,
            order,
        });
        Ok(())
    }

    /// One press of the switch binding `way` names, on our own keyboard.
    fn press(&self, t: &Table, way: Way) -> Result<(), &'static str> {
        let binding = match way {
            Way::Forward => &t.gnome.forward,
            Way::Backward => &t.gnome.backward,
        };
        let keys = self.parts.keys.as_ref().ok_or("no keyboard to press on")?;
        keys.wake();
        let (map, now) = keys.read().ok_or("the keyboard's keymap was not read")?;
        let plan = gnome::presses(&map, now.group, binding).ok_or("a binding key is missing")?;
        keys.send(&plan).map_err(|_| "the press did not all go")
    }
}
