use super::*;
use crate::keyguard::wrap_key;

/// A user id.
const ME: u32 = 1000;
/// The file mode the spare asks for.
const WANT: u32 = 0o600;
/// One key's length on disk.
const LEN: u64 = KEY_LEN as u64;
/// Faults the spare never stands in for.
const OTHERS: [Fault; 3] = [Fault::Slow, Fault::Dismissed, Fault::Other];
/// Faults it does: no store, or a locked one.
const SPARED: [Fault; 3] = [Fault::NoService, Fault::NoCollection, Fault::Locked];

/// A wrap key of `byte`s.
#[allow(
    clippy::unnecessary_box_returns,
    reason = "the box keeps moves from copying the key"
)]
fn key_of(byte: u8) -> WrapKey {
    wrap_key(&[byte; KEY_LEN]).unwrap()
}

/// The first byte of each of `keys`.
fn firsts(keys: &[WrapKey]) -> Vec<u8> {
    keys.iter().map(|k| k[0]).collect()
}

#[test]
fn a_missing_or_locked_store_lets_the_spare_wrap_a_new_key() {
    for fault in SPARED {
        assert_eq!(
            wrapping(Err(fault), || Ok(key_of(2))).unwrap()[0],
            2,
            "{fault:?}"
        );
        assert_eq!(
            wrapping(Err(fault), || Err(Fault::Other)).err(),
            Some(Fault::Other)
        );
    }
}

#[test]
fn a_store_that_answers_or_fails_otherwise_never_reaches_the_spare() {
    let never = || -> Result<WrapKey, Fault> { panic!("the spare was asked") };
    assert_eq!(wrapping(Ok(key_of(1)), never).unwrap()[0], 1);
    for fault in OTHERS {
        assert_eq!(wrapping(Err(fault), never).err(), Some(fault));
    }
}

#[test]
fn a_store_that_answers_is_tried_first_and_the_spare_after() {
    let (keys, answered) = opening(Ok(vec![key_of(1)]), || Ok(Some(key_of(2)))).unwrap();
    assert_eq!((firsts(&keys), answered), (vec![1, 2], true));
    for spare in [Ok(None), Err(Fault::Other)] {
        let (keys, answered) = opening(Ok(vec![key_of(1)]), || spare).unwrap();
        assert_eq!((firsts(&keys), answered), (vec![1], true));
    }
}

#[test]
fn a_missing_or_locked_store_opens_with_the_spare_alone() {
    for fault in SPARED {
        let (keys, answered) = opening(Err(fault), || Ok(Some(key_of(2)))).unwrap();
        assert_eq!((firsts(&keys), answered), (vec![2], false), "{fault:?}");
        assert_eq!(opening(Err(fault), || Ok(None)).err(), Some(fault));
        assert_eq!(opening(Err(fault), || Err(Fault::Other)).err(), Some(fault));
    }
}

#[test]
fn a_store_with_no_item_still_opens_what_the_spare_wrapped() {
    let (keys, answered) = opening(Err(Fault::NoItem), || Ok(Some(key_of(2)))).unwrap();
    assert_eq!((firsts(&keys), answered), (vec![2], true));
    assert_eq!(
        opening(Err(Fault::NoItem), || Ok(None)).err(),
        Some(Fault::NoItem)
    );
}

#[test]
fn a_slow_or_failing_store_never_reads_the_spare() {
    for fault in OTHERS {
        let never = || -> Result<Option<WrapKey>, Fault> { panic!("the spare was read") };
        assert_eq!(opening(Err(fault), never).err(), Some(fault));
    }
}

#[test]
fn only_a_plain_file_of_ours_alone_holding_one_key_is_taken() {
    assert!(alone(true, 0o600, ME, ME, WANT, LEN));
    assert!(alone(true, 0o400, ME, ME, WANT, LEN), "fewer bits");
    for mode in [0o640, 0o604, 0o644, 0o660, 0o700] {
        assert!(!alone(true, mode, ME, ME, WANT, LEN), "{mode:o}");
    }
    assert!(!alone(true, 0o600, ME + 1, ME, WANT, LEN), "another owner");
    assert!(!alone(false, 0o600, ME, ME, WANT, LEN), "not a plain file");
    for len in [0, LEN - 1, LEN + 1] {
        assert!(!alone(true, 0o600, ME, ME, WANT, len), "{len}");
    }
}
