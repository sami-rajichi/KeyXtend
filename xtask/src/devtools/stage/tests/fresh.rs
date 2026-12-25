//! What a new stage must not hold (ADR-0108): a program the installer could not turn uiAccess on in, and the extensions
//! of QML and script source, which the settings must name.

use super::*;
use crate::devtools::uiaccess::switch::Refusal;
use crate::test_support::{TempDir, linux_config};

#[test]
fn the_banned_extensions_are_plain_and_named() {
    assert_eq!(
        invalid(|c| c.banned_ext = vec!["a/b".to_string()]),
        Err(ConfigError::NotPlain("banned_ext"))
    );
    assert_eq!(
        invalid(|c| c.banned_ext.clear()),
        Err(ConfigError::EmptyList("banned_ext"))
    );
}

/// A folder holding `program` as the app's, under `config`'s name for it.
fn with_program(label: &str, config: &StageConfig, program: &[u8]) -> TempDir {
    let dir = TempDir::new(label);
    let bin = dir.path().join(config.os().unwrap().bin());
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join(config.program()), program).unwrap();
    dir
}

#[test]
fn a_new_stages_program_must_ask_for_nothing_and_take_the_switch() {
    let (off, on) = (uiaccess::program(false), uiaccess::program(true));
    let passes = with_program("fresh", &config(), &off);
    assert_eq!(fresh(passes.path(), &config()), Ok(()));
    let exe = config().program();
    for (program, why) in [
        (on, Refusal::On),
        (pe::bare_image(), Refusal::NoManifest),
        (uiaccess::unpinned(), Refusal::Unpinned),
    ] {
        let dir = with_program("not-fresh", &config(), &program);
        let exe = exe.clone();
        let refused = StageError::UiAccess { exe, why };
        assert_eq!(fresh(dir.path(), &config()), Err(refused.into()));
    }
}

#[test]
fn a_linux_stages_program_has_no_manifest_to_switch() {
    let dir = with_program("fresh-linux", &linux_config(), b"ELF");
    assert_eq!(fresh(dir.path(), &linux_config()), Ok(()));
}
