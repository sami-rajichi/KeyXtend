use super::*;
use kx_crypto::KEY_LEN;
use oo7::zbus::fdo;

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

#[test]
#[ignore = "needs a session bus with no Secret Service: run alone under dbus-run-session"]
fn without_a_secret_service_the_guard_is_unavailable() {
    assert_eq!(
        LinuxKeyGuard.wrap(&[7; KEY_LEN]),
        Err(GuardError::Unavailable)
    );
    assert_eq!(
        LinuxKeyGuard.unwrap(b"wrapped"),
        Err(GuardError::Unavailable)
    );
}

#[test]
#[ignore = "needs an unlocked Secret Service of its own, such as gnome-keyring under dbus-run-session"]
fn a_key_wrapped_through_the_secret_service_unwraps_again() {
    let data = [9; KEY_LEN];
    let first = LinuxKeyGuard.wrap(&data).unwrap();
    let second = LinuxKeyGuard.wrap(&data).unwrap();
    assert_ne!(first, second, "a fresh nonce each time");
    for wrapped in [&first, &second] {
        assert_eq!(&LinuxKeyGuard.unwrap(wrapped).unwrap()[..], &data[..]);
    }
    let mut changed = first.clone();
    changed[0] ^= 1;
    assert_eq!(LinuxKeyGuard.unwrap(&changed), Err(GuardError::Refused));
}
