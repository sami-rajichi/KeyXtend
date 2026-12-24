//! The Settings window's own taskbar button: an app ID of its own puts it in a group apart, and a pin of the button
//! keeps Settings' name and icon and opens it again. What each property says is pure; the OS calls are in `win`.
#![cfg_attr(
    not(windows),
    allow(dead_code, reason = "The facts serve only the Windows calls in win.")
)]

use std::path::Path;

use kx_platform::ui::Command;

#[cfg(windows)]
mod win;

#[cfg(windows)]
pub use win::WinTaskButton;

/// The icon group of Settings in our program, which the build links second (`[workspace.metadata.programs]`).
pub const SETTINGS_ICON: u16 = 2;

/// What the window's property store holds for its button.
#[derive(Debug, PartialEq, Eq)]
struct Button {
    /// The group's app ID.
    id: String,
    /// What a pin of the button runs.
    command: String,
    /// The name and the icon a pin shows.
    name: String,
    icon: String,
}

impl Button {
    /// The button of app `app`'s Settings window named `title`, whose program is `exe`; none for a program path that
    /// is not Unicode, which no property can hold.
    fn of(app: &str, exe: &Path, title: &str) -> Option<Self> {
        let exe = exe.to_str()?;
        Some(Self {
            id: crate::names::settings_id(app),
            command: format!("\"{exe}\" {}", Command::Settings.flag()),
            name: title.to_owned(),
            // A minus marks a group's number rather than its place in the file.
            icon: format!("{exe},-{SETTINGS_ICON}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_is_a_group_of_its_own_whose_pin_opens_settings() {
        let exe = Path::new(r"C:\Program Files\KeyXtend\keyxtend.exe");
        let button = Button::of("KeyXtend", exe, "KeyXtend Settings");
        let want = Button {
            id: "KeyXtend.Settings".to_owned(),
            command: r#""C:\Program Files\KeyXtend\keyxtend.exe" --settings"#.to_owned(),
            name: "KeyXtend Settings".to_owned(),
            icon: r"C:\Program Files\KeyXtend\keyxtend.exe,-2".to_owned(),
        };
        assert_eq!(button, Some(want));
    }
}
