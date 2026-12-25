//! Ending a copy stuck after Quit: only one that shows its ending window, runs this same program and is not this
//! process. A child run of this test program stands in for the stuck copy; it opens only message-only windows.

use super::super::end::{ENDED_EXIT, WinOs};
use super::*;
use crate::instance::aim::Os;
use std::io::{BufRead, BufReader};
use std::process::{Command as Child, Stdio};

/// The test the child runs, and the variable that hands it the app name.
const CHILD: &str = "instance::win::tests::end::stuck_child";
const CHILD_APP: &str = "KX_TEST_STUCK_APP";
/// What a child prints once it holds the session as its test wants it.
const READY: &str = "kx-stuck-ready";

#[test]
fn nothing_is_ended_while_no_copy_is_ending() {
    assert_eq!(app("endnone").end_stuck(WAIT), Err(UiError::NoWindow));
    let running = app("endlisten");
    let mut claim = running.claim().unwrap();
    let (on, _rx) = heard_list();
    claim.listen(on).unwrap();
    let none = Err(UiError::NoWindow);
    assert_eq!(running.end_stuck(WAIT), none, "it listens");
    assert_eq!(running.send(Command::Show), Ok(()), "and still hears");
}

#[test]
fn this_process_is_never_ended() {
    let running = app("endself");
    let mut claim = running.claim().unwrap();
    claim.deafen();
    let os = WinOs {
        class: &running.ending,
    };
    let shown = os.next(None).and_then(|w| os.owner(w));
    assert_eq!(shown, Some(std::process::id()), "its ending window is up");
    assert_eq!(running.end_stuck(WAIT), Err(UiError::NoWindow));
    assert!(matches!(running.claim(), Err(Running)), "still held");
}

/// A child run of this test program that claims app `test`'s session and takes Quit, then stays; and that instance.
fn stuck_copy(test: &str) -> (std::process::Child, WinInstance) {
    child_copy(CHILD, test)
}

/// The ignored test `copy` run as a child that holds app `test`'s session, once it is ready; and that instance.
pub(super) fn child_copy(copy: &str, test: &str) -> (std::process::Child, WinInstance) {
    let name = format!("KeyXtendTest.{}.{test}", std::process::id());
    let mut child = Child::new(std::env::current_exe().unwrap())
        .args([copy, "--exact", "--ignored", "--nocapture"])
        .env(CHILD_APP, &name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let out = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut lines = BufReader::new(out).lines().map_while(Result::ok);
        let _ = tx.send(lines.any(|l| l.contains(READY)));
    });
    let ready = rx.recv_timeout(WAIT);
    if ready != Ok(true) {
        let _ = child.kill();
    }
    assert_eq!(ready, Ok(true), "the child holds the session");
    (child, WinInstance::new(&name))
}

#[test]
fn a_stuck_copy_of_this_program_is_ended_and_its_session_freed() {
    let (mut child, running) = stuck_copy("stuck");
    assert_eq!(running.end_stuck(WAIT), Ok(()));
    let code = child.wait().unwrap().code();
    assert_eq!(code, i32::try_from(ENDED_EXIT).ok(), "ended, not exited");
    assert!(running.claim().is_ok(), "the session is free");
}

#[test]
fn an_end_that_outlasts_its_wait_still_counts_as_ended() {
    let (mut child, running) = stuck_copy("slow");
    assert_eq!(running.end_stuck(Duration::ZERO), Ok(()), "asked to end");
    let code = child.wait().unwrap().code();
    assert_eq!(code, i32::try_from(ENDED_EXIT).ok());
    assert!(running.claim().is_ok(), "the session frees once it is gone");
}

/// The stuck copy the tests above start: it claims, stops listening as Quit does, then waits on its input for good.
#[test]
#[ignore = "runs only as the child of the stuck-copy test"]
fn stuck_child() {
    stay(|claim| claim.deafen());
}

/// In a child: claims the session it was named, hears commands but answers none, does `then`, and waits for good.
#[allow(clippy::print_stdout, reason = "Tells the parent test it is ready.")]
pub(super) fn stay(then: impl FnOnce(&mut Box<dyn Claim>)) {
    let Ok(name) = std::env::var(CHILD_APP) else {
        return;
    };
    let running = WinInstance::new(&name);
    let mut claim = running.claim().unwrap();
    claim.listen(Box::new(|_| {})).unwrap();
    then(&mut claim);
    println!("{READY}");
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    drop(claim);
}
