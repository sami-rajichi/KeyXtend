//! The app without Qt: the command line, the one running copy, the quiet panic hook, the log, the hidden run, the
//! words', the clipboard history's, Quick-fill's, voice typing's and Snip's folders, Snip's ports, and the kernel with
//! every module over the hub the UI shares, and `os`, the system's adapter as the boot uses it.
//! `main.rs` adds Qt's loop.

#![forbid(unsafe_code)]

/// The workspace root, from this crate's folder; only a debug build and the voice gate build read under it.
#[cfg(any(debug_assertions, feature = "gate-voice"))]
macro_rules! root {
    () => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/../..")
    };
}

pub mod args;
pub mod boot;
pub mod clip;
pub mod copy;
pub mod drain;
#[cfg(test)]
#[path = "../tests/common/fakes.rs"]
mod fakes;
pub mod hidden;
#[cfg(debug_assertions)]
pub mod layouts_debug;
pub mod log;
pub mod os;
#[cfg(feature = "gate-voice")]
pub mod played;
pub mod quiet;
pub mod relay;
pub mod snip;
pub mod vault;
pub mod voice;
pub mod words;

/// True in the build whose manifest asks for uiAccess (`build.rs` sets `kx_ui_access`), which loads libraries only from
/// the app's folder and System32, and plugins and QML only from the app's folder; other builds find Qt through `PATH`.
pub const UI_ACCESS: bool = cfg!(kx_ui_access);
/// True in every release build (`build.rs` sets `kx_no_console`), which opens no console window; it holds each
/// uiAccess build, and also the gate-only one.
pub const NO_CONSOLE: bool = cfg!(kx_no_console);
