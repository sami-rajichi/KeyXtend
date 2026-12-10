//! The open-apps port: the apps open now, for the list of apps that need real key presses.

use kx_module_api::Redacted;
use kx_module_api::ports::Pixels;
use std::time::Duration;

/// One open app, as its front window shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenApp {
    /// The platform's app id, as `[keyboard] key_apps` stores it, such as a program's file name.
    pub id: String,
    /// The window's title, shown to the user and never logged.
    pub title: Redacted<String>,
    /// The window's own icon, when it has one.
    pub icon: Option<Pixels>,
}

/// What one list of the open apps asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppsAsk {
    /// At most this many rows.
    pub most: usize,
    /// Each icon's side in physical pixels, up to the system's largest; 0 gives no icons.
    pub icon_px: u32,
    /// The longest wait for one window to hand its icon.
    pub icon_wait: Duration,
    /// The longest wait for every window of the list together; past it, only icons that need no wait.
    pub list_wait: Duration,
}

/// The apps open now.
pub trait OpenApps: Send + Sync {
    /// The visible apps but ours, one row per app id, front first, as `ask` says. It waits on the apps' windows for
    /// `ask`'s bounded time, so never call it on the UI, hook or tray thread.
    fn list(&self, ask: AppsAsk) -> Vec<OpenApp>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_never_prints_its_title() {
        let app = OpenApp {
            id: "scrcpy.exe".into(),
            title: Redacted::new("Secret plan.txt".into()),
            icon: None,
        };
        let shown = format!("{app:?}");
        assert!(shown.contains("scrcpy.exe"), "{shown}");
        assert!(!shown.contains("Secret"), "{shown}");
    }
}
