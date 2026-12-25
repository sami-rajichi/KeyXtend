//! The Visual C++ runtime: it ships, and the PC's own copy never hides that one is missing.

use super::*;

#[test]
fn a_runtime_library_that_is_not_staged_never_resolves_in_the_system_folder() {
    let stage = Fake::new(&[(PROGRAM, &["VCRUNTIME140.dll", "KERNEL32.dll"])]);
    let (by, lib) = (PROGRAM.to_string(), "VCRUNTIME140.dll".to_string());
    let missing = Some(StageError::Unresolved { by, lib });
    assert_eq!(refusal(stage.check()), missing);
}

#[test]
fn a_staged_runtime_library_resolves_and_is_on_the_list() {
    let stage = Fake::new(&[
        (PROGRAM, &["VCRUNTIME140.dll"]),
        ("vcruntime140.dll", &["KERNEL32.dll"]),
    ]);
    assert_eq!(stage.check().map(|s| s.files), Ok(2));
}

#[test]
fn a_runtime_library_nothing_needs_is_refused() {
    let stage = Fake::new(&[(PROGRAM, &[]), ("msvcp140.dll", &[])]);
    let unused = StageError::Unused("msvcp140.dll".to_string());
    assert_eq!(refusal(stage.check()), Some(unused));
}
