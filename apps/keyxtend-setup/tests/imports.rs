//! The built helper imports at start only libraries Windows takes from System32 alone, wherever the helper sits, and
//! delay-loads the rest until it has pinned System32, so a library planted beside it never loads (ADR-0115).
#![cfg(windows)]
#![allow(clippy::unwrap_used, reason = "a failed read should fail the test")]

mod common;

use kx_test_support::pe;

#[test]
fn only_system_libraries_load_before_the_helper_pins_system32() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_keyxtend-setup")).unwrap();
    let pe::Imports { now, mut later } = pe::imports(&exe).unwrap();
    let windows = &common::stage()["windows"];
    let (known, api_sets) = (
        common::names(&windows["setup"], "known"),
        common::names(windows, "api_sets"),
    );
    assert!(!now.is_empty(), "the reader found the import table");
    for lib in &now {
        let system = known.contains(lib) || api_sets.iter().any(|p| lib.starts_with(p));
        assert!(system, "{lib} loads at start from wherever the helper sits");
    }
    let mut delayed = common::names(&windows["setup"], "delayed");
    later.sort();
    delayed.sort();
    assert_eq!(
        later, delayed,
        "the root manifest names every delay-loaded library"
    );
}
