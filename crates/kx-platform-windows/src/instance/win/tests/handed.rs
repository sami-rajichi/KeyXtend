//! What a later copy sees of its command: a late answer, none from a window whose thread hangs, an older version's
//! silence, and the end of a child copy that never answers. Every window here is message-only and the tests' own.

use super::super::end::ENDED_EXIT;
use super::super::handed::{mark, unmark};
use super::end::{child_copy, stay};
use super::*;
use crate::hidden;
use crate::window::prop;
use kx_platform::ui::{Answer, Reply};

/// The test the silent child runs.
const CHILD: &str = "instance::win::tests::handed::silent_child";

/// A listener that hands each answer over instead of giving it, and where the answers arrive.
fn owes() -> (OnCommand, Receiver<Answer>) {
    let (tx, rx) = mpsc::channel();
    let on: OnCommand = Box::new(move |a| {
        let _ = tx.send(a.answer);
    });
    (on, rx)
}

#[test]
fn a_command_is_taken_only_once_its_answer_is_given_from_any_thread() {
    let running = app("late");
    let mut claim = running.claim().unwrap();
    let (on, owed) = owes();
    claim.listen(on).unwrap();
    for command in Command::ALL {
        let mut handed = running.hand(command).unwrap();
        let answer = owed.recv_timeout(WAIT).unwrap();
        assert_eq!(handed.reply(), Reply::Waiting, "{command:?} was heard only");
        answer.give();
        assert_eq!(handed.reply(), Reply::Taken, "{command:?}");
    }
}

#[test]
fn a_command_window_whose_thread_hangs_is_seen_without_waiting_for_it() {
    let running = app("hangs");
    let mut claim = running.claim().unwrap();
    let (started_tx, started) = mpsc::channel();
    let (go_tx, go) = mpsc::channel::<()>();
    let (done_tx, done) = mpsc::channel();
    let on: OnCommand = Box::new(move |a| {
        let _ = started_tx.send(());
        let _ = go.recv_timeout(WAIT);
        a.answer.give();
        let _ = done_tx.send(());
    });
    claim.listen(on).unwrap();
    let mut handed = running.hand(Command::Show).unwrap();
    started.recv_timeout(WAIT).unwrap();
    assert_eq!(handed.reply(), Reply::Waiting);
    go_tx.send(()).unwrap();
    done.recv_timeout(WAIT).unwrap();
    assert_eq!(handed.reply(), Reply::Taken, "it was only slow");
}

#[test]
fn a_copy_that_stops_hearing_is_gone_and_ends_nobody() {
    let running = app("gone");
    let mut claim = running.claim().unwrap();
    let (on, _owed) = owes();
    claim.listen(on).unwrap();
    let mut handed = running.hand(Command::Quit).unwrap();
    claim.deafen();
    assert_eq!(handed.reply(), Reply::Gone);
    assert_eq!(handed.end(WAIT), Err(UiError::NoWindow));
}

/// The later copy looks while the window goes: what it kept there is gone already, but nobody answered.
#[test]
fn a_window_that_goes_gives_no_answer_and_keeps_nothing_of_the_later_copies() {
    let running = app("goes");
    let proc = Some(hidden::answer as _);
    let copy = Hidden::start(running.class.clone(), Kind::MessageOnly, proc, || {}).unwrap();
    let window = window_of(&running).unwrap();
    mark(window);
    let mut handed = running.hand(Command::Show).unwrap();
    let names = ["Asked.1", "Asked", "Other"].map(wide);
    let kept = || {
        names
            .each_ref()
            .map(|n| prop::value(window, PCWSTR(n.as_ptr())))
    };
    for name in &names {
        prop::put(window, PCWSTR(name.as_ptr()), 7).unwrap();
    }
    assert_eq!(handed.reply(), Reply::Waiting);
    unmark(window);
    assert_eq!(handed.reply(), Reply::Gone);
    assert_eq!(kept(), [0, 7, 7], "only what waits for an answer");
    copy.stop();
}

/// A command window as an older version makes it: no mark, and no answer to anything.
#[test]
fn an_older_version_counts_as_having_taken_the_command() {
    let running = app("older");
    let proc = Some(hidden::answer as _);
    let older = Hidden::start(running.class.clone(), Kind::MessageOnly, proc, || {}).unwrap();
    for command in [Command::Show, Command::Quit] {
        assert_eq!(running.hand(command).unwrap().reply(), Reply::Taken);
    }
    older.stop();
}

/// An older version's start posts no process id, and another program may post anything there.
#[test]
fn a_command_with_no_one_to_answer_is_still_heard() {
    let running = app("nobody");
    let mut claim = running.claim().unwrap();
    let (on, owed) = owes();
    claim.listen(on).unwrap();
    for asker in [0, -1, isize::MAX] {
        assert!(post_as(&running, code(Command::Show), asker));
        owed.recv_timeout(WAIT).unwrap().give();
    }
}

/// Posts command `code` for the process `asker`, as any program could.
#[allow(unsafe_code, reason = "Posts a message to the test's own window.")]
fn post_as(copy: &WinInstance, code: usize, asker: isize) -> bool {
    let (code, asker) = (WPARAM(code), LPARAM(asker));
    window_of(copy).is_some_and(|w| {
        // SAFETY: the post carries plain numbers.
        unsafe { PostMessageW(Some(w), COMMAND_MSG, code, asker) }.is_ok()
    })
}

/// The command window of `copy`.
#[allow(unsafe_code, reason = "Finds the test's own window.")]
fn window_of(copy: &WinInstance) -> Option<HWND> {
    let class = PCWSTR(copy.class.as_ptr());
    // SAFETY: the class name ends with a null.
    unsafe { FindWindowExW(Some(HWND_MESSAGE), None, class, PCWSTR::null()) }.ok()
}

#[test]
fn a_newer_versions_command_is_answered_though_it_is_not_known() {
    let running = app("newer");
    let mut claim = running.claim().unwrap();
    let (on, owed) = owes();
    claim.listen(on).unwrap();
    let mut handed = running.hand(Command::Show).unwrap();
    let _kept = owed.recv_timeout(WAIT).unwrap();
    let mine = isize::try_from(std::process::id()).unwrap();
    assert!(post_as(&running, usize::MAX, mine));
    assert!(post_as(&running, code(Command::Quit), 0));
    let _next = owed.recv_timeout(WAIT).unwrap();
    assert_eq!(handed.reply(), Reply::Taken, "it works, so it said so");
}

#[test]
fn a_silent_copy_of_this_program_is_ended_and_its_session_freed() {
    let (mut child, running) = child_copy(CHILD, "silent");
    let mut handed = running.hand(Command::Show).unwrap();
    assert_eq!(handed.reply(), Reply::Waiting);
    assert_eq!(handed.end(WAIT), Ok(()));
    let code = child.wait().unwrap().code();
    assert_eq!(code, i32::try_from(ENDED_EXIT).ok(), "ended, not exited");
    assert_eq!(handed.reply(), Reply::Gone);
    assert!(running.claim().is_ok(), "the session is free");
}

#[test]
fn this_process_is_never_ended_though_it_never_answers() {
    let running = app("silentself");
    let mut claim = running.claim().unwrap();
    let (on, _owed) = owes();
    claim.listen(on).unwrap();
    let handed = running.hand(Command::Show).unwrap();
    assert_eq!(handed.end(WAIT), Err(UiError::NoWindow));
    assert!(matches!(running.claim(), Err(Running)), "still held");
}

/// The silent copy the test above starts: it hears each command and answers none, for good.
#[test]
#[ignore = "runs only as the child of the silent-copy test"]
fn silent_child() {
    stay(|_| {});
}
