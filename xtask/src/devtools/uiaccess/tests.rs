use std::path::PathBuf;

use super::*;
use crate::test_support::TempDir;
pub(crate) use made::with_manifest;
use made::{SIGNATURE, put32};

#[allow(
    dead_code,
    reason = "The adapter's tests damage more parts of a made-up program."
)]
#[path = "../../../../crates/kx-platform-windows/src/uiaccess/tests/made.rs"]
#[rustfmt::skip]
mod made;

/// A made-up program of ours that asks for uiAccess when `on`, as the switch leaves it.
pub(crate) fn program(on: bool) -> Vec<u8> {
    let mut program = with_manifest(switch::OURS);
    if on {
        switch::turn_on(&mut program).expect("our own manifest");
    }
    program
}

/// A made-up program whose manifest asks for an administrator alone, as the setup helper's does.
pub(crate) fn admin_program() -> Vec<u8> {
    with_manifest(format!(
        r#"<requestedExecutionLevel level="{ADMIN}" uiAccess="false"/>"#
    ))
}

/// A made-up program of ours that does not pin its folders.
pub(crate) fn unpinned() -> Vec<u8> {
    let mut program = program(false);
    program[made::PINS_AT] = 0;
    program
}

/// `program`, as a signature marks it.
fn signed(mut program: Vec<u8>) -> Vec<u8> {
    put32(&mut program, SIGNATURE, 8);
    program
}

/// A file `x.exe` holding `program`.
fn file(program: &[u8]) -> (TempDir, PathBuf) {
    let dir = TempDir::new("uiaccess");
    let path = dir.path().join("x.exe");
    std::fs::write(&path, program).unwrap();
    (dir, path)
}

/// The refusal of `x.exe` for `why`.
fn refused(why: Refusal) -> Result<(), DevError> {
    let exe = "x.exe".to_string();
    Err(StageError::UiAccess { exe, why }.into())
}

#[test]
fn a_ready_program_is_only_read() {
    let (_dir, path) = file(&program(false));
    assert_eq!(ready(&path), Ok(()));
    assert!(std::fs::read(&path).unwrap() == program(false));
}

#[test]
fn a_program_that_asks_already_is_signed_or_does_not_pin_its_folders_is_not_ready() {
    let cases = [
        (program(true), Refusal::On),
        (signed(program(false)), Refusal::Signed),
        (b"MZ".to_vec(), Refusal::Damaged),
        (unpinned(), Refusal::Unpinned),
    ];
    for (bytes, why) in cases {
        let (_dir, path) = file(&bytes);
        assert_eq!(ready(&path), refused(why));
    }
}

#[test]
fn a_program_is_turned_on_once() {
    let (_dir, path) = file(&program(false));
    assert_eq!(turn_on(&path), Ok(()));
    assert!(std::fs::read(&path).unwrap() == program(true));
    assert_eq!(turn_on(&path), refused(Refusal::On));
}

#[test]
fn a_signed_program_without_ui_access_is_refused_unchanged() {
    let before = signed(program(false));
    let (_dir, path) = file(&before);
    assert_eq!(turn_on(&path), refused(Refusal::Signed));
    assert!(std::fs::read(&path).unwrap() == before);
}

#[test]
fn a_missing_program_is_a_file_error() {
    let dir = TempDir::new("uiaccess-gone");
    let gone = turn_on(&dir.path().join("x.exe"));
    assert!(matches!(gone, Err(DevError::Io(_))), "{gone:?}");
}
