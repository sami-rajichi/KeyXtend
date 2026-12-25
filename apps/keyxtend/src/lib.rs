//! The app without Qt: the command line, what the About page tells, the one running copy, the quiet panic hook, the
//! log, the hidden run, the words', the clipboard history's, Quick-fill's, voice typing's and Snip's folders, Snip's
//! ports, the start at sign-in, the simple way's note, the message of a start that failed, and the kernel with every
//! module over the hub the UI shares, and `os`, the system's adapter as the boot uses it. `main.rs` adds Qt's loop.

#![forbid(unsafe_code)]

/// The workspace root, from this crate's folder; only a debug build and the voice gate build read under it.
#[cfg(any(debug_assertions, feature = "gate-voice"))]
macro_rules! root {
    () => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/../..")
    };
}

pub mod about;
pub mod args;
pub mod boot;
pub mod clip;
pub mod copy;
#[cfg(feature = "gate-input")]
pub mod deaf;
pub mod drain;
#[cfg(test)]
#[path = "../tests/common/fakes.rs"]
mod fakes;
pub mod hidden;
#[cfg(debug_assertions)]
pub mod layouts_debug;
pub mod log;
pub mod news;
pub mod nostart;
pub mod os;
#[cfg(feature = "gate-voice")]
pub mod played;
#[cfg(feature = "gate-input")]
pub mod posed;
pub mod quiet;
pub mod relay;
pub mod signin;
pub mod simple;
pub mod snip;
pub mod vault;
pub mod voice;
pub mod words;

/// True in every release build on Windows but the gate-only ones (`build.rs` sets `kx_pinned`, ADR-0108): it loads
/// libraries only from the app's folder and System32, and plugins and QML only from the app's folder.
pub const PINNED: bool = cfg!(kx_pinned);
/// True in every release build (`build.rs` sets `kx_no_console`), which opens no console window; it holds each pinned
/// build, and also the gate-only ones.
pub const NO_CONSOLE: bool = cfg!(kx_no_console);

/// True in a build people get: a release build with no gate-only feature. Only it shows the simple way's note, so a test
/// or gate run never has a banner it did not ask for.
pub const SHIPPED: bool = cfg!(not(any(
    debug_assertions,
    feature = "gate-input",
    feature = "gate-voice"
)));

/// True in the builds that find Qt through `PATH`: debug ones, the gate-only ones, and other systems' own.
const FREE: bool = cfg!(any(
    not(windows),
    debug_assertions,
    feature = "gate-input",
    feature = "gate-voice"
));
const _: () = assert!(PINNED || FREE, "a release build must pin its folders");
