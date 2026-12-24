//! The Settings window's own taskbar button on Linux (P14). A desktop groups a window, and takes its name and icon, by
//! its class, which Qt gives every window of ours alike; Settings gets the one its own desktop file names.

use super::conn::{Link, X};
use kx_platform::ui::{TaskButton, TrayImage, UiError};
use x11rb::protocol::xproto::{AtomEnum, Window};

/// The end of each of the two texts a class holds.
const END: &str = "\0";

/// The taskbar button of a window of ours, over its own connection.
#[derive(Default)]
pub struct X11TaskButton {
    link: Link,
}

impl TaskButton for X11TaskButton {
    fn dress(&self, title: &str, _: &TrayImage) -> Result<(), UiError> {
        let x = self.link.get()?;
        let named = x.tops()?.into_iter();
        let mut named = named.filter(|&w| x.ours(w) && x.title(w) == title);
        let first = named.next().ok_or(UiError::NoWindow)?;
        std::iter::once(first)
            .chain(named)
            .try_for_each(|win| class(&x, win, &x.table.class.settings))
    }

    /// Nothing to let go: the class belongs to the window, which no other use has.
    fn undress(&self, _: &str) {}
}

/// Gives `win` the class `name`, and says that the desktop file `name` is its own, as Qt said of the app's.
fn class(x: &X, win: Window, name: &str) -> Result<(), UiError> {
    let both = [name, END, name, END].concat();
    x.text(win, AtomEnum::WM_CLASS, AtomEnum::STRING, &both)?;
    for prop in [x.atoms.desktop_file, x.atoms.gtk_app] {
        x.text(win, prop, x.atoms.utf8, name)?;
    }
    Ok(())
}
