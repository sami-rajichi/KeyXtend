use super::*;
use kx_crypto::KEY_LEN;
use kx_platform::GUARD_DIR;
use kx_test_support::tempdir::TempDir;
use oo7::zbus::fdo;
use std::sync::Arc;

/// The shipped table.
fn shipped() -> &'static Table {
    SHIPPED.as_ref().unwrap()
}

/// The fault `e` reads as.
fn of(e: &Error) -> Fault {
    fault(e, shipped())
}

/// A bus error the bus daemon sends.
fn bus(e: fdo::Error) -> Error {
    Error::ZBus(zbus::Error::FDO(Box::new(e)))
}

#[test]
fn no_bus_or_no_service_on_it_is_no_service() {
    let none = [
        Error::ZBus(zbus::Error::Address("no bus".into())),
        bus(fdo::Error::ServiceUnknown("org.freedesktop.secrets".into())),
        bus(fdo::Error::NameHasNoOwner("org.freedesktop.secrets".into())),
        Error::Service(ServiceError::ZBus(zbus::Error::Handshake("refused".into()))),
    ];
    for e in none {
        assert_eq!(of(&e), Fault::NoService);
    }
}

#[test]
fn a_call_that_ran_out_of_time_is_a_slow_store_and_a_broken_bus_is_none() {
    let io = |kind: ErrorKind| Error::ZBus(zbus::Error::InputOutput(Arc::new(kind.into())));
    assert_eq!(of(&io(ErrorKind::TimedOut)), Fault::Slow);
    assert_eq!(of(&io(ErrorKind::BrokenPipe)), Fault::NoService);
}

#[test]
fn a_store_that_failed_is_opened_afresh_and_one_without_our_key_is_kept() {
    for (got, kept) in [
        (Ok(()), true),
        (Err(Fault::NoItem), true),
        (Err(Fault::Locked), false),
        (Err(Fault::NoService), false),
    ] {
        let mut link = Link(Some(()));
        link.heed(&got);
        assert_eq!(link.0.is_some(), kept, "{got:?}");
    }
}

#[test]
fn a_locked_service_or_a_dismissed_prompt_reads_as_such() {
    assert_eq!(
        of(&Error::Service(ServiceError::IsLocked("locked".into()))),
        Fault::Locked
    );
    assert_eq!(of(&Error::Dismissed), Fault::Dismissed);
}

#[test]
fn anything_else_is_other() {
    assert_eq!(
        of(&bus(fdo::Error::AccessDenied("no".into()))),
        Fault::Other
    );
    assert_eq!(of(&Error::NotFound("default".into())), Fault::Other);
    assert_eq!(of(&Error::Deleted), Fault::Other);
}

/// A guard whose spare lies in a fresh temporary folder, and that folder's spare folder.
fn guard(label: &str) -> (TempDir, LinuxKeyGuard, PathBuf) {
    let root = TempDir::new(label).unwrap();
    let data = root.path().join("data");
    let folder = data.join(GUARD_DIR);
    (root, LinuxKeyGuard::new(data), folder)
}

#[test]
#[ignore = "needs a session bus with no Secret Service: run alone under dbus-run-session"]
fn without_a_secret_service_the_spare_keeps_the_wrap_key() {
    let (_root, guard, folder) = guard("guard-spare");
    let data = [7; KEY_LEN];
    assert_eq!(
        guard.unwrap(b"wrapped"),
        Err(GuardError::Unavailable),
        "no spare yet"
    );
    let wrapped = guard.wrap(&data).unwrap();
    assert!(folder.is_dir(), "the spare was made");
    let again = LinuxKeyGuard::new(folder.parent().unwrap().to_path_buf());
    assert_eq!(
        &again.unwrap(&wrapped).unwrap()[..],
        &data[..],
        "a later run"
    );
    let mut changed = wrapped;
    changed[0] ^= 1;
    assert_eq!(
        guard.unwrap(&changed),
        Err(GuardError::Unavailable),
        "the store may hold it"
    );
}

#[test]
#[ignore = "needs an unlocked Secret Service of its own, such as gnome-keyring under dbus-run-session"]
fn a_key_wrapped_through_the_secret_service_unwraps_again() {
    let (_root, guard, folder) = guard("guard-store");
    let data = [9; KEY_LEN];
    let first = guard.wrap(&data).unwrap();
    let second = guard.wrap(&data).unwrap();
    assert_ne!(first, second, "a fresh nonce each time");
    for wrapped in [&first, &second] {
        assert_eq!(&guard.unwrap(wrapped).unwrap()[..], &data[..]);
    }
    let mut changed = first.clone();
    changed[0] ^= 1;
    assert_eq!(guard.unwrap(&changed), Err(GuardError::Refused));
    assert!(!folder.exists(), "no spare while the store answers");
}
