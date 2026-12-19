//! Waiting for an event on a connection with a deadline, and its socket's readiness.

use super::conn::X;
use kx_platform::ui::UiError;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::protocol::Event;

/// The next event on `x`, waited for until `until`; `None` when none came in time.
///
/// # Errors
/// `Refused` when the server went.
pub(crate) fn next_event(x: &X, until: Instant) -> Result<Option<Event>, UiError> {
    let lost = |e| x.refused(ReplyError::ConnectionError(e));
    x.conn.flush().map_err(lost)?;
    loop {
        if let Some(event) = x.conn.poll_for_event().map_err(lost)? {
            return Ok(Some(event));
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        let mut fds = [PollFd::new(x.conn.stream(), PollFlags::IN)];
        match poll(&mut fds, Some(&timespec(left))) {
            Ok(_) | Err(Errno::INTR) => {}
            Err(_) => return Err(UiError::Refused(x.table.codes.lost)),
        }
    }
}

/// `wait` as poll's timeout, saturating.
fn timespec(wait: Duration) -> Timespec {
    Timespec {
        tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(wait.subsec_nanos()),
    }
}
