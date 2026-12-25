//! The sign-in port (ADR-0110): whether the system starts this copy when the person signs in, and the person's own
//! entry that makes it. The installer writes the entry for everyone; the app adds one only when the person asks.

use super::UiError;

/// What the system's entries say about this copy.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum SignInState {
    /// No entry starts this copy.
    #[default]
    Absent,
    /// An entry starts this copy with `SIGN_IN_FLAG`, so the person's setting can end that start.
    Starts,
    /// An entry starts this copy without the flag, so it starts whatever the setting says until the entry goes.
    Always,
    /// The person turned this copy's entry off in the system's own page, which `KeyXtend` never undoes.
    TurnedOff,
}

/// The system's start at sign-in, for the program that runs now.
pub trait SignIn: Send + Sync {
    /// True when this copy can have an entry here; Settings hides the row otherwise.
    fn offered(&self) -> bool {
        true
    }

    /// What the system's entries say now.
    ///
    /// # Errors
    /// `Refused` when the system will not say.
    fn state(&self) -> Result<SignInState, UiError>;

    /// Adds the person's own entry for this copy, started with `SIGN_IN_FLAG`; it never lifts the system's own off.
    ///
    /// # Errors
    /// `Refused` when the system will not keep it.
    fn add(&self) -> Result<(), UiError>;

    /// Removes the person's own entry when it starts this copy, and none is no error. Any other entry stays, and so
    /// does one the person turned off in the system's own page.
    ///
    /// # Errors
    /// `Refused` when the system will not remove it.
    fn remove(&self) -> Result<(), UiError>;

    /// True where no installer writes the entry, so the first start ever adds it, once.
    fn adds_at_first(&self) -> bool {
        false
    }
}
