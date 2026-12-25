//! The built worker loads Media Foundation only when a video job asks for it: none of its libraries is in the program's
//! import table, which Windows loads at start, and each is in its delay-load table instead (edge 14, ADR-0056).
#![cfg(windows)]
#![allow(clippy::unwrap_used, reason = "a failed read should fail the test")]

use kx_test_support::pe;

#[test]
fn media_foundation_is_delay_loaded_never_loaded_at_start() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_keyxtend-worker")).unwrap();
    let pe::Imports { now, later } = pe::imports(&exe).unwrap();
    assert!(!now.is_empty(), "the reader found the import table");
    let media = &kx_platform_record::table::table().unwrap().media_dlls;
    for dll in media.iter().map(|d| d.to_lowercase()) {
        assert!(!now.contains(&dll), "{dll} loads at start: {now:?}");
        assert!(later.contains(&dll), "{dll} is not delay-loaded: {later:?}");
    }
}
