//! Each step of hearing a later copy alone, as each system does it: the wait, the sender's user and the word.

use super::super::table;
use super::*;
use kx_test_support::tempdir::TempDir;
use std::io::Write;
use std::net::Shutdown;
use std::sync::mpsc;
use std::time::Duration;

/// The longest a test waits for the socket's thread; it never sleeps.
const WAIT: Duration = Duration::from_secs(10);

/// A socket in a folder of the test's own, never blocking as the running copy's, and that folder.
fn bound(label: &str) -> (UnixListener, PathBuf, TempDir) {
    let dir = TempDir::new(label).unwrap();
    let path = dir.path().join("s");
    let socket = UnixListener::bind(&path).unwrap();
    socket.set_nonblocking(true).unwrap();
    (socket, path, dir)
}

/// A later copy's visit, as `send` makes it: it writes `word`, shuts its side and goes.
fn visit(path: &Path, word: &[u8]) {
    let mut copy = UnixStream::connect(path).unwrap();
    copy.write_all(word).unwrap();
    copy.shutdown(Shutdown::Write).unwrap();
}

#[test]
fn a_waiting_copy_ends_the_wait_and_the_wake_wins_over_it() {
    let (socket, path, _dir) = bound("l-wait");
    let (wake, woken) = UnixStream::pair().unwrap();
    visit(&path, b"show");
    let (tx, rx) = mpsc::channel();
    // On a thread of its own, so a wait that never ends fails the test instead of holding it.
    thread::spawn(move || {
        let copy = waiting(&socket, &woken).ok();
        drop(wake);
        let _ = tx.send((copy, waiting(&socket, &woken).ok()));
    });
    assert_eq!(rx.recv_timeout(WAIT), Ok((Some(true), Some(false))));
}

#[test]
fn a_whole_read_ends_at_the_senders_end_with_a_short_word() {
    let (mut copy, running) = UnixStream::pair().unwrap();
    copy.write_all(b"show").unwrap();
    copy.shutdown(Shutdown::Write).unwrap();
    running.set_read_timeout(Some(WAIT)).unwrap();
    let mut bytes = vec![0; limit()];
    let got = recv(&running, &mut bytes[..], RecvFlags::WAITALL).map(|(n, _)| n);
    assert_eq!(got, Ok(4));
}

#[test]
fn a_gone_copys_user_and_word_are_read_after_the_accept() {
    let (socket, path, _dir) = bound("l-take");
    visit(&path, b"quit");
    let (stream, _) = socket.accept().unwrap();
    assert_eq!(sender(&stream), Some(ids::user()), "its user, once it went");
    let table = table().unwrap();
    assert_eq!(take(&stream, table, ids::user()), Some(Command::Quit));
}

#[test]
fn another_users_word_is_refused() {
    let (socket, path, _dir) = bound("l-user");
    visit(&path, b"show");
    let (stream, _) = socket.accept().unwrap();
    let stranger = Uid::from_raw(ids::user().as_raw().wrapping_add(1));
    assert_eq!(take(&stream, table().unwrap(), stranger), None);
}
