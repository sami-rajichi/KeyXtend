//! The power dialog on Linux (P15): GNOME's or KDE's own, asked for over D-Bus and answered only by the user; nothing
//! here shuts down or confirms it. The table is tested everywhere, the call only on Linux.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux dialog reads this table; tests cover it everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod dialog;

#[cfg(target_os = "linux")]
pub use dialog::LinuxPower;

use crate::Desktop;
use crate::bus::Ask;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("power.toml");

/// The shipped table; a test proves it reads, and one that does not leaves the dialog unavailable.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The power table (`power.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    wait_ms: u64,
    gnome: Ask,
    kde: Ask,
}

impl Table {
    /// The limit of joining the bus and of starting the dialog's program.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }

    /// The call that opens `desktop`'s dialog; `None` where we know none.
    fn ask(&self, desktop: Desktop) -> Option<&Ask> {
        match desktop {
            Desktop::Gnome => Some(&self.gnome),
            Desktop::Kde => Some(&self.kde),
            Desktop::Other => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_known_desktop_has_its_own_dialog_and_another_has_none() {
        let t = TABLE.as_ref().expect("the shipped power table reads");
        assert!(!t.wait().is_zero());
        let bus = |d| t.ask(d).map(|a| a.bus.as_str());
        assert_eq!(bus(Desktop::Gnome), Some("org.gnome.SessionManager"));
        assert_eq!(bus(Desktop::Kde), Some("org.kde.LogoutPrompt"));
        assert_eq!(bus(Desktop::Other), None);
    }

    /// The calls that power off, restart or log out at once, which must never be in the table.
    #[test]
    fn no_row_names_a_call_that_acts_without_asking_the_user() {
        let t = TABLE.as_ref().unwrap();
        let methods = [Desktop::Gnome, Desktop::Kde].map(|d| t.ask(d).unwrap().method.as_str());
        assert_eq!(methods, ["Shutdown", "promptAll"]);
    }
}
