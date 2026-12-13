use super::*;

/// The shipped table, which must parse.
fn shipped() -> &'static Table {
    SHIPPED.as_ref().unwrap()
}

/// A wrap key of `byte`s.
#[allow(
    clippy::unnecessary_box_returns,
    reason = "the box keeps moves from copying the key"
)]
fn key_of(byte: u8) -> WrapKey {
    wrap_key(&[byte; KEY_LEN]).unwrap()
}

#[test]
fn the_shipped_table_names_one_item_in_the_login_collection() {
    let table = shipped();
    assert_eq!(table.collection, "default");
    assert!(!table.label.is_empty() && !table.aad.is_empty());
    assert!(table.attributes.len() >= 2, "a schema and the app");
    assert!(
        table.wait() > Duration::ZERO && table.wait() < Duration::from_secs(5),
        "a short wait, so start-up never stalls on a hung keyring"
    );
    assert!(
        table
            .no_service
            .iter()
            .all(|n| n.starts_with("org.freedesktop.DBus.Error."))
    );
}

#[test]
fn only_a_missing_wrap_key_is_refused_and_the_rest_is_unavailable() {
    assert_eq!(guard_error(Fault::NoItem), GuardError::Refused);
    for fault in [
        Fault::NoService,
        Fault::NoCollection,
        Fault::Locked,
        Fault::Dismissed,
        Fault::Slow,
        Fault::Other,
    ] {
        assert_eq!(guard_error(fault), GuardError::Unavailable, "{fault:?}");
    }
}

#[test]
fn a_wrap_key_is_exactly_one_key_long() {
    assert_eq!(**key_of(7), [7; KEY_LEN]);
    for len in [0, KEY_LEN - 1, KEY_LEN + 1] {
        assert!(wrap_key(&vec![7; len]).is_none(), "{len}");
    }
}

#[test]
fn a_sealed_key_opens_under_its_wrap_key_alone() {
    let aad = shipped().aad.as_bytes();
    let data = [9; KEY_LEN];
    let wrapped = sealed(&key_of(1), aad, &data).unwrap();
    assert_ne!(&wrapped[..], &data[..], "never the plain key");
    let keys = [key_of(2), key_of(1)];
    assert_eq!(
        &opened(&keys, aad, &wrapped).unwrap()[..],
        &data[..],
        "the second opens"
    );
    assert_eq!(opened(&keys[..1], aad, &wrapped), Err(GuardError::Refused));
    assert_eq!(opened(&[], aad, &wrapped), Err(GuardError::Refused));
    assert_eq!(opened(&keys, b"other", &wrapped), Err(GuardError::Refused));
}

#[test]
fn changed_or_short_bytes_are_refused() {
    let aad = shipped().aad.as_bytes();
    let keys = [key_of(1)];
    let mut wrapped = sealed(&keys[0], aad, &[9; KEY_LEN]).unwrap();
    let last = wrapped.len() - 1;
    wrapped[last] ^= 1;
    assert_eq!(opened(&keys, aad, &wrapped), Err(GuardError::Refused));
    assert_eq!(opened(&keys, aad, b"short"), Err(GuardError::Refused));
}

#[test]
fn a_key_too_large_to_seal_is_refused() {
    let huge = vec![0; kx_module_api::ports::MAX_BLOB_BYTES + 1];
    assert_eq!(sealed(&key_of(1), b"", &huge), Err(GuardError::Refused));
}
