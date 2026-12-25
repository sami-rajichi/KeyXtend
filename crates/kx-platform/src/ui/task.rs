//! The taskbar button port: the Settings window stands in the taskbar, or the Dock, as a small program of its own, with
//! its own name, icon and group. No other window of ours has a button there; the window guard keeps them out.

use super::{TrayImage, UiError};

/// Gives a window of ours a taskbar button of its own; call it on the UI thread, which owns the windows.
pub trait TaskButton: Send + Sync {
    /// Makes our window titled `title`, shown or about to show, a program of its own by that name, which a pin of its
    /// button opens again. `icon` is for a system that takes none from the window, as macOS' Dock.
    ///
    /// # Errors
    /// `NoWindow` for an unknown title, `Refused` when the system says no; the window then shows under the app's name.
    fn dress(&self, title: &str, icon: &TrayImage) -> Result<(), UiError>;

    /// Lets go of what `dress` set on our window titled `title`, once it hid.
    fn undress(&self, title: &str);
}
