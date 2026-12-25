//! The helper's settings stay plain and complete: a package by name, and two lists of Windows libraries that never
//! name one library twice. The stage takes only a helper that asks for an administrator alone, with no gate flag.

use super::*;
use crate::devtools::uiaccess::{admin_program, with_manifest};
use crate::test_support::{TempDir, linux_config, stage_config};

/// A helper's manifest that asks for the rights `level`, and for uiAccess as `ui` says.
fn manifest(level: &str, ui: &str) -> String {
    format!(r#"<requestedExecutionLevel level="{level}" uiAccess="{ui}"/>"#)
}

/// A programs' folder holding the helper with `bytes`.
fn stage(label: &str, bytes: &[u8]) -> TempDir {
    let dir = TempDir::new(label);
    std::fs::write(dir.path().join(windows().program()), bytes).unwrap();
    dir
}

/// The refusal `check` gives the folder `dir`, if any.
fn refusal(dir: &TempDir) -> Option<StageError> {
    let c = stage_config();
    match check(dir.path(), &c, c.os().unwrap()) {
        Err(DevError::Stage(why)) => Some(why),
        _ => None,
    }
}

/// The test helper.
fn windows() -> Setup {
    stage_config().windows.setup.unwrap()
}

/// The error `validate` gives after `change` is applied to the test helper.
fn invalid(change: impl FnOnce(&mut Setup)) -> Result<(), ConfigError> {
    let mut setup = windows();
    change(&mut setup);
    setup.validate(Format::Pe)
}

#[test]
fn the_test_helper_passes_for_windows_only_and_the_real_one_loads() {
    assert_eq!(windows().validate(Format::Pe), Ok(()));
    let not_so = Err(ConfigError::NotType("known", Format::Elf.ext()));
    assert_eq!(windows().validate(Format::Elf), not_so);
    let json = crate::workspace::metadata_json().unwrap();
    let real = super::super::load(&json).unwrap().windows.setup.unwrap();
    assert_eq!(real.validate(Format::Pe), Ok(()));
    assert!(stage_config().linux.setup.is_none());
}

#[test]
fn the_package_and_each_library_are_plain_names_in_lists_that_hold_some() {
    let plain = Err(ConfigError::NotPlain("setup"));
    assert_eq!(invalid(|s| s.package = " ".to_string()), plain);
    assert_eq!(invalid(|s| s.package = "a/b".to_string()), plain);
    let empty = |name| Err(ConfigError::EmptyList(name));
    assert_eq!(invalid(|s| s.known.clear()), empty("known"));
    assert_eq!(invalid(|s| s.delayed.clear()), empty("delayed"));
    let far = Err(ConfigError::NotPlain("delayed"));
    assert_eq!(
        invalid(|s| s.delayed.push("x/crypt32.dll".to_string())),
        far
    );
    let not_lib = Err(ConfigError::NotType("known", Format::Pe.ext()));
    assert_eq!(invalid(|s| s.known.push("cmd.exe".to_string())), not_lib);
}

#[test]
fn a_library_is_known_or_delayed_never_both_in_any_letter_case() {
    let both = Err(ConfigError::Same("known", "delayed"));
    assert_eq!(
        invalid(|s| s.delayed.push("Kernel32.DLL".to_string())),
        both
    );
}

#[test]
fn a_helper_that_asks_for_an_administrator_alone_passes_and_none_is_asked_where_none_ships() {
    let dir = stage("setup-pass", &admin_program());
    let c = stage_config();
    assert_eq!(check(dir.path(), &c, c.os().unwrap()), Ok(()));
    let (linux, empty) = (linux_config(), TempDir::new("setup-none"));
    assert_eq!(check(empty.path(), &linux, linux.os().unwrap()), Ok(()));
}

#[test]
fn a_missing_helper_is_refused() {
    let dir = TempDir::new("setup-gone");
    assert_eq!(
        refusal(&dir),
        Some(StageError::NoSetup(windows().program()))
    );
}

#[test]
fn a_helper_that_asks_for_ui_access_or_for_no_administrator_is_refused() {
    let commented = format!(
        "<!-- {} -->{}",
        manifest(ADMIN, "false"),
        manifest("asInvoker", "false")
    );
    let refused = [
        with_manifest(manifest("asInvoker", "false")),
        with_manifest(manifest(ADMIN, "true")),
        with_manifest(manifest(ADMIN, "TRUE")),
        with_manifest(commented),
        crate::devtools::stage::bare_image(),
    ];
    for (n, bytes) in refused.iter().enumerate() {
        let dir = stage(&format!("setup-level-{n}"), bytes);
        assert_eq!(
            refusal(&dir),
            Some(StageError::SetupLevel(windows().program())),
            "{n}"
        );
    }
}

#[test]
fn a_helper_holding_a_gate_flag_is_refused() {
    let c = stage_config();
    let mut bytes = admin_program();
    bytes.extend(c.gate_flag.as_bytes());
    let dir = stage("setup-gate", &bytes);
    let gated = Some(StageError::GateFlag {
        exe: windows().program(),
        flag: c.gate_flag,
    });
    assert_eq!(refusal(&dir), gated);
}

#[test]
fn only_known_libraries_and_api_sets_count_as_windows_own() {
    let (setup, c) = (windows(), stage_config());
    let os = c.os().unwrap();
    for lib in [
        "kernel32.dll",
        "NTDLL.DLL",
        "api-ms-win-crt-heap-l1-1-0.dll",
    ] {
        assert!(setup.system(os, lib), "{lib}");
    }
    for lib in ["vcruntime140.dll", "crypt32.dll", "kernel32.dll.local"] {
        assert!(!setup.system(os, lib), "{lib}");
    }
}
