//! The names Windows knows a running copy by: its session's mutex and its Settings window's taskbar group. The installer
//! needs the same ones, so `cargo xtask` takes this file in by its path, as the build tool depends on no adapter.
#![cfg_attr(
    not(windows),
    allow(dead_code, reason = "The names serve only the Windows calls.")
)]

/// The session namespace: a named object in it is seen only inside this user session.
const SESSION: &str = r"Local\";
/// Ends the name of the mutex the running copy holds.
const MUTEX_TAIL: &str = ".Running";
/// Ends the app ID of the Settings window, after the app's name.
const SETTINGS_TAIL: &str = ".Settings";

/// The session-local mutex name of app `app`.
#[must_use]
pub fn mutex(app: &str) -> String {
    format!("{SESSION}{app}{MUTEX_TAIL}")
}

/// The app ID of app `app`'s Settings window, which its Start-menu entry shares, so both make one taskbar group.
#[must_use]
pub fn settings_id(app: &str) -> String {
    format!("{app}{SETTINGS_TAIL}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mutex_is_session_local_and_follows_the_app() {
        assert_eq!(mutex("KeyXtend"), r"Local\KeyXtend.Running");
        assert_ne!(mutex("A"), mutex("B"));
    }

    #[test]
    fn the_settings_group_follows_the_app() {
        assert_eq!(settings_id("KeyXtend"), "KeyXtend.Settings");
        assert_ne!(settings_id("A"), settings_id("B"));
    }
}
