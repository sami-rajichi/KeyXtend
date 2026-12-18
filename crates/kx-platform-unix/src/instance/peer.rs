//! Another process, held by the system so its id cannot be reused under us, and who sent a command: the calls each
//! system has its own way for.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
pub(super) use linux::{Held, sender};
#[cfg(target_os = "macos")]
pub(super) use macos::{Held, sender};

use rustix::event::Timespec;
use std::time::Duration;

/// `wait` as a system call's timeout, saturating.
pub(super) fn timespec(wait: Duration) -> Timespec {
    Timespec {
        tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(wait.subsec_nanos()),
    }
}
