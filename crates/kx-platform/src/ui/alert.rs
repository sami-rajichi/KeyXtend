//! The alert port: one plain message in the system's own window, for a start whose windows cannot come up (ADR-0122).

use super::UiError;

/// What an alert says, in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertText {
    /// The title of the system's window.
    pub title: String,
    /// The message.
    pub text: String,
    /// It reads from right to left.
    pub rtl: bool,
}

/// The system's own message window, which needs no window, font or file of ours.
pub trait Alert: Send + Sync {
    /// False where the system has none for us yet, so no words are made for it.
    fn offered(&self) -> bool {
        true
    }

    /// The system's display language as a BCP-47 tag, which the window's own button speaks; empty when unknown.
    fn language(&self) -> String;

    /// Shows `said` in front and waits until the person closes it.
    ///
    /// # Errors
    /// `Refused` when the system does not show it.
    fn show(&self, said: &AlertText) -> Result<(), UiError>;
}
