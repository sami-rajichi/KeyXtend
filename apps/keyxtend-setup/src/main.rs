//! The installer's helper (ADR-0108, ADR-0115): `--sign` gives the keyboard beside it uiAccess with a certificate made
//! on this PC, and `--remove` takes back all that any run added, each ending with a code from `sign.toml`.
#![forbid(unsafe_code)]

use std::process::ExitCode;

/// What the helper says on any other system.
#[cfg(not(windows))]
const WINDOWS_ONLY: &str = "keyxtend-setup runs only on Windows.";

#[cfg(windows)]
fn main() -> ExitCode {
    use kx_platform_windows::{dll, sign::table::NOT_STARTED, sign::table::TABLE};
    // First of all, so every library loaded at a first call comes from System32 alone.
    if dll::system_only().is_err() {
        return ExitCode::from(NOT_STARTED);
    }
    let Some(t) = TABLE.as_ref() else {
        return ExitCode::from(NOT_STARTED);
    };
    // A stop says only its fixed line below, never a path or a value.
    std::panic::set_hook(Box::new(|_| {}));
    let code = match win::run(t) {
        Ok(()) => t.codes.done,
        Err(fault) => {
            eprintln!("{fault}");
            fault.code(&t.codes)
        }
    };
    ExitCode::from(code)
}

#[cfg(windows)]
mod win {
    use kx_platform_windows::sign::{self, Fault, table::Table, win::Machine};
    use std::ffi::OsString;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    /// Runs the one switch over the program in the helper's own folder; a stop takes the run back as a failure does.
    pub fn run(t: &Table) -> Result<(), Fault> {
        let args: Vec<OsString> = std::env::args_os().skip(1).collect();
        let exe = std::env::current_exe().map_err(|_| Fault::Folder)?;
        let folder = exe.parent().ok_or(Fault::Folder)?;
        let mut pc = Machine::new(t.clone());
        let run = catch_unwind(AssertUnwindSafe(|| sign::run(&mut pc, folder, &args, t)));
        run.unwrap_or(Err(Fault::Stop))
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("{WINDOWS_ONLY}");
    ExitCode::FAILURE
}
