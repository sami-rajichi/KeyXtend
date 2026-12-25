//! The app's entry point on every system: the command line, the one running copy, the log, the kernel with the modules
//! the system offers, then Qt's loop on this thread while the kernel drains the UI's requests on its own.
// Every release build on Windows (`kx_no_console`, from `build.rs`) opens no console window, which would take the
// foreground.
#![cfg_attr(kx_no_console, windows_subsystem = "windows")]
#![forbid(unsafe_code)]

mod qt;
mod run;

use keyxtend::os::{Os, OsPlatform};
use std::process::ExitCode;

fn main() -> ExitCode {
    // First, so no later step can crash with its memory in a report; a refusal never keeps the keyboard from starting.
    if let Err(e) = OsPlatform::private_crashes() {
        eprintln!("{e}");
    }
    if run::main().failed() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
