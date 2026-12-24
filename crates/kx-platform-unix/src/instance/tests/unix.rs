//! The one running copy over real sockets, in a runtime folder of the test's own.

use super::super::UnixInstance;
use super::*;
use kx_platform::ui::{Instance, Running};
use kx_test_support::tempdir::TempDir;
use rustix::process::Signal;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::mpsc::{self, Receiver};

mod handed;
mod links;

/// The app name the tests use, so a real copy never meets them.
const APP: &str = "KeyXtendTest";
/// The longest a test waits for a command to arrive; it never sleeps.
const WAIT: Duration = Duration::from_secs(10);
/// The variable that makes `child_waits_on_stdin` wait.
const CHILD: &str = "KX_INSTANCE_CHILD";
/// The room for a socket's path on macOS, its end included (`sun_path`); Linux has 108.
const SUN_PATH: usize = 104;

/// An instance in `root` by `table`.
fn instance_by(root: &TempDir, table: &'static Table) -> UnixInstance {
    UnixInstance::within(table, Some(root.path().into()), APP).unwrap()
}

/// An instance in `root` by the shipped table.
fn instance(root: &TempDir) -> UnixInstance {
    instance_by(root, shipped())
}

/// The paths of the app's folder in `root`.
fn paths(root: &TempDir) -> Paths {
    Paths::of(shipped(), Some(root.path().into()), APP).unwrap()
}

/// A runtime folder of the test's own, ours alone as the real one is, whose socket path fits every system.
fn runtime(label: &str) -> TempDir {
    let root = TempDir::new(label).unwrap();
    fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let socket = paths(&root).socket;
    let long = socket.as_os_str().len();
    assert!(
        long < SUN_PATH,
        "{long} bytes: macOS binds no socket path that long"
    );
    root
}

/// The app's folder in `paths`' runtime folder.
fn folder(paths: &Paths) -> PathBuf {
    paths.root.join(&paths.app)
}

/// File `name` in the app's folder.
fn file(paths: &Paths, name: &str) -> PathBuf {
    folder(paths).join(name)
}

/// The ending mark in the app's folder.
fn ending(paths: &Paths) -> PathBuf {
    file(paths, &shipped().ending)
}

/// The shipped table with a short read wait, kept for the test run.
fn quick() -> &'static Table {
    Box::leak(Box::new(Table {
        read_ms: 50,
        ..toml::from_str(TABLE).unwrap()
    }))
}

/// A listener that sends each command down a channel.
fn channel() -> (OnCommand, Receiver<Command>) {
    let (tx, rx) = mpsc::channel();
    let on: OnCommand = Box::new(move |a| {
        let _ = tx.send(a.command);
    });
    (on, rx)
}

/// The permission bits of `path`.
fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn one_copy_claims_and_a_second_meets_it_until_it_lets_go() {
    let root = runtime("i-claim");
    let (first, second) = (instance(&root), instance(&root));
    let claim = first.claim().unwrap();
    assert!(matches!(second.claim(), Err(Running)));
    drop(claim);
    assert!(second.claim().is_ok(), "free again once dropped");
}

#[test]
fn a_later_copys_commands_reach_the_running_one_and_the_files_are_private() {
    let root = runtime("i-send");
    let (first, second) = (instance(&root), instance(&root));
    let mut claim = first.claim().unwrap();
    assert_eq!(
        second.send(Command::Show),
        Err(UiError::NoWindow),
        "not yet"
    );
    let (on, rx) = channel();
    claim.listen(on).unwrap();
    second.send(Command::Show).unwrap();
    second.send(Command::Quit).unwrap();
    assert_eq!(rx.recv_timeout(WAIT), Ok(Command::Show));
    assert_eq!(rx.recv_timeout(WAIT), Ok(Command::Quit));
    let paths = paths(&root);
    assert_eq!(mode(&folder(&paths)), 0o700);
    assert_eq!(
        (mode(&file(&paths, &shipped().lock)), mode(&paths.socket)),
        (0o600, 0o600)
    );
    drop(claim);
    assert!(!paths.socket.exists(), "the socket goes with the claim");
}

#[test]
fn a_crashed_copys_socket_and_mark_are_cleaned_up() {
    let root = runtime("i-stale");
    let paths = paths(&root);
    fs::create_dir(folder(&paths)).unwrap();
    fs::set_permissions(folder(&paths), fs::Permissions::from_mode(0o700)).unwrap();
    let crashed = UnixListener::bind(&paths.socket).unwrap();
    // A child another test starts could hold it open past the drop.
    let _ = rustix::net::shutdown(&crashed, rustix::net::Shutdown::Both);
    drop(crashed);
    fs::write(ending(&paths), "1\n").unwrap();
    let (first, second) = (instance(&root), instance(&root));
    assert_eq!(
        second.send(Command::Show),
        Err(UiError::NoWindow),
        "none listens"
    );
    let mut claim = first.claim().unwrap();
    assert!(!ending(&paths).exists() && !paths.socket.exists());
    let (on, rx) = channel();
    claim.listen(on).unwrap();
    second.send(Command::Show).unwrap();
    assert_eq!(rx.recv_timeout(WAIT), Ok(Command::Show));
}

#[test]
fn a_garbled_word_and_a_silent_copy_are_skipped() {
    let root = runtime("i-junk");
    let quick = quick();
    let (first, second) = (instance_by(&root, quick), instance_by(&root, quick));
    let mut claim = first.claim().unwrap();
    let (on, rx) = channel();
    claim.listen(on).unwrap();
    let mut junk = UnixStream::connect(&paths(&root).socket).unwrap();
    junk.write_all(b"showshow").unwrap();
    drop(junk);
    let _silent = UnixStream::connect(&paths(&root).socket).unwrap();
    second.send(Command::Quit).unwrap();
    assert_eq!(rx.recv_timeout(WAIT), Ok(Command::Quit));
    assert!(rx.try_recv().is_err(), "nothing else was heard");
}

#[test]
fn a_word_whose_sender_stays_open_is_heard_once_the_wait_ends() {
    let root = runtime("i-peer");
    let mut claim = instance_by(&root, quick()).claim().unwrap();
    let (on, rx) = channel();
    claim.listen(on).unwrap();
    let mut peer = UnixStream::connect(&paths(&root).socket).unwrap();
    peer.write_all(b"show").unwrap();
    assert_eq!(
        rx.recv_timeout(WAIT),
        Ok(Command::Show),
        "one read, one wait"
    );
    drop(peer);
}

#[test]
fn a_deaf_copy_is_marked_and_never_ends_itself() {
    let root = runtime("i-deaf");
    let (first, second) = (instance(&root), instance(&root));
    let mut claim = first.claim().unwrap();
    let (on, _rx) = channel();
    claim.listen(on).unwrap();
    claim.deafen();
    let paths = paths(&root);
    assert_eq!(second.send(Command::Show), Err(UiError::NoWindow));
    assert!(matches!(second.claim(), Err(Running)), "the lock stays");
    let pid = parse_pid(&fs::read_to_string(ending(&paths)).unwrap());
    assert_eq!(pid, Some(std::process::id()));
    assert_eq!(mode(&ending(&paths)), 0o600);
    assert_eq!(
        second.end_stuck(WAIT),
        Err(UiError::NoWindow),
        "this process"
    );
    drop(claim);
    assert!(!ending(&paths).exists(), "the mark goes with the claim");
}

#[test]
fn a_folder_open_to_others_runs_unchecked_and_hears_no_one() {
    let root = runtime("i-open");
    let paths = paths(&root);
    fs::create_dir(folder(&paths)).unwrap();
    fs::set_permissions(folder(&paths), fs::Permissions::from_mode(0o755)).unwrap();
    let (first, second) = (instance(&root), instance(&root));
    let mut claim = first.claim().unwrap();
    assert!(
        second.claim().is_ok(),
        "the OS cannot check, so each runs alone"
    );
    let (on, _rx) = channel();
    assert!(matches!(claim.listen(on), Err(UiError::Refused(_))));
    assert!(matches!(
        second.send(Command::Show),
        Err(UiError::Refused(_))
    ));
}

/// This test program, started again to run `child_waits_on_stdin` alone, waiting on a pipe.
fn waiting_child() -> Child {
    let me = std::env::current_exe().unwrap();
    let name = "instance::tests::unix::child_waits_on_stdin";
    std::process::Command::new(me)
        .args(["--exact", name, "--ignored", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
}

/// Another program, once it runs, as until then the system may still show ours in its place.
fn cat() -> Child {
    let mut cat = std::process::Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    cat.stdin.as_mut().unwrap().write_all(b"x").unwrap();
    cat.stdout.as_mut().unwrap().read_exact(&mut [0]).unwrap();
    cat
}

/// Marks `pid` as the ending copy in `root`'s app folder.
fn mark(root: &TempDir, pid: u32) -> Paths {
    let paths = paths(root);
    fs::create_dir(folder(&paths)).unwrap();
    fs::set_permissions(folder(&paths), fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(ending(&paths), format!("{pid}\n")).unwrap();
    paths
}

#[test]
#[ignore = "a child process for the stuck-copy test; it waits only when that test starts it"]
fn child_waits_on_stdin() {
    if std::env::var_os(CHILD).is_some() {
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
    }
}

#[test]
fn a_stuck_copy_of_this_program_is_ended() {
    let root = runtime("i-end");
    let mut child = waiting_child();
    mark(&root, child.id());
    assert_eq!(instance(&root).end_stuck(WAIT), Ok(()));
    let status = child.wait().unwrap();
    assert_eq!(status.signal(), Some(Signal::KILL.as_raw()));
}

#[test]
fn another_program_named_by_the_mark_is_left_alone() {
    let root = runtime("i-other");
    let mut other = cat();
    mark(&root, other.id());
    assert_eq!(instance(&root).end_stuck(WAIT), Err(UiError::NoWindow));
    assert!(other.try_wait().unwrap().is_none(), "still running");
    other.kill().unwrap();
    let _ = other.wait();
}
