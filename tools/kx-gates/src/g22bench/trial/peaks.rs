//! The gate worker's peak memory, read from the system while its job still holds the model: its peak working set, the
//! mapped model file included, and its peak commit, in the product's MB.
#![cfg(windows)]

use kx_module_api::ports::MB;
use kx_platform_windows::worker::WORKER_EXE;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};

use crate::g19chips::procs;
use crate::modlist::kids;
use crate::proc::Process;
use crate::win::size32;

/// A worker's peaks, in MB rounded up.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Peaks {
    /// The most memory it held in RAM.
    pub(super) set_mb: u32,
    /// The most memory it committed.
    pub(super) commit_mb: u32,
}

/// The pid of the one gate worker of ours that runs; an error when none or more run.
pub(super) fn worker() -> Result<u32, String> {
    let ours = kids(&procs::now(), std::process::id(), WORKER_EXE);
    let [pid] = ours[..] else {
        return Err(format!(
            "{} gate workers ran in place of one, so nothing was read",
            ours.len()
        ));
    };
    Ok(pid)
}

/// The peaks of the process `pid`.
pub(super) fn of_pid(pid: u32) -> Result<Peaks, String> {
    of(&Process::to_measure(pid)?)
}

/// The peaks of process `p`.
#[allow(unsafe_code, reason = "Fills a local of the size we pass.")]
pub(super) fn of(p: &Process) -> Result<Peaks, String> {
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size32::<PROCESS_MEMORY_COUNTERS>(),
        ..Default::default()
    };
    // SAFETY: `c` is a live struct of the size passed as `cb`, which the call fills.
    unsafe { GetProcessMemoryInfo(p.handle(), &raw mut c, c.cb) }
        .map_err(|e| format!("the worker's memory: {e}"))?;
    Ok(Peaks {
        set_mb: mb(c.PeakWorkingSetSize),
        commit_mb: mb(c.PeakPagefileUsage),
    })
}

/// `bytes` in whole MB, rounded up and held at the top of a `u32`.
pub(super) fn mb(bytes: usize) -> u32 {
    let whole = u64::try_from(bytes).unwrap_or(u64::MAX).div_ceil(MB);
    u32::try_from(whole).unwrap_or(u32::MAX)
}
