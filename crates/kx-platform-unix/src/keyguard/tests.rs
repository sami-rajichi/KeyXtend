use super::*;

/// What the tests bind each sealed key to.
const AAD: &[u8] = b"tests' own data key";

/// A wrap key of `byte`s.
#[allow(
    clippy::unnecessary_box_returns,
    reason = "the box keeps moves from copying the key"
)]
fn key_of(byte: u8) -> WrapKey {
    wrap_key(&[byte; KEY_LEN]).unwrap()
}

#[test]
fn each_new_wrap_key_is_random() {
    let [a, b] = [new_wrap_key().unwrap(), new_wrap_key().unwrap()];
    assert_ne!(**a, **b);
    assert_ne!(**a, [0; KEY_LEN]);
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
    let data = [9; KEY_LEN];
    let wrapped = sealed(&key_of(1), AAD, &data).unwrap();
    assert_ne!(&wrapped[..], &data[..], "never the plain key");
    let keys = [key_of(2), key_of(1)];
    assert_eq!(
        &opened(&keys, AAD, &wrapped).unwrap()[..],
        &data[..],
        "the second opens"
    );
    assert_eq!(opened(&keys[..1], AAD, &wrapped), Err(GuardError::Refused));
    assert_eq!(opened(&[], AAD, &wrapped), Err(GuardError::Refused));
    assert_eq!(opened(&keys, b"other", &wrapped), Err(GuardError::Refused));
}

#[test]
fn changed_or_short_bytes_are_refused() {
    let keys = [key_of(1)];
    let mut wrapped = sealed(&keys[0], AAD, &[9; KEY_LEN]).unwrap();
    let last = wrapped.len() - 1;
    wrapped[last] ^= 1;
    assert_eq!(opened(&keys, AAD, &wrapped), Err(GuardError::Refused));
    assert_eq!(opened(&keys, AAD, b"short"), Err(GuardError::Refused));
}

#[test]
fn a_key_too_large_to_seal_is_refused() {
    let huge = vec![0; kx_module_api::ports::MAX_BLOB_BYTES + 1];
    assert_eq!(sealed(&key_of(1), b"", &huge), Err(GuardError::Refused));
}
