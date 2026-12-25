//! A fake taskbar: it keeps which of our windows hold a button of their own, with each one's icon, and refuses while
//! the test sets an error.

use crate::lock;
use kx_platform::ui::{TaskButton, TrayImage, UiError};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// A taskbar the test reads.
#[derive(Default)]
pub struct FakeTaskButton {
    dressed: Mutex<BTreeMap<String, TrayImage>>,
    asked: Mutex<Vec<String>>,
    error: Mutex<Option<UiError>>,
}

impl FakeTaskButton {
    /// A taskbar with no button of ours.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The title and icon of each window that holds a button now.
    #[must_use]
    pub fn dressed(&self) -> Vec<(String, TrayImage)> {
        lock(&self.dressed).clone().into_iter().collect()
    }

    /// Every title ever asked a button for, refused ones too, oldest first.
    #[must_use]
    pub fn asked(&self) -> Vec<String> {
        lock(&self.asked).clone()
    }

    /// Refuses later `dress` calls with `error`, or takes them again with `None`.
    pub fn set_error(&self, error: Option<UiError>) {
        *lock(&self.error) = error;
    }
}

impl TaskButton for FakeTaskButton {
    fn dress(&self, title: &str, icon: &TrayImage) -> Result<(), UiError> {
        lock(&self.asked).push(title.to_owned());
        lock(&self.error).map_or(Ok(()), Err)?;
        lock(&self.dressed).insert(title.to_owned(), icon.clone());
        Ok(())
    }

    fn undress(&self, title: &str) {
        lock(&self.dressed).remove(title);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_each_windows_button_until_it_is_let_go_and_refuses_while_told() {
        let bar = FakeTaskButton::new();
        let icon = TrayImage::new(1, 1, vec![0; 4]).expect("a picture");
        assert_eq!(bar.dress("a", &icon), Ok(()));
        assert_eq!(bar.dressed(), [("a".to_owned(), icon.clone())]);
        bar.set_error(Some(UiError::NoWindow));
        assert_eq!(bar.dress("b", &icon), Err(UiError::NoWindow));
        bar.undress("a");
        bar.undress("never");
        assert_eq!(bar.dressed(), []);
        assert_eq!(bar.asked(), ["a", "b"]);
    }
}
