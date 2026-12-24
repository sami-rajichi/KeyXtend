//! uiAccess in a finished program (ADR-0108): the stage proves that its program asks for nothing and takes the switch,
//! and `dev-install` turns it on in a copy before it signs that. The Windows adapter's own files do both, taken in by
//! their path, as the build tool depends on no adapter (tidy rule D2).

use std::path::Path;

use super::DevError;
use super::stage::StageError;
use switch::Refusal;

#[path = "../../../crates/kx-platform-windows/src/uiaccess/pe.rs"]
#[rustfmt::skip]
pub(crate) mod pe;
#[allow(
    dead_code,
    reason = "Only the installer's helper reads a program's answer alone."
)]
#[path = "../../../crates/kx-platform-windows/src/uiaccess/switch.rs"]
#[rustfmt::skip]
pub(crate) mod switch;

/// Where any program's manifest says whether it asks for uiAccess, and the value that does.
pub(crate) const ELEMENT: &str = "requestedExecutionLevel";
pub(crate) const ATTRIBUTE: &str = "uiAccess";
pub(crate) const ON: &str = "true";
/// Where a manifest says which rights the program asks for, and the value that asks for an administrator.
pub(crate) const LEVEL: &str = "level";
pub(crate) const ADMIN: &str = "requireAdministrator";

/// Fails unless the program at `path` asks for no uiAccess and takes the switch; the file is only read.
pub(crate) fn ready(path: &Path) -> Result<(), DevError> {
    let mut program = std::fs::read(path)?;
    switch::turn_on(&mut program).map_err(|why| refused(path, why))
}

/// Turns uiAccess on in the program at `path`, before it is signed.
pub(crate) fn turn_on(path: &Path) -> Result<(), DevError> {
    let mut program = std::fs::read(path)?;
    switch::turn_on(&mut program).map_err(|why| refused(path, why))?;
    Ok(std::fs::write(path, program)?)
}

/// The refusal of the program at `path`, by its file name, for `why`.
fn refused(path: &Path, why: Refusal) -> DevError {
    let exe = path.file_name().unwrap_or_default();
    let exe = exe.to_string_lossy().into_owned();
    StageError::UiAccess { exe, why }.into()
}

#[cfg(test)]
pub(crate) use tests::{admin_program, program, unpinned, with_manifest};
#[cfg(test)]
mod tests;
