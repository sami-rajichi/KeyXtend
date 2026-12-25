use super::*;
use crate::devtools::stage::planned;
use crate::test_support::{TempDir, linux_speaking, stage_config};

/// A stage holding every file `config` plans, each with a word in it, and a word pack.
fn stage(label: &str, config: &StageConfig) -> TempDir {
    let dir = TempDir::new(label);
    let pack = config.os().unwrap().bin().join("words").join("en.kxw");
    for file in planned(config).unwrap().into_iter().chain([pack]) {
        write(&dir, &file);
    }
    dir
}

/// Writes a word at the stage-relative `file` in `dir`.
fn write(dir: &TempDir, file: &Path) {
    let path = dir.path().join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
}

#[test]
fn a_planned_stage_has_a_notice_for_every_file_on_both_systems() {
    for (label, config) in [("note-win", stage_config()), ("note-lin", linux_speaking())] {
        assert_eq!(
            check(stage(label, &config).path(), &config),
            Ok(()),
            "{label}"
        );
    }
}

#[test]
fn a_file_no_notice_accounts_for_is_refused() {
    let config = stage_config();
    let dir = stage("note-stranger", &config);
    let stranger = PathBuf::from("codec.dll");
    write(&dir, &stranger);
    let refused = StageError::NoNotice(paths::text(&stranger));
    assert_eq!(check(dir.path(), &config), Err(refused.into()));
}

#[test]
fn a_missing_or_empty_notice_is_refused_by_its_place() {
    let config = stage_config();
    let dir = stage("note-gone", &config);
    let rel = Path::new("licenses").join("rust-crates.txt");
    let refused = StageError::NoNotice(paths::text(&rel));
    std::fs::write(dir.path().join(&rel), " \n").unwrap();
    assert_eq!(check(dir.path(), &config), Err(refused.clone().into()));
    std::fs::remove_file(dir.path().join(&rel)).unwrap();
    assert_eq!(check(dir.path(), &config), Err(refused.into()));
}

#[test]
fn the_notices_lie_beside_the_program() {
    for (config, folder) in [
        (stage_config(), PathBuf::from("licenses")),
        (linux_speaking(), Path::new("bin").join("licenses")),
    ] {
        let plan = plan(&config).unwrap();
        assert!(!plan.is_empty() && plan.iter().all(|c| c.to.parent() == Some(&*folder)));
    }
}

#[test]
fn qts_lists_are_asked_for_its_libraries_alone() {
    let prefix = std::env::temp_dir().join("qt");
    let qt = QtDirs {
        prefix: prefix.clone(),
        libs: prefix.join("lib"),
        plugins: prefix.join("plugins"),
        qml: prefix.join("qml"),
        ..QtDirs::default()
    };
    let config = linux_speaking();
    let asked = listed(&Table::load().unwrap(), &config, &qt).unwrap();
    for file in ["lib/libQt6Core.so.6", "plugins/platforms/libqxcb.so"] {
        assert!(asked.iter().any(|a| a == file), "{file} in {asked:?}");
    }
    assert!(
        !asked
            .iter()
            .any(|a| a.contains("qmldir") || a.contains("icu")),
        "{asked:?}"
    );
}
