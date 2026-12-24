//! Start at sign-in's switch (ADR-0110): it shows what the next sign-in will do, as the system's entries and the
//! kernel's setting say together. A click writes the setting, and adds or removes the person's own entry.

use super::acts::Edit;
use super::pages;
use super::rows::shown_values;
use crate::I18n;
use crate::hub::Hub;
use crate::i18n::keys::{SET_SIGN_IN_OFF, SET_SIGN_IN_REFUSED};
use kx_module_api::page::{Row, SIGN_IN, Section};
use kx_module_api::ports::SectionState;
use kx_platform::ui::{SignIn, SignInState, UiError};
use toml::{Table, Value};

/// What the window last heard of this copy's entry.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Seen {
    /// The entry's state; `None` when the system would not tell.
    state: Option<SignInState>,
    /// The last click did not get what it asked for.
    missed: bool,
}

/// No entry, until the window first asks.
impl Default for Seen {
    fn default() -> Self {
        Self {
            state: Some(SignInState::Absent),
            missed: false,
        }
    }
}

impl Seen {
    /// What `port` says now.
    fn read(port: &dyn SignIn) -> Self {
        Self {
            state: told(port.state()),
            missed: false,
        }
    }

    /// Whether the next sign-in starts this copy, with the kernel's setting at `stays`. An entry without the flag
    /// starts it whatever the setting is; where the system would not tell, the setting alone speaks.
    const fn on(self, stays: bool) -> bool {
        match self.state {
            Some(SignInState::Always) => true,
            Some(SignInState::Starts) | None => stays,
            Some(SignInState::Absent | SignInState::TurnedOff) => false,
        }
    }

    /// The row's note in `t`'s words: where to lift the system's off, or that the system refused.
    pub fn note(self, t: &I18n) -> Option<String> {
        match self.state {
            Some(SignInState::TurnedOff) => Some(t.text(SET_SIGN_IN_OFF)),
            None => Some(t.text(SET_SIGN_IN_REFUSED)),
            Some(_) => self.missed.then(|| t.text(SET_SIGN_IN_REFUSED)),
        }
    }

    /// Lays the switch's shown state over the setting in `values`.
    pub fn lay(self, values: &mut Table) {
        let on = self.on(stays(values));
        values.insert(SIGN_IN.to_owned(), Value::Boolean(on));
    }
}

/// What the system gave; a refusal is logged by its code.
fn told<T>(said: Result<T, UiError>) -> Option<T> {
    said.inspect_err(|e| tracing::warn!(error = %e, "the system refused the start at sign-in"))
        .ok()
}

/// Asks `port` to start this copy at sign-in, or to stop. An off made in the system's own page stays as it is, and
/// where the system will not tell, an entry of the person's is still asked to go.
fn ask(port: &dyn SignIn, on: bool) -> Result<(), UiError> {
    match (on, port.state()) {
        (true, Ok(SignInState::Absent)) => port.add(),
        (false, Ok(SignInState::Starts | SignInState::Always) | Err(_)) => port.remove(),
        _ => Ok(()),
    }
}

/// True for the row of the start at sign-in.
pub(super) fn is(row: &Row) -> bool {
    row.section == Section::System && row.key == SIGN_IN
}

/// The setting in `values`.
fn stays(values: &Table) -> bool {
    values.get(SIGN_IN) == Some(&Value::Boolean(true))
}

impl Hub {
    /// Asks the system for the entry's state, outside the window's lock, for the next view.
    pub(super) fn settings_sign_in_read(&self) {
        if self.ports.sign_in.offered() {
            let seen = Seen::read(&*self.ports.sign_in);
            self.window().sign_in = seen;
        }
    }

    /// A click on the switch, `key` of `owner`, turns it from what it showed; `None` for any other row. A click to off
    /// always clears the setting, as that alone ends a start with the flag, and the row tells when a start stays.
    pub(super) fn settings_sign_in(&self, owner: &str, key: &str) -> Option<bool> {
        let (seen, was) = {
            let s = self.window();
            let owners = s.desk.as_ref()?.sections();
            let placed = pages::find(&owners, owner, key).filter(|p| is(p.row))?;
            if placed.owner.state == SectionState::Newer {
                return Some(false);
            }
            let over = s.pending.over(placed.owner.owner);
            (s.sign_in, stays(&shown_values(placed, &over)))
        };
        let on = !seen.on(was);
        let port = &*self.ports.sign_in;
        let done = told(ask(port, on)).is_some();
        let writes = was != on && (done || !on);
        let kept = writes && self.settings_edit(owner, key, Edit::Flip);
        let mut seen = Seen::read(port);
        seen.missed = seen.on(if kept { on } else { was }) != on;
        self.window().sign_in = seen;
        Some(true)
    }
}
