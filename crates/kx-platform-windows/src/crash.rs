//! Crash reports, which could hold text a person typed: Windows Error Reporting is not called for this process, and a
//! report made all the same leaves our heap out. The worker takes this file in by its path (`kx-platform-record`).

use windows::Win32::System::Diagnostics::Debug::{
    GetErrorMode, SEM_NOGPFAULTERRORBOX, SetErrorMode, THREAD_ERROR_MODE,
};
use windows::Win32::System::ErrorReporting::{
    WER_FAULT_REPORTING_FLAG_NOHEAP, WerGetFlags, WerSetFlags,
};
use windows::Win32::System::Threading::GetCurrentProcess;

use std::io;

/// Keeps this process's heap out of Windows' crash reports until it ends, and its other settings as they are. Two
/// settings, as a crash that ends the process at once may pass the first by.
///
/// # Errors
/// Windows' own error when it refuses the second setting; the first always holds.
#[allow(unsafe_code, reason = "Sets how Windows reports a crash of ours.")]
pub fn keep_private() -> io::Result<()> {
    // SAFETY: both take and give plain numbers of this very process.
    unsafe { SetErrorMode(THREAD_ERROR_MODE(GetErrorMode()) | SEM_NOGPFAULTERRORBOX) };
    // SAFETY: the pseudo-handle of this process always holds, and the call only reads its flags.
    let flags = unsafe { WerGetFlags(GetCurrentProcess()) };
    // Windows answers "not found" until a process sets its first flag, so no answer means none.
    let flags = flags.unwrap_or_default() | WER_FAULT_REPORTING_FLAG_NOHEAP;
    // SAFETY: takes a plain number.
    Ok(unsafe { WerSetFlags(flags) }?)
}
