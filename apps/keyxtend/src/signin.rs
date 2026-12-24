//! Start at sign-in (ADR-0110): a start by the system's entry ends at once while the person has it turned off in
//! Settings, and on a system with no installer the first start ever adds the entry, once.

use crate::hidden::Run;
use kx_kernel::{KERNEL, KernelSettings, SPEC};
use kx_module_api::SettingsError;
use kx_platform::ui::SignIn;
use kx_settings::{FILE_HEADER, Files, peek_section, save};

/// True when this copy ends at once: the system's entry started it (`sign_in`) and the setting in `files` says no.
/// Settings that do not read let it stay, so a damaged file never takes the keyboard away.
///
/// # Errors
/// When the compiled-in `[kernel]` defaults do not read.
pub fn leaves(sign_in: bool, run: &Run, files: &Files) -> Result<bool, SettingsError> {
    if !sign_in {
        return Ok(false);
    }
    let peeked = run.peek(files);
    let kernel = peek_section::<KernelSettings>(peeked.as_ref(), KERNEL, &SPEC)?;
    Ok(!kernel.sign_in)
}

/// Whether `run` can show the switch: a run that saves nothing cannot keep an entry either.
#[must_use]
pub fn offered(port: &dyn SignIn, run: &Run) -> bool {
    port.offered() && !run.is_hidden()
}

/// Adds the entry at the first start ever, on a system whose `port` has no installer to do it. The settings file is
/// written first, so an entry the person removes later never comes back by itself.
pub fn at_first(port: &dyn SignIn, run: &Run, files: &Files) {
    if !port.adds_at_first() || !offered(port, run) || started_before(files) {
        return;
    }
    if let Err(e) = save(files, FILE_HEADER) {
        tracing::warn!(error = %e, "the first settings file was not saved, so no start at sign-in was added");
    } else if let Err(e) = port.add() {
        tracing::warn!(error = %e, "the start at sign-in could not be added");
    }
}

/// True when `files` hold settings from an earlier start, the damaged ones a load set aside among them, or when that
/// cannot be told.
fn started_before(files: &Files) -> bool {
    [&files.settings, &files.previous, &files.broken]
        .iter()
        .any(|f| f.try_exists().unwrap_or(true))
}
