//! Three real processes started in a row while a real copy hangs: one ends it and runs, the others hand their Show to
//! that one, and no new copy is ever ended. Each is a child run of this test program, under a name no real copy has.

use keyxtend::copy::{Reach, Start, start};
use kx_platform::ui::{Command, Instance};
use kx_test_support::tempdir::TempDir;
use kx_ui::UiSettings;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

/// The tests the children run, and the variable that hands them the app name.
const HUNG: &str = "starts::hung_child";
const LATER: &str = "starts::later_child";
const APP: &str = "KX_TEST_STARTS_APP";
/// The variables that name the runtime folder on Linux and macOS, set inside the test's own folder.
const RUNTIME: [&str; 2] = ["XDG_RUNTIME_DIR", "TMPDIR"];
/// What a child says once it hears commands and answers none, runs, or handed its command over.
const HEARS: &str = "kx-starts-hears";
const RAN: &str = "kx-starts-ran";
const DONE: &str = "kx-starts-done";
/// The longest the test waits for a child.
const WAIT: Duration = Duration::from_secs(60);
/// The room for a socket's path on macOS, its end included, and the usual length of its temp folder there.
#[cfg(unix)]
const MACOS: (usize, usize) = (104, 49);

/// The one running copy of app `app` on this system.
#[cfg(windows)]
fn instance(app: &str) -> impl Instance {
    kx_platform_windows::instance::WinInstance::new(app)
}

/// The one running copy of app `app` on this system.
#[cfg(unix)]
fn instance(app: &str) -> impl Instance {
    kx_platform_unix::instance::UnixInstance::new(app).unwrap()
}

/// The app name of this run, short as a socket's path must fit.
fn app() -> String {
    format!("KxTest.{}", std::process::id())
}

/// The children's runtime folder, ours alone as the real one is, or no copy would listen in it.
fn runtime() -> TempDir {
    let home = TempDir::new("st").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let ours = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(home.path(), ours).unwrap();
    }
    home
}

/// Fails on every system when the running copy's socket in `home` would be too long a path in macOS's temp folder.
#[cfg(unix)]
fn fits(home: &Path) {
    use std::os::unix::fs::FileTypeExt;
    let mut files = std::fs::read_dir(home.join(app())).unwrap();
    let socket = files.find_map(|f| {
        let file = f.unwrap();
        let is_socket = file.file_type().unwrap().is_socket();
        is_socket.then(|| file.path())
    });
    let socket = socket.unwrap();
    let own = socket.strip_prefix(std::env::temp_dir()).unwrap();
    let (room, temp) = MACOS;
    let long = temp + own.as_os_str().len();
    assert!(long < room, "{long} bytes: macOS binds no path that long");
}

/// This test program run again for `test` alone, with its runtime folder in `home`, and the word it says.
fn child(test: &str, home: &Path) -> (Child, Receiver<Option<&'static str>>) {
    let mut run = std::process::Command::new(std::env::current_exe().unwrap());
    let mut child = run
        .args([test, "--exact", "--ignored", "--nocapture"])
        .env(APP, app())
        .envs(RUNTIME.map(|var| (var, home)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let out = child.stdout.take().unwrap();
    let (tx, said) = mpsc::channel();
    std::thread::spawn(move || {
        let mut lines = BufReader::new(out).lines().map_while(Result::ok);
        let word = |l: String| [HEARS, RAN, DONE].into_iter().find(|w| l.contains(w));
        let _ = tx.send(lines.by_ref().find_map(word));
        // The child still writes how its run went, which a closed pipe would make a failure.
        lines.for_each(drop);
    });
    (child, said)
}

/// The one test here that really waits, about ten seconds: only real processes show that three starts end one copy
/// once, and a hanging copy is ended only after the app's own whole wait. So a slow PC has as much room as the app
/// gives it.
#[test]
fn three_starts_while_a_copy_hangs_leave_one_new_copy_running() {
    let home = runtime();
    let (mut hung, said) = child(HUNG, home.path());
    assert_eq!(said.recv_timeout(WAIT), Ok(Some(HEARS)));
    #[cfg(unix)]
    fits(home.path());
    let later = [(); 3].map(|()| child(LATER, home.path()));
    let mut ran = Vec::new();
    for (mut copy, said) in later {
        match said.recv_timeout(WAIT) {
            Ok(Some(RAN)) => ran.push(copy),
            Ok(Some(DONE)) => assert!(copy.wait().unwrap().success(), "it ended by itself"),
            other => panic!("a start got no answer: {other:?}"),
        }
    }
    assert_eq!(ran.len(), 1, "one new copy");
    assert!(!hung.wait().unwrap().success(), "the old one was ended");
    let mut new = ran.remove(0);
    assert!(new.try_wait().unwrap().is_none(), "the new one still runs");
    assert!(new.wait().unwrap().success(), "and nobody ended it");
}

/// In a child: says `word`, then waits until the test lets it go or is gone.
#[allow(clippy::print_stdout, reason = "Tells the parent test where it is.")]
fn stay(word: &str) {
    println!("{word}");
    let _ = std::io::stdin().read_to_end(&mut Vec::new());
}

/// The copy that hangs: it holds the session, hears each command and answers none.
#[test]
#[ignore = "runs only as a child of the three-starts test"]
fn hung_child() {
    let Ok(app) = std::env::var(APP) else {
        return;
    };
    let mut claim = instance(&app).claim().unwrap_or_else(|_| panic!("taken"));
    claim.listen(Box::new(|_| {})).unwrap();
    stay(HEARS);
}

/// A later copy with the app's own reach, which answers as a copy that still starts does once it runs. Its pauses are
/// real ones, an exception granted to this test alone.
#[test]
#[ignore = "runs only as a child of the three-starts test"]
fn later_child() {
    let Ok(app) = std::env::var(APP) else {
        return;
    };
    let reach = Reach::of(&UiSettings::from_defaults().unwrap());
    let (_keep, never) = mpsc::channel::<()>();
    let pause = |d| {
        let _ = never.recv_timeout(d);
    };
    match start(&instance(&app), Command::Show, reach, pause) {
        Start::Run { mut claim, .. } => {
            claim.listen(Box::new(|a| a.answer.give())).unwrap();
            stay(RAN);
        }
        Start::Done => stay(DONE),
        Start::Unanswered(e) => panic!("no answer: {e}"),
        Start::Blind => panic!("no copy is reached here"),
    }
}
