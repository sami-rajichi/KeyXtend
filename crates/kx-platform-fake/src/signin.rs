//! A fake start at sign-in: the installer's entry, the person's own and the system's off mark as the test sets them,
//! each change recorded, and refusals while the test sets an error.

use crate::lock;
use kx_platform::ui::{SignIn, SignInState, UiError};
use std::sync::Mutex;

/// A change asked of the fake, refused ones too.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SignInCall {
    /// The person's own entry was added.
    Add,
    /// The person's own entry was removed.
    Remove,
}

/// What the system holds.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Each is one fact a test sets by itself."
)]
#[derive(Debug, Default)]
struct State {
    /// The installer's entry, for the whole PC.
    whole: bool,
    /// The person's own entry.
    own: bool,
    /// The system's own page turned the entry off.
    off: bool,
    /// The entries give no flag, as macOS's login item.
    plain: bool,
    /// This copy can have no entry.
    absent: bool,
    /// The first start ever adds the entry.
    first: bool,
    /// Refuses every call.
    error: Option<UiError>,
    /// Refuses changes alone.
    stuck: Option<UiError>,
    calls: Vec<SignInCall>,
}

/// A start at sign-in with no entry until the test or the app adds one.
#[derive(Debug, Default)]
pub struct FakeSignIn(Mutex<State>);

impl FakeSignIn {
    /// A system with no entry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Writes or takes away the installer's entry.
    pub fn install(&self, whole: bool) {
        lock(&self.0).whole = whole;
    }

    /// Turns the entry off or on in the system's own page.
    pub fn turn_off(&self, off: bool) {
        lock(&self.0).off = off;
    }

    /// Makes the entries ones that give no flag, as macOS's login item, or ones that do.
    pub fn set_plain(&self, plain: bool) {
        lock(&self.0).plain = plain;
    }

    /// Makes this copy one that can have no entry, or lets it again.
    pub fn set_offered(&self, offered: bool) {
        lock(&self.0).absent = !offered;
    }

    /// Makes the system one with no installer, whose first start adds the entry.
    pub fn set_adds_at_first(&self, first: bool) {
        lock(&self.0).first = first;
    }

    /// Refuses later calls with `error`, or takes them again with `None`.
    pub fn set_error(&self, error: Option<UiError>) {
        lock(&self.0).error = error;
    }

    /// Refuses later changes alone with `error`, while the state is still told, or takes them again with `None`.
    pub fn set_stuck(&self, error: Option<UiError>) {
        lock(&self.0).stuck = error;
    }

    /// Whether the person's own entry is there.
    #[must_use]
    pub fn has_own(&self) -> bool {
        lock(&self.0).own
    }

    /// Each change asked, oldest first, refused ones too.
    #[must_use]
    pub fn calls(&self) -> Vec<SignInCall> {
        lock(&self.0).calls.clone()
    }

    /// Records `call`, then leaves the person's own entry `own`, unless the fake refuses.
    fn change(&self, call: SignInCall, own: bool) -> Result<(), UiError> {
        let mut s = lock(&self.0);
        s.calls.push(call);
        s.error.or(s.stuck).map_or(Ok(()), Err)?;
        s.own = own;
        Ok(())
    }
}

impl SignIn for FakeSignIn {
    fn offered(&self) -> bool {
        !lock(&self.0).absent
    }

    fn state(&self) -> Result<SignInState, UiError> {
        let s = lock(&self.0);
        s.error.map_or(Ok(()), Err)?;
        Ok(match (s.whole || s.own, s.off, s.plain) {
            (false, ..) => SignInState::Absent,
            (true, true, _) => SignInState::TurnedOff,
            (true, false, false) => SignInState::Starts,
            (true, false, true) => SignInState::Always,
        })
    }

    fn add(&self) -> Result<(), UiError> {
        self.change(SignInCall::Add, true)
    }

    fn remove(&self) -> Result<(), UiError> {
        let stays = self.has_own() && lock(&self.0).off;
        self.change(SignInCall::Remove, stays)
    }

    fn adds_at_first(&self) -> bool {
        lock(&self.0).first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn either_entry_starts_the_copy_until_the_system_turns_it_off() {
        let fake = FakeSignIn::new();
        assert!(fake.offered() && !fake.adds_at_first());
        assert_eq!(fake.state(), Ok(SignInState::Absent));
        fake.add().unwrap();
        assert_eq!(fake.state(), Ok(SignInState::Starts));
        fake.install(true);
        fake.remove().unwrap();
        assert_eq!(fake.state(), Ok(SignInState::Starts), "the installer's");
        fake.turn_off(true);
        assert_eq!(fake.state(), Ok(SignInState::TurnedOff));
        fake.add().unwrap();
        assert_eq!(fake.state(), Ok(SignInState::TurnedOff), "never undone");
        let want = [SignInCall::Add, SignInCall::Remove, SignInCall::Add];
        assert_eq!(fake.calls(), want);
    }

    #[test]
    fn an_own_entry_the_person_turned_off_stays() {
        let fake = FakeSignIn::new();
        fake.add().unwrap();
        fake.turn_off(true);
        fake.remove().unwrap();
        assert!(fake.has_own());
        assert_eq!(fake.state(), Ok(SignInState::TurnedOff));
    }

    #[test]
    fn a_refused_call_changes_nothing_and_still_counts() {
        let fake = FakeSignIn::new();
        fake.set_error(Some(UiError::Refused(5)));
        assert_eq!(fake.state(), Err(UiError::Refused(5)));
        assert_eq!(fake.add(), Err(UiError::Refused(5)));
        fake.set_error(None);
        assert!(!fake.has_own());
        assert_eq!(fake.calls(), [SignInCall::Add]);
    }

    #[test]
    fn a_stuck_entry_is_still_told_and_one_without_the_flag_starts_always() {
        let fake = FakeSignIn::new();
        fake.add().unwrap();
        fake.set_plain(true);
        fake.set_stuck(Some(UiError::Refused(5)));
        assert_eq!(fake.remove(), Err(UiError::Refused(5)));
        assert_eq!(fake.state(), Ok(SignInState::Always));
    }
}
