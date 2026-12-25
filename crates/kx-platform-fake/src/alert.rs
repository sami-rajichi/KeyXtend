//! A fake alert: it keeps each message it was asked to show and opens no window, and refuses while the test says so.

use crate::lock;
use kx_platform::ui::{Alert, AlertText, UiError};
use std::sync::Mutex;

/// An alert on a system whose display language the test names.
#[derive(Debug)]
pub struct FakeAlert {
    language: String,
    error: Option<UiError>,
    shown: Mutex<Vec<AlertText>>,
}

impl FakeAlert {
    /// An alert on a system that speaks `language`.
    #[must_use]
    pub fn new(language: &str) -> Self {
        Self {
            language: language.to_owned(),
            error: None,
            shown: Mutex::default(),
        }
    }

    /// This alert, refusing each message with `error`.
    #[must_use]
    pub fn refusing(mut self, error: UiError) -> Self {
        self.error = Some(error);
        self
    }

    /// Every message asked so far, oldest first, refused ones too.
    #[must_use]
    pub fn shown(&self) -> Vec<AlertText> {
        lock(&self.shown).clone()
    }
}

impl Alert for FakeAlert {
    fn language(&self) -> String {
        self.language.clone()
    }

    fn show(&self, said: &AlertText) -> Result<(), UiError> {
        lock(&self.shown).push(said.clone());
        self.error.map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_each_message_and_refuses_while_told() {
        let said = AlertText {
            title: "a".into(),
            text: "b".into(),
            rtl: true,
        };
        let alert = FakeAlert::new("ar-TN");
        assert!(alert.offered() && alert.shown().is_empty());
        assert_eq!(
            (alert.language().as_str(), alert.show(&said)),
            ("ar-TN", Ok(()))
        );
        assert_eq!(alert.shown(), std::slice::from_ref(&said));
        let refused = FakeAlert::new("en").refusing(UiError::NoWindow);
        assert_eq!(refused.show(&said), Err(UiError::NoWindow));
        assert_eq!(refused.shown(), [said]);
    }
}
