//! Large transfers in pieces.

use super::super::send::Sends;
use kx_module_api::Zeroizing;
use proptest::prelude::*;

const HERE: (u32, u32) = (7, 70);
const KIND: u32 = 5;
const MOST: usize = 3;

/// The sends with one of `bytes` through `HERE`.
fn one(bytes: &[u8]) -> Sends {
    let mut sends = Sends::default();
    sends.start(HERE, KIND, Zeroizing::new(bytes.to_vec()), MOST);
    sends
}

#[test]
fn an_empty_piece_ends_a_transfer() {
    let mut s = one(b"abc");
    assert_eq!(s.next(HERE, 2), Some((KIND, &b"ab"[..])));
    assert_eq!(s.next(HERE, 2), Some((KIND, &b"c"[..])));
    assert!(s.to(HERE.0), "the end is still owed");
    assert_eq!(s.next(HERE, 2), Some((KIND, &b""[..])));
    assert_eq!(s.next(HERE, 2), None, "over");
    assert!(!s.to(HERE.0));
}

#[test]
fn another_place_has_no_transfer_and_a_new_one_takes_the_old_one_s_place() {
    let mut s = one(b"abc");
    assert_eq!(s.next((HERE.0, 71), 2), None);
    s.next(HERE, 2);
    s.start(HERE, KIND, Zeroizing::new(b"xyz".to_vec()), MOST);
    assert_eq!(s.next(HERE, 2), Some((KIND, &b"xy"[..])));
}

#[test]
fn past_the_most_the_oldest_goes() {
    let mut s = one(b"a");
    for win in 8..11 {
        s.start((win, 70), KIND, Zeroizing::new(b"b".to_vec()), MOST);
    }
    assert!(!s.to(HERE.0));
    assert!((8..11).all(|w| s.to(w)));
}

proptest! {
    #[test]
    fn the_pieces_make_the_whole(bytes: Vec<u8>, size in 0usize..40) {
        let mut s = one(&bytes);
        let mut got = Vec::new();
        while let Some((_, piece)) = s.next(HERE, size) {
            prop_assert!(piece.len() <= size.max(1));
            got.extend_from_slice(piece);
        }
        prop_assert_eq!(got, bytes);
    }
}
