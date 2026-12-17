//! What a box is, from its role and states alone, in the facts every system's field watch orders
//! (`kx_platform::field::kind`).

use super::Table;
use kx_platform::field::BoxFacts;

/// What an app told about an element; `None` where it did not. Never its text.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    pub role: Option<u32>,
    pub states: Option<u64>,
}

impl Facts {
    /// The neutral facts under `t`. An element that lost the focus holds no text for us.
    pub(crate) fn boxed(self, t: &Table) -> BoxFacts {
        let (roles, states) = (&t.roles, &t.states);
        let is = |list: &[u32]| self.role.is_some_and(|r| list.contains(&r));
        let editable = self.on(states.editable);
        BoxFacts {
            password: self.role.map(|r| r == roles.password),
            known: self.states.is_some(),
            hidden: is(&roles.closed),
            text: self.on(states.focused) && (editable || is(&roles.text)),
            read_only: !editable || self.on(states.read_only),
        }
    }

    /// True unless the app told of many lines, which no box hides.
    pub(crate) fn one_line(self, t: &Table) -> bool {
        !self.on(t.states.lines)
    }

    /// True when the app told state `bit`.
    fn on(self, bit: u32) -> bool {
        self.states
            .is_some_and(|s| s.checked_shr(bit).is_some_and(|s| s & 1 == 1))
    }
}
