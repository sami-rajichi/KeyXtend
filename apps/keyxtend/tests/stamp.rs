//! The built program carries its version as plain text, which `cargo xtask dist deb` compares with the workspace's.

use kx_platform::stamp;

#[test]
fn the_program_is_stamped_with_its_version() {
    let program = std::fs::read(env!("CARGO_BIN_EXE_keyxtend")).unwrap();
    assert_eq!(
        stamp::read(&program).as_deref(),
        Some(env!("CARGO_PKG_VERSION"))
    );
}
