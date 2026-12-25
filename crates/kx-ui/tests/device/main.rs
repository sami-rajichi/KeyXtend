//! One graphics device for every window (ADR-0021), over the app's QML and a hub with a fake face: the shared device,
//! the end of a start, the release and give-back after a look, language or clipboard change, the soft shadows' adopter,
//! losses, failed windows, fonts and the fallback, each step told in `rig::run`, then a second run with no device
//! (`software`). Qt wants its app object on the main thread, so this binary runs without the test harness, and its
//! probes exist only in debug builds, so release builds check nothing.

#![allow(
    clippy::expect_used,
    reason = "the shared board helper runs only in tests, where a failed setup should fail the test"
)]

#[cfg(debug_assertions)]
#[path = "../shared/board.rs"]
mod board;
#[cfg(debug_assertions)]
mod checks;
#[cfg(debug_assertions)]
mod face;
#[cfg(debug_assertions)]
mod give;
#[cfg(debug_assertions)]
mod lang;
#[cfg(debug_assertions)]
mod left;
#[cfg(debug_assertions)]
mod logs;
#[cfg(debug_assertions)]
mod rebuild;
#[cfg(debug_assertions)]
mod rig;
#[cfg(debug_assertions)]
mod software;
#[cfg(debug_assertions)]
mod start;

use std::process::ExitCode;

/// Qt's platform variable, and the X11 platform the app draws on in Linux, where it shares the device.
#[cfg(debug_assertions)]
const PLATFORM_VAR: &str = "QT_QPA_PLATFORM";
#[cfg(debug_assertions)]
const X11: &str = "xcb";

#[cfg(debug_assertions)]
fn main() -> ExitCode {
    if !cfg!(any(windows, target_os = "linux")) {
        eprintln!(
            "macOS shares no graphics device yet (ADR-0021), so this test checks nothing here"
        );
        return ExitCode::SUCCESS;
    }
    let on_x11 = std::env::var(PLATFORM_VAR).is_ok_and(|p| p.starts_with(X11));
    if cfg!(target_os = "linux") && !on_x11 {
        eprintln!(
            "Linux shares the device on Qt's X11 platform, as the app draws, so this run checks nothing"
        );
        return ExitCode::SUCCESS;
    }
    let outcome = if software::asked() {
        software::run()
    } else {
        rig::run().and_then(|()| software::again())
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(debug_assertions))]
fn main() -> ExitCode {
    eprintln!("the device test needs a debug build's probes, so it checks nothing here");
    ExitCode::SUCCESS
}
