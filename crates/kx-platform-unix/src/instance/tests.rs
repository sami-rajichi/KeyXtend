use super::*;
use kx_platform::ui::Answer;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The shipped table, which must parse.
fn shipped() -> &'static Table {
    table().unwrap()
}

#[test]
fn the_shipped_table_parses_with_a_wait_and_private_modes() {
    let table = shipped();
    assert!(
        table.read() > Duration::ZERO,
        "a zero wait is refused by the socket"
    );
    assert_eq!(table.file_mode, 0o600);
    assert_eq!(
        kx_platform::owned::mode(),
        Some(0o700),
        "the folder's shared mode"
    );
    let names = [&table.lock, &table.socket, &table.ending];
    assert!(names.iter().all(|n| !n.is_empty() && !n.contains('/')));
    assert!(names[0] != names[1] && names[1] != names[2] && names[0] != names[2]);
}

#[test]
fn each_command_reads_back_from_its_shared_name() {
    for command in Command::ALL {
        assert_eq!(decode(command.name().as_bytes()), Some(command));
    }
    assert_eq!(limit(), 9, "one past the longest name");
}

#[test]
fn anything_but_a_whole_name_is_refused() {
    for bytes in [
        &b""[..],
        b"Show",
        b"show\n",
        b" show",
        b"showquit",
        b"quit\0",
        b"\xff",
    ] {
        assert_eq!(decode(bytes), None, "{bytes:?}");
    }
}

#[test]
fn the_paths_sit_in_the_apps_folder_inside_an_absolute_runtime_folder() {
    let root = std::env::temp_dir().join("runtime");
    let paths = Paths::of(shipped(), Some(root.clone().into()), "KeyXtend").unwrap();
    assert_eq!(
        (paths.root.as_path(), paths.app.as_str()),
        (root.as_path(), "KeyXtend")
    );
    let folder = root.join("KeyXtend");
    assert_eq!(paths.socket.parent(), Some(folder.as_path()));
}

#[test]
fn no_absolute_runtime_folder_is_a_plain_error() {
    for runtime in [None, Some(OsString::new()), Some("run/user".into())] {
        let got = Paths::of(shipped(), runtime.clone(), "KeyXtend");
        assert_eq!(got, Err(RuntimeError::NoRuntimeDir), "{runtime:?}");
    }
    let text = RuntimeError::NoRuntimeDir.to_string();
    assert!(
        text.contains("runtime folder") && !text.contains('/'),
        "{text}"
    );
}

#[test]
fn a_pid_file_holds_digits_and_at_most_a_line_end() {
    assert_eq!(parse_pid("1234\n"), Some(1234));
    assert_eq!(parse_pid("1234"), Some(1234));
    assert_eq!(parse_pid("2147483647"), Some(2_147_483_647));
    for text in [
        "",
        "\n",
        "0",
        "-1",
        "+1",
        " 1",
        "1 ",
        "12a",
        "1\n\n",
        "2147483648",
    ] {
        assert_eq!(parse_pid(text), None, "{text:?}");
    }
    assert_eq!(PID_CAP, 11, "ten digits and a line end");
}

#[test]
fn no_socket_or_none_listening_is_no_window_and_the_rest_is_refused() {
    assert_eq!(reach_error(ErrorKind::NotFound, Some(2)), UiError::NoWindow);
    assert_eq!(
        reach_error(ErrorKind::ConnectionRefused, Some(111)),
        UiError::NoWindow
    );
    let denied = reach_error(ErrorKind::PermissionDenied, Some(13));
    assert_eq!(denied, UiError::Refused(13));
    assert_eq!(reach_error(ErrorKind::Other, None), UiError::Refused(0));
}

/// `command` as a later copy that waits for no answer hands it over.
fn asked(command: Command) -> Asked {
    let answer = Answer::new(|| {});
    Asked { command, answer }
}

/// A slot whose listener counts its calls.
fn counting() -> (Slot, Arc<AtomicUsize>) {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    let on: OnCommand = Box::new(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    (Arc::new(Mutex::new(Some(on))), count)
}

#[test]
fn a_heard_command_reaches_the_listener_which_stays() {
    let (slot, count) = counting();
    heard(&slot, asked(Command::Show));
    heard(&slot, asked(Command::Quit));
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert!(lock(&slot).is_some());
    heard(&Slot::default(), asked(Command::Show));
}

#[test]
fn a_panicking_listener_stays_and_a_new_one_set_during_the_call_wins() {
    let slot = Slot::default();
    *lock(&slot) = Some(Box::new(|_| panic!("a listener's bug")));
    heard(&slot, asked(Command::Show));
    assert!(lock(&slot).is_some(), "kept after its panic");
    let (fresh, count) = counting();
    let swap = Slot::clone(&slot);
    let taken = Mutex::new(lock(&fresh).take());
    let set: OnCommand = Box::new(move |_| *lock(&swap) = lock(&taken).take());
    *lock(&slot) = Some(set);
    heard(&slot, asked(Command::Show));
    heard(&slot, asked(Command::Quit));
    assert_eq!(
        count.load(Ordering::SeqCst),
        1,
        "the new listener heard the second"
    );
}

proptest::proptest! {
    #[test]
    fn any_bytes_or_text_read_without_panic(bytes in proptest::collection::vec(0u8.., 0..12), text in r"\PC{0,12}") {
        let _ = (decode(&bytes), parse_pid(&text));
    }
}

#[cfg(unix)]
mod unix;
