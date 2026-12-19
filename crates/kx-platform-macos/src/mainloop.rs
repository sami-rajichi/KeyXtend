//! Work on macOS' main thread (P15), where `AppKit` and the input sources answer: at once when already there, else queued
//! on its loop, waiting a bounded time for an answer.

use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use serde::Deserialize;
use std::sync::LazyLock;
use std::sync::mpsc::sync_channel;
use std::time::Duration;

/// The longest wait for an answer, compiled in; without it nothing waits.
static WAIT: LazyLock<Duration> = LazyLock::new(|| {
    let table = toml::from_str::<Table>(include_str!("mainloop.toml"));
    Duration::from_millis(table.map_or(0, |t| t.wait_ms))
});

/// The table as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    wait_ms: u64,
}

/// Runs `work` on the main thread and gives its answer; `None` when the loop did not reach it in time, though it may
/// still run later.
pub(crate) fn ask<R: Send + 'static>(
    work: impl FnOnce(MainThreadMarker) -> R + Send + 'static,
) -> Option<R> {
    if let Some(main) = MainThreadMarker::new() {
        return Some(work(main));
    }
    let (answer, got) = sync_channel(1);
    later(move |main| {
        // The asker may have stopped waiting.
        let _ = answer.send(work(main));
    });
    got.recv_timeout(*WAIT).ok()
}

/// Runs `work` on the main thread: now when already there, else when its loop comes to it.
pub(crate) fn later(work: impl FnOnce(MainThreadMarker) + Send + 'static) {
    if let Some(main) = MainThreadMarker::new() {
        work(main);
        return;
    }
    DispatchQueue::main().exec_async(move || {
        if let Some(main) = MainThreadMarker::new() {
            work(main);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_wait_is_real() {
        assert!(!WAIT.is_zero());
    }
}
