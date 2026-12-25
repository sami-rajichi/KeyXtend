//! Tests of the release version and the program's stamp.

use super::*;

#[allow(
    dead_code,
    reason = "Only the version block is made here; the build uses the rest."
)]
#[path = "../../../../apps/keyxtend/build/res.rs"]
#[rustfmt::skip]
mod res;

/// A program's bytes holding the version block its build writes for `version`, after `before` other bytes.
pub(in crate::dist) fn program(version: &str, before: usize) -> Vec<u8> {
    let facts = res::Facts {
        product: "KeyXtend",
        about: "KeyXtend",
        maker: "Sami Rajichi",
        copyright: "Copyright (c) 2026",
        version,
        program: "keyxtend",
    };
    let block = res::entries(&[], &facts).unwrap().pop().unwrap().data;
    [vec![0x5a; before], block, vec![0x5a; 64]].concat()
}

#[test]
fn a_release_has_three_numbers_above_zero() {
    let r = release("1.2.3").unwrap();
    assert_eq!((r.text.as_str(), r.numbers), ("1.2.3", [1, 2, 3]));
    assert_eq!(r.windows(), "1.2.3.0");
    let test = release("0.9.11-test").unwrap();
    assert_eq!(
        (test.numbers, test.windows()),
        ([0, 9, 11], "0.9.11.0".into())
    );
}

#[test]
fn a_test_build_sorts_before_its_release_in_debian() {
    for (version, debian) in [
        ("1.2.3", "1.2.3"),
        ("0.9.11-test", "0.9.11~test"),
        ("1.0.0-rc.1", "1.0.0~rc.1"),
        // A dash would start Debian's own revision.
        ("1.0.0-rc-1", "1.0.0~rc.1"),
        ("1.0.0+b-1", "1.0.0+b.1"),
    ] {
        assert_eq!(release(version).unwrap().debian(), debian);
    }
}

#[test]
fn the_unreleased_version_and_a_malformed_one_are_refused() {
    for bad in [
        "0.0.0",
        "0.0.0-test",
        "1.2",
        "1.2.3.4",
        "1.x.3",
        "",
        "1.2.3 ",
        "1.2.3/x",
        "1.2.3-a'b",
    ] {
        assert!(release(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_stamp_is_the_version_the_build_wrote() {
    for (version, before) in [("0.9.11-test", 512), ("1.0.0", 4096), ("12.34.56", 1024)] {
        assert_eq!(stamped(&program(version, before)).as_deref(), Some(version));
    }
}

#[test]
fn a_program_without_a_version_block_has_no_stamp() {
    assert_eq!(stamped(&[0; 2048]), None);
    let whole = program("1.0.0", 512);
    let key: Vec<u8> = "ProductVersion\0"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let at = whole.windows(key.len()).position(|w| w == key).unwrap();
    assert_eq!(
        stamped(&whole[..at + key.len() + 2]),
        None,
        "a value cut short"
    );
}

#[test]
fn a_release_people_get_is_three_plain_numbers() {
    assert!(release("1.0.0").unwrap().plain());
    for part in ["1.0.0-x", "1.0.0+b", "0.9.11-test"] {
        assert!(!release(part).unwrap().plain(), "{part}");
    }
}
