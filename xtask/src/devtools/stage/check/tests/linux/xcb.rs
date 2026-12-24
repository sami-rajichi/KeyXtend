//! X11's helper libraries name no search folder, so each file of Qt's that needs one must need all that one asks for.

use super::*;
use crate::devtools::stage::xcb::Xcb;

const CURSOR: &str = "libxcb-cursor.so.0";
const IMAGE: &str = "libxcb-image.so.0";

/// The Linux test settings with both helper libraries, whose hashes this check does not read.
fn config() -> StageConfig {
    let mut config = linux_config();
    let libs = [CURSOR, IMAGE].map(|l| (l.to_string(), String::new()));
    config.linux.xcb = Some(Xcb {
        from: "/usr/lib".into(),
        libs: libs.into(),
    });
    config
}

/// The passing stage with both libraries, where Qt's X11 plugin needs `needed` too, and the first asks for the second.
fn stage(needed: &[&str]) -> Elfs {
    let needs: Vec<&str> = ["libQt6Core.so.6"].iter().chain(needed).copied().collect();
    Elfs::new(&[
        (
            "plugins/platforms/libqxcb.so",
            asks(&needs, "$ORIGIN/../../lib", ""),
        ),
        (
            "lib/libxcb-cursor.so.0",
            asks(&[IMAGE, "libc.so.6"], "", ""),
        ),
        ("lib/libxcb-image.so.0", asks(&["libc.so.6"], "", "")),
    ])
}

#[test]
fn a_helper_library_is_found_through_the_file_that_needs_both() {
    let found = stage(&[CURSOR, IMAGE]).check_with(&config());
    assert_eq!(found.map(|s| s.files), Ok(10));
}

#[test]
fn a_helper_library_only_another_one_needs_is_refused() {
    let refused = refusal(stage(&[CURSOR]).check_with(&config()));
    let (by, lib) = (shown("lib/libxcb-cursor.so.0"), IMAGE.to_string());
    assert_eq!(refused, Some(StageError::Unresolved { by, lib }));
}

#[test]
fn a_helper_library_nothing_needs_or_no_table_lists_is_refused() {
    let unused = refusal(stage(&[IMAGE]).check_with(&config()));
    let cursor = StageError::Unused(shown("lib/libxcb-cursor.so.0"));
    assert_eq!(unused, Some(cursor));
    let unlisted = refusal(stage(&[CURSOR, IMAGE]).check());
    assert!(matches!(unlisted, Some(StageError::Unresolved { .. })));
}
