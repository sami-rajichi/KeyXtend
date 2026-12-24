//! The one-time setup (ADR-0100): the system's own password window runs a short script as the administrator that writes
//! the udev rule letting the signed-in user open mice and make their copies, then has udev apply it. Nothing here sees
//! the password.

use super::Setup;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

/// What joins the script's steps, so the second runs only once the first is done.
const THEN: &str = " && ";

/// True while neither the setup nor a package put the rule in its place, so the system must be set up before a refused
/// mouse can open.
pub(super) fn needed(s: &Setup) -> bool {
    ![&s.rule, &s.packaged].iter().any(|f| Path::new(f).exists())
}

/// The script the administrator's shell runs: it writes the rule, then has udev apply it.
fn script(s: &Setup) -> String {
    [s.write.as_str(), &s.apply].join(THEN)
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
            &script(s),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pointer::TABLE;
    use kx_test_support::tempdir::TempDir;

    /// The shipped setup with both places of its rule in `dir`.
    fn placed(dir: &Path) -> Setup {
        let shipped = &TABLE.as_ref().expect("the shipped table reads").setup;
        let at = |name: &str| dir.join(name).to_str().unwrap().to_owned();
        Setup {
            rule: at("setup.rules"),
            packaged: at("package.rules"),
            ..shipped.clone()
        }
    }

    #[test]
    fn the_password_is_asked_only_while_no_rule_is_in_place() {
        let dir = TempDir::new("rule").unwrap();
        let s = placed(dir.path());
        assert!(needed(&s));
        for file in [&s.packaged, &s.rule] {
            std::fs::write(file, b"").unwrap();
            assert!(!needed(&s), "{file}");
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn the_setup_writes_the_rule_then_applies_it() {
        let s = &TABLE.as_ref().unwrap().setup;
        assert!(s.write.contains("$1") && s.write.contains("$2"));
        assert!(!s.apply.contains('$'), "a package runs it with nothing");
        assert_eq!(script(s), format!("{} && {}", s.write, s.apply));
    }
}
