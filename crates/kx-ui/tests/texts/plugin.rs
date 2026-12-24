//! The Qt Quick tests' QML plugin (kx-test-icons): it is laid out beside the bundled icons, and `qmltest/qmldir` loads
//! it from there, so every test's engine draws the icons as the app does.

use crate::qml::MIRROR;
use kx_test_support::built::newest;
use kx_test_support::golden::assert_golden;
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::path::Path;

/// The plugin's package, which Cargo builds with this test.
const PACKAGE: &str = "kx-test-icons";
/// The plugin's library name.
const PLUGIN: &str = "kx_test_icons";
/// The file through which the Quick tests' folder loads it, under this crate.
const QMLDIR: &str = "qmltest/qmldir";

/// Copies the plugin, built with this test, into `mirror`.
pub fn lay_out(mirror: &Path) {
    let name = format!("{DLL_PREFIX}{PLUGIN}{DLL_SUFFIX}");
    let from = newest(PACKAGE, &name).expect("Cargo built the icon plugin");
    std::fs::copy(from, mirror.join(&name)).expect("the icon plugin is laid out");
}

#[test]
fn the_quick_tests_load_the_icon_plugin_from_the_layout() {
    // The Quick tests sit one folder below this crate.
    let text =
        format!("# Written by kx-ui's texts test; do not edit.\nplugin {PLUGIN} ../{MIRROR}\n");
    assert_golden(Path::new(env!("CARGO_MANIFEST_DIR")).join(QMLDIR), &text);
}
