//! The `Ui` object: the look, the keyboard's and the tray's texts, the notices, the tray icon, where pop-ups go, the
//! overlay and scroll states, the chip lane, the clipboard panel, the selection strip and the app's commands. It follows
//! the system look and hears the hub's wakes on the Qt thread, so make one per app, in the root file.

mod app;
// The bridge sits beside this file, as cxx-qt takes a QML module's bridges from one folder.
#[path = "ui_bridge.rs"]
mod bridge;
mod clip;
mod look;
mod notices;
mod scroll;
mod sel;
mod spots;
mod state;
mod texts;
mod tray;
mod wake;
mod words;

use bridge::qobject;
pub use state::UiRust;
#[cfg(debug_assertions)]
pub use wake::wakes;
