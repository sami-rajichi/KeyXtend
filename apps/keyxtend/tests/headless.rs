//! A command for the running copy needs only the runtime folder: `--quit` from a terminal with no graphical session
//! goes its way, while a copy that would run still refuses to start without one.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, reason = "a failed setup should fail the test")]

use kx_platform::ui::Command as Asked;
use kx_test_support::tempdir::TempDir;
use std::path::Path;
use std::process::{Command, Output};

/// The app's program, which cargo builds for this test.
const PROGRAM: &str = env!("CARGO_BIN_EXE_keyxtend");
/// The variables that name a graphical session, all unset here, as over SSH.
const SESSION: [&str; 3] = ["DISPLAY", "WAYLAND_DISPLAY", "XDG_SESSION_TYPE"];
/// The variables of the user's folders, each set inside the test's own folder.
const HOME: &str = "HOME";
const DATA: &str = "XDG_DATA_HOME";
const RUNTIME: &str = "XDG_RUNTIME_DIR";
/// What the app says when no session can show its windows (`SessionError::NoDisplay`).
const NO_SESSION: &str = "no graphical session";

/// The app run with `args` in the folder `home`, with no graphical session; what it said on standard error.
fn run(home: &Path, args: &[String]) -> (Output, String) {
    let (data, runtime) = (home.join("data"), home.join("run"));
    std::fs::create_dir_all(&runtime).unwrap();
    let mut app = Command::new(PROGRAM);
    for var in SESSION {
        app.env_remove(var);
    }
    let out = app
        .args(args)
        .env(HOME, home)
        .env(DATA, &data)
        .env(RUNTIME, &runtime)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    (out, said)
}

#[test]
fn quit_from_a_terminal_without_a_display_needs_no_session() {
    let home = TempDir::new("headless-quit").unwrap();
    let (out, said) = run(home.path(), &[Asked::Quit.flag()]);
    assert!(out.status.success(), "{said}");
    assert!(!said.contains(NO_SESSION), "{said}");
}

/// A removal may quit a copy that is not there, and only a copy that stays has data to keep.
#[test]
fn quit_with_no_copy_running_leaves_no_data_folder() {
    let home = TempDir::new("headless-left").unwrap();
    let (out, said) = run(home.path(), &[Asked::Quit.flag()]);
    assert!(out.status.success(), "{said}");
    assert!(!home.path().join("data").exists(), "a data folder is left");
}

#[test]
fn a_copy_that_would_run_still_refuses_without_a_display() {
    let home = TempDir::new("headless-run").unwrap();
    let (out, said) = run(home.path(), &[]);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains(NO_SESSION), "{said}");
    let (again, said) = run(home.path(), &[]);
    assert!(
        !again.status.success() && said.contains(NO_SESSION),
        "the lock went: {said}"
    );
}
