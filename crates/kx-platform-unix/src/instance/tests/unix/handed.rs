//! What a later copy sees of its command over the socket: a late answer, none, an older version's closed stream, and
//! the end of the process the lock file names, only when it is a copy of ours.

use super::*;
use crate::instance::handed::Open;
use kx_platform::ui::{Answer, Claim, Handed, Reply};
use std::net::Shutdown;

/// A listener that hands each answer over instead of giving it, and where the answers arrive.
fn owes() -> (OnCommand, Receiver<Answer>) {
    let (tx, rx) = mpsc::channel();
    let on: OnCommand = Box::new(move |a| {
        let _ = tx.send(a.answer);
    });
    (on, rx)
}

/// The lock file in `root`'s app folder.
fn lock_file(root: &TempDir) -> PathBuf {
    file(&paths(root), &shipped().lock)
}

/// `Show` handed to a silent copy in `root` whose lock file names `pid`.
fn silent(root: &TempDir, pid: u32) -> (Box<dyn Claim>, Receiver<Answer>, Box<dyn Handed>) {
    let mut claim = instance(root).claim().unwrap();
    let (on, owed) = owes();
    claim.listen(on).unwrap();
    fs::write(lock_file(root), format!("{pid}\n")).unwrap();
    let handed = instance(root).hand(Command::Show).unwrap();
    (claim, owed, handed)
}

#[test]
fn a_command_is_taken_only_once_its_answer_is_given_from_any_thread() {
    let root = runtime("h-late");
    let mut claim = instance(&root).claim().unwrap();
    let (on, owed) = owes();
    claim.listen(on).unwrap();
    for command in Command::ALL {
        let mut handed = instance(&root).hand(command).unwrap();
        let answer = owed.recv_timeout(WAIT).unwrap();
        assert_eq!(handed.reply(), Reply::Waiting, "{command:?} was heard only");
        answer.give();
        assert_eq!(handed.reply(), Reply::Taken, "{command:?}");
        assert_eq!(handed.reply(), Reply::Taken, "and stays so");
    }
}

#[test]
fn a_copy_that_stops_hearing_is_gone_with_or_without_its_answer() {
    for dropped in [false, true] {
        let root = runtime("h-gone");
        let (mut claim, owed, mut handed) = silent(&root, 0);
        let answer = owed.recv_timeout(WAIT).unwrap();
        let answer = (!dropped).then_some(answer);
        assert_eq!(handed.reply(), Reply::Waiting);
        claim.deafen();
        assert_eq!(handed.reply(), Reply::Gone);
        drop(answer);
    }
}

/// A worker that is just starting holds the running copy's open files, so dropping a stream alone would tell nothing.
#[test]
fn a_stream_that_another_program_still_holds_ends_all_the_same() {
    let (mut copy, running) = UnixStream::pair().unwrap();
    copy.set_nonblocking(true).unwrap();
    copy.shutdown(Shutdown::Write).unwrap();
    let held = running.try_clone().unwrap();
    let open = Open::default();
    let answer = open.keep(running);
    open.close();
    let mut came = Vec::new();
    assert_eq!(copy.read_to_end(&mut came).unwrap(), 1, "heard, then ended");
    drop((held, answer));
}

/// An older version reads the word and closes the stream, with no byte back.
#[test]
fn an_older_version_counts_as_having_taken_the_command_once_it_closed_the_stream() {
    let root = runtime("h-older");
    let _held = instance(&root).claim().unwrap();
    let older = UnixListener::bind(&paths(&root).socket).unwrap();
    let mut handed = instance(&root).hand(Command::Settings).unwrap();
    assert_eq!(handed.reply(), Reply::Waiting, "not heard yet");
    let (mut stream, _) = older.accept().unwrap();
    let mut word = String::new();
    stream.read_to_string(&mut word).unwrap();
    assert_eq!(word, Command::Settings.name());
    // As a close, which a child another test starts could hold back for a moment; macOS refuses `Both` here, as the
    // sender's half is shut.
    stream.shutdown(Shutdown::Write).unwrap();
    assert_eq!(handed.reply(), Reply::Taken);
}

#[test]
fn the_lock_file_names_the_running_copy_alone() {
    let root = runtime("h-lock");
    let claim = instance(&root).claim().unwrap();
    drop(claim);
    fs::write(lock_file(&root), "4294967295 of an earlier copy\n").unwrap();
    let _claim = instance(&root).claim().unwrap();
    let text = fs::read_to_string(lock_file(&root)).unwrap();
    assert_eq!(parse_pid(&text), Some(std::process::id()));
}

#[test]
fn a_silent_copy_of_this_program_is_ended() {
    let root = runtime("h-end");
    let mut child = waiting_child();
    let (_claim, _owed, mut handed) = silent(&root, child.id());
    assert_eq!(handed.reply(), Reply::Waiting);
    assert_eq!(handed.end(WAIT), Ok(()));
    let status = child.wait().unwrap();
    assert_eq!(status.signal(), Some(Signal::KILL.as_raw()));
}

#[test]
fn this_process_and_a_copy_with_no_name_are_never_ended() {
    for pid in [std::process::id(), 0] {
        let root = runtime("h-self");
        let (_claim, _owed, handed) = silent(&root, pid);
        assert_eq!(handed.end(WAIT), Err(UiError::NoWindow), "{pid}");
    }
}

#[test]
fn another_program_and_a_copy_that_came_since_are_left_alone() {
    let root = runtime("h-other");
    let mut other = cat();
    let (claim, _owed, handed) = silent(&root, other.id());
    assert_eq!(handed.end(WAIT), Err(UiError::NoWindow), "not our program");
    drop(claim);
    let mut child = waiting_child();
    let (_claim, _owed, handed) = silent(&root, child.id());
    fs::write(lock_file(&root), "1\n").unwrap();
    assert_eq!(handed.end(WAIT), Err(UiError::NoWindow), "a new copy runs");
    for left in [&mut other, &mut child] {
        assert!(left.try_wait().unwrap().is_none(), "still running");
        left.kill().unwrap();
        let _ = left.wait();
    }
}
