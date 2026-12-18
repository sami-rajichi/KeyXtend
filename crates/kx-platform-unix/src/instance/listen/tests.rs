//! Each step of hearing a later copy alone, as each system does it: the wait, the word and the sender's user.

use super::super::table;
use super::*;
use kx_test_support::tempdir::TempDir;
use std::io::Write;
use std::net::Shutdown;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

/// The longest a test waits for a thread; it never sleeps.
const WAIT: Duration = Duration::from_secs(10);
/// A word's wait in the tests where it must run out.
const SHORT: Duration = Duration::from_millis(50);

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

/// What `f` gives on a thread of its own, so a wait that never ends fails the test instead of holding it.
fn within<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, RecvTimeoutError> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(WAIT)
}

#[test]
fn a_waiting_copy_ends_the_wait() {
    let (socket, path, _dir) = bound("l-copy");
    let (wake, woken) = UnixStream::pair().unwrap();
    visit(&path, b"show");
    assert_eq!(within(move || woke(&socket, &woken).ok()), Ok(Some(false)));
    drop(wake);
}

#[test]
fn a_closed_wake_ends_the_wait() {
    let (socket, _path, _dir) = bound("l-wake");
    let (wake, woken) = UnixStream::pair().unwrap();
    drop(wake);
    assert_eq!(within(move || woke(&socket, &woken).ok()), Ok(Some(true)));
}

#[test]
fn a_word_ends_at_its_wait_or_at_the_senders_end() {
    let (mut copy, running) = UnixStream::pair().unwrap();
    copy.write_all(b"sho").unwrap();
    let mut bytes = vec![0; limit()];
    let soon = Instant::now() + SHORT;
    assert_eq!(
        word(&running, &mut bytes, soon),
        Some(3),
        "the wait ends it"
    );
    copy.write_all(b"w").unwrap();
    drop(copy);
    let later = Instant::now() + WAIT;
    assert_eq!(
        word(&running, &mut bytes, later),
        Some(1),
        "the end ends it"
    );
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
