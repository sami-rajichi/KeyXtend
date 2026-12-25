//! After `crash::keep_private`, Windows Error Reporting is not called for the process, and a report made all the same
//! leaves its heap out; what was set before stays. It changes the whole process, so this binary holds one test, and nothing crashes.
#![cfg(windows)]
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    reason = "reads and sets the test's own crash settings; a failed call should fail the test"
)]

use kx_platform_windows::crash;
use windows::Win32::System::Diagnostics::Debug::{
    GetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode, THREAD_ERROR_MODE,
};
use windows::Win32::System::ErrorReporting::{
    WER_FAULT_REPORTING, WER_FAULT_REPORTING_FLAG_NOHEAP, WER_FAULT_REPORTING_FLAG_QUEUE,
    WerGetFlags, WerSetFlags,
};
use windows::Win32::System::Threading::GetCurrentProcess;

/// The process's error mode and its crash-report flags, as Windows tells them.
fn told() -> (THREAD_ERROR_MODE, WER_FAULT_REPORTING) {
    // SAFETY: both only read settings of this very process.
    unsafe {
        (
            THREAD_ERROR_MODE(GetErrorMode()),
            WerGetFlags(GetCurrentProcess()).unwrap(),
        )
    }
}

#[test]
fn a_crash_report_leaves_our_memory_out_and_keeps_the_other_settings() {
    // A process that has just started holds no flags at all, as the app does at its first call.
    crash::keep_private().unwrap();
    let (mode, flags) = told();
    assert!(mode.contains(SEM_NOGPFAULTERRORBOX), "{mode:?}");
    assert_eq!(flags, WER_FAULT_REPORTING_FLAG_NOHEAP);
    // SAFETY: plain settings of this very process.
    unsafe {
        SetErrorMode(SEM_FAILCRITICALERRORS);
        WerSetFlags(WER_FAULT_REPORTING_FLAG_QUEUE).unwrap();
    }
    let others = (SEM_FAILCRITICALERRORS, WER_FAULT_REPORTING_FLAG_QUEUE);
    assert_eq!(told(), others);
    crash::keep_private().unwrap();
    let both = (
        others.0 | SEM_NOGPFAULTERRORBOX,
        others.1 | WER_FAULT_REPORTING_FLAG_NOHEAP,
    );
    assert_eq!(told(), both);
}
