//! What a box is, from its role and states alone: in the facts every system's field watch orders
//! (`kx_platform::field::kind`), and as the selection chips see it (ADR-0099).

use super::Table;
use kx_module_api::ports::SelKind;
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
            hidden: self.terminal(t),
            text: self.on(states.focused) && (editable || is(&roles.text)),
            read_only: !editable || self.on(states.read_only),
        }
    }

    /// True when the app told both, so its element says what it is.
    pub(crate) fn told(self) -> bool {
        self.role.is_some() && self.states.is_some()
    }

    /// The kind the chips see: closed when the app told half, for a password box, or for one line that `hides` its text;
    /// a terminal by its role; editable by its state, focused or not; else read-only, as a page.
    pub(crate) fn chips(self, t: &Table, hides: impl FnOnce() -> bool) -> SelKind {
        let (roles, states) = (&t.roles, &t.states);
        let (Some(role), Some(_)) = (self.role, self.states) else {
            return SelKind::Closed;
        };
        if role == roles.password {
            SelKind::Closed
        } else if self.terminal(t) {
            SelKind::Terminal
        } else if !self.on(states.editable) || self.on(states.read_only) {
            SelKind::ReadOnly
        } else if self.one_line(t) && hides() {
            SelKind::Closed
        } else {
            SelKind::Editable
        }
    }

    /// True for a terminal, by its role.
    pub(crate) fn terminal(self, t: &Table) -> bool {
        self.role.is_some_and(|r| t.roles.terminal.contains(&r))
    }

    /// True when the app told that the element holds the focus.
    pub(crate) fn focused(self, t: &Table) -> bool {
        self.on(t.states.focused)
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
