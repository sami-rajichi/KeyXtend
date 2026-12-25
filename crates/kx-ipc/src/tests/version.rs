//! A program's version: three plain numbers, read strictly and ordered by number.

use crate::AppVersion;
use proptest::prelude::*;

#[test]
fn three_plain_numbers_read_back() {
    let version = AppVersion::parse("1.20.3").unwrap();
    assert_eq!(version, AppVersion::new(1, 20, 3));
    assert_eq!(version.to_string(), "1.20.3");
    let largest = AppVersion::new(u16::MAX, u16::MAX, u16::MAX);
    assert_eq!(AppVersion::parse("65535.65535.65535"), Some(largest));
}

#[test]
fn anything_else_is_no_version() {
    let bad = [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "1..3",
        ".1.2",
        "1.2.",
        "v1.2.3",
        "1.2.3-rc.1",
        "1.2.3+5",
        "01.2.3",
        "1.02.3",
        "1.2.00",
        "+1.2.3",
        "-1.2.3",
        " 1.2.3",
        "1.2.3 ",
        "1.2.3\n",
        "1.2.x",
        "65536.0.0",
        "1.2.99999999999999999999",
        "١.٢.٣",
        "1.2.3<b>",
    ];
    for text in bad {
        assert_eq!(AppVersion::parse(text), None, "{text:?}");
    }
}

#[test]
fn versions_order_by_number_not_by_letter() {
    let read = |text| AppVersion::parse(text).unwrap();
    let rising = [
        "0.0.0", "0.9.9", "0.10.0", "1.0.0", "1.0.1", "1.0.10", "1.1.0", "2.0.0", "10.0.0",
    ];
    for pair in rising.windows(2) {
        assert!(read(pair[0]) < read(pair[1]), "{pair:?}");
    }
}

proptest! {
    #[test]
    fn every_version_reads_back_from_its_text(a: u16, b: u16, c: u16) {
        let version = AppVersion::new(a, b, c);
        prop_assert_eq!(AppVersion::parse(&version.to_string()), Some(version));
    }

    #[test]
    fn any_text_is_refused_or_is_the_version_s_own_text(text in "[0-9.+ v-]{0,12}") {
        if let Some(version) = AppVersion::parse(&text) {
            prop_assert_eq!(version.to_string(), text);
        }
    }
}
