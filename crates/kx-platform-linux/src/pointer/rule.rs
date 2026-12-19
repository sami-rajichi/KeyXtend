//! The one-time setup (ADR-0100): the system's own password window runs a short script as the administrator that writes
//! the udev rule letting the signed-in user open mice and make their copies, then has udev apply it. Nothing here sees
//! the password.

use super::Setup;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

/// True while the rule is not written yet, so the system must be set up before a refused mouse can open.
pub(super) fn needed(s: &Setup) -> bool {
    !Path::new(&s.rule).exists()
}

/// Opens the system's password window for the setup, unless one is open already; it returns at once.
pub(super) fn ask(s: &Setup, asking: &Arc<AtomicBool>) {
    if asking.swap(true, Ordering::AcqRel) {
        return;
    }
    let child = Command::new(&s.prompt)
        .args([
            &s.shell,
            &s.run,
            &s.script,
            &s.shell,
            &s.lines.join("\n"),
            &s.rule,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(e) => {
            asking.store(false, Ordering::Release);
            tracing::warn!(error = %e, "the system's password window did not open for the mouse setup");
            return;
        }
    };
    let flag = Arc::clone(asking);
    let waits = move || {
        let done = child.wait().is_ok_and(|status| status.success());
        flag.store(false, Ordering::Release);
        tracing::info!(done, "the mouse setup ended");
    };
    if let Err(e) = thread::Builder::new().name(s.thread.clone()).spawn(waits) {
        asking.store(false, Ordering::Release);
        tracing::warn!(error = %e, "the mouse setup is not waited for");
    }
}
